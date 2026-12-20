//! Asks the terminal for its colors and whether it shows kitty images, as
//! decided in docs/rfc/2026-12-19-terminal-queries. Replies arrive on the
//! terminal's input, where keys go too, so it asks only when no keys are
//! waiting, and puts back any typed while it reads.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::time::{Duration, Instant};

use rustix::termios::{self, InputModes, LocalModes, OptionalActions, SpecialCodeIndex};

use super::{Answers, Outcome, Rgb};

/// Asks the terminal `render` was started in, when it's safe to: stdout is
/// that terminal, `render` is its foreground job, `RENDER_NO_QUERIES` isn't
/// set, and keys typed meanwhile can be put back. Waits at most 1 second.
pub fn ask() -> Outcome {
    if !allowed() {
        return Outcome::Skipped;
    }
    let Ok(tty) = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open("/dev/tty")
    else {
        return Outcome::Skipped;
    };
    match exchange(&tty, Duration::from_secs(1)) {
        Ok(Exchange::Answered { answers, keys }) => {
            put_back(&tty, &keys);
            Outcome::Answered(answers)
        }
        Ok(Exchange::Interrupted) => Outcome::Interrupted,
        Ok(Exchange::Busy) | Err(_) => Outcome::Skipped,
    }
}

fn allowed() -> bool {
    let off = std::env::var_os("RENDER_NO_QUERIES").is_some_and(|v| !v.is_empty() && v != "0");
    // Linux 6.2 and later can turn off TIOCSTI, which puts keys back
    let no_put_back = cfg!(target_os = "linux")
        && std::fs::read_to_string("/proc/sys/dev/tty/legacy_tiocsti")
            .is_ok_and(|s| s.trim() == "0");
    if off || no_put_back || !cfg!(any(target_os = "macos", target_os = "linux")) {
        return false;
    }
    // Fails unless stdout is the controlling terminal
    termios::tcgetpgrp(io::stdout()).is_ok_and(|group| group == rustix::process::getpgrp())
}

enum Exchange {
    /// Keys were waiting, so it didn't ask.
    Busy,
    Interrupted,
    Answered {
        answers: Answers,
        keys: Vec<u8>,
    },
}

/// Sends the queries and reads the replies in raw mode, restoring the
/// terminal's settings on every path out.
fn exchange(tty: &File, timeout: Duration) -> io::Result<Exchange> {
    let saved = termios::tcgetattr(tty)?;
    // Something else, maybe another render asking, has the terminal in raw mode
    if !saved.local_modes.contains(LocalModes::ICANON) {
        return Ok(Exchange::Busy);
    }
    // Whole lines typed ahead show already. Leaving the terminal alone keeps
    // macOS from echoing them again, as it does when canonical mode comes back.
    // While PENDIN is set, though, counting the keys on macOS echoes them
    // again, while switching to raw mode clears PENDIN without echoing.
    if !saved.local_modes.contains(LocalModes::PENDIN) && keys_waiting(tty) {
        return Ok(Exchange::Busy);
    }
    let mut raw = saved.clone();
    // Ctrl-C arrives as a byte, and keys arrive as typed, so they can be put back
    raw.local_modes
        .remove(LocalModes::ICANON | LocalModes::ECHO | LocalModes::ISIG | LocalModes::IEXTEN);
    raw.input_modes.remove(
        InputModes::ICRNL
            | InputModes::INLCR
            | InputModes::IGNCR
            | InputModes::ISTRIP
            | InputModes::IXON,
    );
    // A read returns what's there, or nothing after 0.1 s
    raw.special_codes[SpecialCodeIndex::VMIN] = 0;
    raw.special_codes[SpecialCodeIndex::VTIME] = 1;
    termios::tcsetattr(tty, OptionalActions::Now, &raw)?;
    let _restore = Restore { tty, saved: &saved };

    // Raw mode counts an unfinished line too
    if keys_waiting(tty) {
        return Ok(Exchange::Busy);
    }
    let mut out = tty;
    out.write_all(&queries())?;
    let start = Instant::now();
    let mut replies = Replies::default();
    let mut chunk = [0; 1024];
    let mut input = tty;
    while start.elapsed() < timeout {
        match input.read(&mut chunk) {
            Ok(n) if replies.feed(&chunk[..n]) => break,
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            // Keep the keys read so far, to put back
            Err(_) => break,
        }
    }
    let (answers, keys) = replies.finish();
    let interrupt = saved.special_codes[SpecialCodeIndex::VINTR];
    // 0 and 0xff turn the key off on Linux and macOS
    if !matches!(interrupt, 0 | 0xff) && keys.contains(&interrupt) {
        return Ok(Exchange::Interrupted);
    }
    Ok(Exchange::Answered { answers, keys })
}

struct Restore<'a> {
    tty: &'a File,
    saved: &'a termios::Termios,
}

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        let _ = termios::tcsetattr(self.tty, OptionalActions::Now, self.saved);
    }
}

/// Whether keys are waiting to be read, true too if it can't tell. In
/// canonical mode, only finished lines count.
fn keys_waiting(tty: &File) -> bool {
    rustix::io::ioctl_fionread(tty).map_or(true, |waiting| waiting > 0)
}

fn put_back(tty: &File, keys: &[u8]) {
    for byte in keys {
        // SAFETY: TIOCSTI reads one byte through the pointer, which outlives the call
        unsafe { libc::ioctl(tty.as_raw_fd(), libc::TIOCSTI, std::ptr::from_ref(byte)) };
    }
}

/// The foreground, background, the 16 ANSI colors, kitty images, then DA1.
fn queries() -> Vec<u8> {
    let mut q = String::from("\x1b]10;?\x1b\\\x1b]11;?\x1b\\");
    for i in 0..16 {
        q.push_str(&format!("\x1b]4;{i};?\x1b\\"));
    }
    q.push_str("\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\");
    q.push_str("\x1b[c");
    q.into_bytes()
}

const ESC: u8 = 0x1b;
const BEL: u8 = 0x07;
/// Longer replies than this are taken for keys.
const MAX_REPLY: usize = 512;

/// Splits what the terminal sent into replies and keys.
#[derive(Default)]
struct Replies {
    pending: Vec<u8>,
    answers: Answers,
    keys: Vec<u8>,
}

impl Replies {
    /// Adds bytes read from the terminal, and says whether DA1 was answered.
    fn feed(&mut self, bytes: &[u8]) -> bool {
        self.pending.extend_from_slice(bytes);
        let mut at = 0;
        while at < self.pending.len() && !self.answers.finished {
            match next(&self.pending[at..]) {
                Token::Incomplete => break,
                Token::Key => {
                    self.keys.push(self.pending[at]);
                    at += 1;
                }
                Token::Reply(reply, len) => {
                    self.answers.take(reply);
                    at += len;
                }
            }
        }
        self.pending.drain(..at);
        if self.answers.finished {
            self.keys.append(&mut self.pending);
        }
        self.answers.finished
    }

    /// The answers, and the keys, including the start of any reply cut off.
    fn finish(mut self) -> (Answers, Vec<u8>) {
        self.keys.append(&mut self.pending);
        (self.answers, self.keys)
    }
}

enum Reply {
    Foreground(Option<Rgb>),
    Background(Option<Rgb>),
    Ansi(usize, Option<Rgb>),
    /// Whether the kitty reply has the query's id.
    Kitty(bool),
    Attributes,
}

impl Answers {
    fn take(&mut self, reply: Reply) {
        match reply {
            Reply::Foreground(rgb) => self.foreground = rgb,
            Reply::Background(rgb) => self.background = rgb,
            Reply::Ansi(i, rgb) => {
                if let Some(slot) = self.ansi.get_mut(i) {
                    *slot = rgb;
                }
            }
            Reply::Kitty(ours) => self.kitty |= ours,
            Reply::Attributes => self.finished = true,
        }
    }
}

enum Token {
    /// The first byte isn't a reply to what was asked.
    Key,
    /// It could be a reply, once more bytes come.
    Incomplete,
    /// A reply, and its length in bytes.
    Reply(Reply, usize),
}

fn next(buf: &[u8]) -> Token {
    match buf {
        [ESC] => Token::Incomplete,
        [ESC, b']', ..] => osc(buf),
        [ESC, b'_', ..] => apc(buf),
        [ESC, b'[', ..] => da1(buf),
        _ => Token::Key,
    }
}

/// `ESC ] 10;color`, `ESC ] 11;color` or `ESC ] 4;N;color`, ended by BEL or ST.
fn osc(buf: &[u8]) -> Token {
    let rest = &buf[2..];
    let ours: [&[u8]; 3] = [b"10;", b"11;", b"4;"];
    if !ours
        .iter()
        .any(|p| rest.starts_with(p) || p.starts_with(rest))
    {
        return Token::Key;
    }
    let (body, len) = match until_st(buf, 2, true) {
        Ok(found) => found,
        Err(token) => return token,
    };
    let text = std::str::from_utf8(body).expect("checked printable");
    let reply = if let Some(spec) = text.strip_prefix("10;") {
        Reply::Foreground(color(spec))
    } else if let Some(spec) = text.strip_prefix("11;") {
        Reply::Background(color(spec))
    } else if let Some((Ok(i), spec)) = text
        .strip_prefix("4;")
        .and_then(|t| t.split_once(';'))
        .map(|(i, spec)| (i.parse(), spec))
    {
        Reply::Ansi(i, color(spec))
    } else {
        return Token::Key;
    };
    Token::Reply(reply, len)
}

/// `ESC _ G keys;message ESC \`, the kitty graphics reply.
fn apc(buf: &[u8]) -> Token {
    match buf.get(2) {
        None => return Token::Incomplete,
        Some(b'G') => {}
        Some(_) => return Token::Key,
    }
    match until_st(buf, 3, false) {
        Ok((body, len)) => {
            let keys = body.split(|&b| b == b';').next().unwrap_or_default();
            let ours = keys.split(|&b| b == b',').any(|kv| kv == b"i=31");
            Token::Reply(Reply::Kitty(ours), len)
        }
        Err(token) => token,
    }
}

/// `ESC [ ? 62;4c`, the DA1 reply.
fn da1(buf: &[u8]) -> Token {
    match buf.get(2) {
        None => return Token::Incomplete,
        Some(b'?') => {}
        Some(_) => return Token::Key,
    }
    for (i, &b) in buf.iter().enumerate().skip(3).take(MAX_REPLY) {
        match b {
            b'0'..=b'9' | b';' => {}
            b'c' => return Token::Reply(Reply::Attributes, i + 1),
            _ => return Token::Key,
        }
    }
    if buf.len() > MAX_REPLY {
        Token::Key
    } else {
        Token::Incomplete
    }
}

/// The printable text from `start` to BEL (when `bel`) or ST, and the length
/// of the whole reply.
fn until_st(buf: &[u8], start: usize, bel: bool) -> Result<(&[u8], usize), Token> {
    for (i, &b) in buf.iter().enumerate().skip(start) {
        match b {
            BEL if bel => return Ok((&buf[start..i], i + 1)),
            ESC => {
                return match buf.get(i + 1) {
                    None => Err(Token::Incomplete),
                    Some(b'\\') => Ok((&buf[start..i], i + 2)),
                    Some(_) => Err(Token::Key),
                };
            }
            0x20..=0x7e if i - start < MAX_REPLY => {}
            _ => return Err(Token::Key),
        }
    }
    Err(Token::Incomplete)
}

/// `rgb:R/G/B` with 1 to 4 hex digits each, `rgba:R/G/B/A`, or `#rrggbb`.
fn color(spec: &str) -> Option<Rgb> {
    if let Some(hex) = spec.strip_prefix('#') {
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        return Some([byte(0)?, byte(2)?, byte(4)?]);
    }
    let (fields, count) = match spec.strip_prefix("rgba:") {
        Some(rest) => (rest, 4),
        None => (spec.strip_prefix("rgb:")?, 3),
    };
    let fields: Vec<&str> = fields.split('/').collect();
    if fields.len() != count {
        return None;
    }
    let mut channels = fields.iter().map(|f| channel(f));
    let rgb = [channels.next()??, channels.next()??, channels.next()??];
    // The alpha must be valid too, though it's ignored
    channels.all(|alpha| alpha.is_some()).then_some(rgb)
}

/// 1 to 4 hex digits, scaled to 0–255.
fn channel(hex: &str) -> Option<u8> {
    if !(1..=4).contains(&hex.len()) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    let max = (1 << (4 * hex.len())) - 1;
    u8::try_from((value * 255 + max / 2) / max).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::thread;

    /// iTerm2's replies, with Max's profile, as the research recorded them.
    fn iterm2() -> Vec<u8> {
        let palette = [
            "4b4e54", "be5c5d", "9ba858", "ccb457", "6989ae", "92739c", "749fb1", "c6c8c6",
            "9a9b99", "eb4036", "388044", "c5874e", "3e82e2", "eb447a", "4c807f", "fefecb",
        ];
        let long = |hex: &str| {
            let c = |i: usize| hex[i..i + 2].repeat(2);
            format!("rgb:{}/{}/{}", c(0), c(2), c(4))
        };
        let mut r = format!(
            "\x1b]10;{}\x1b\\\x1b]11;{}\x1b\\",
            long("c6c8c6"),
            long("292929")
        );
        for (i, hex) in palette.iter().enumerate() {
            r.push_str(&format!("\x1b]4;{i};{}\x1b\\", long(hex)));
        }
        r.push_str("\x1b_Gi=31;OK\x1b\\\x1b[?64;1;2;4;6;17;18;21;22;52c");
        r.into_bytes()
    }

    fn read_all(bytes: &[u8]) -> (Answers, Vec<u8>) {
        let mut replies = Replies::default();
        replies.feed(bytes);
        replies.finish()
    }

    #[test]
    fn replies_become_answers() {
        let (answers, keys) = read_all(&iterm2());
        assert_eq!(answers.foreground, Some([0xc6, 0xc8, 0xc6]));
        assert_eq!(answers.background, Some([0x29, 0x29, 0x29]));
        assert_eq!(answers.ansi[0], Some([0x4b, 0x4e, 0x54]));
        assert_eq!(answers.ansi[15], Some([0xfe, 0xfe, 0xcb]));
        assert!(answers.kitty && answers.finished);
        assert_eq!(keys, b"");
    }

    #[test]
    fn replies_split_across_reads_are_joined() {
        let mut replies = Replies::default();
        let bytes = iterm2();
        for (i, byte) in bytes.iter().enumerate() {
            assert_eq!(replies.feed(&[*byte]), i == bytes.len() - 1);
        }
        assert_eq!(replies.finish(), read_all(&bytes));
    }

    #[test]
    fn keys_are_kept_apart_from_replies() {
        let (answers, keys) = read_all(
            b"a\x1b]11;rgb:18/18/18\x07\x1b[A\x1b]9;x\x07\x1b\x1b_Gi=7;OK\x1b\\\x1b[?62c b",
        );
        assert_eq!(answers.background, Some([0x18, 0x18, 0x18]));
        assert!(!answers.kitty && answers.finished);
        // An arrow, another OSC, a lone ESC, then what came after DA1
        assert_eq!(keys, b"a\x1b[A\x1b]9;x\x07\x1b b");
    }

    #[test]
    fn a_reply_cut_off_is_kept_as_keys() {
        let (answers, keys) = read_all(b"\x1b]10;rgb:ffff/ff");
        assert_eq!(answers, Answers::default());
        assert_eq!(keys, b"\x1b]10;rgb:ffff/ff");
    }

    #[test]
    fn colors_come_in_several_forms() {
        assert_eq!(color("rgb:f/8/0"), Some([255, 136, 0]));
        assert_eq!(color("rgb:fff/800/000"), Some([255, 128, 0]));
        assert_eq!(color("rgba:ffff/8080/0000/ffff"), Some([255, 128, 0]));
        assert_eq!(color("#ff8000"), Some([255, 128, 0]));
        assert_eq!(color("rgb:ff/80"), None);
        assert_eq!(color("rgb:fffff/0/0"), None);
        assert_eq!(color("rgb:+f/0/0"), None);
    }

    fn pty() -> (File, File) {
        use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
        let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
        grantpt(&master).unwrap();
        unlockpt(&master).unwrap();
        let name = ptsname(&master, Vec::new()).unwrap();
        let slave = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY)
            .open(OsStr::from_bytes(name.as_bytes()))
            .unwrap();
        (File::from(master), slave)
    }

    /// Plays the terminal: waits for the queries, then sends `reply`. Keep the
    /// master it returns until done with the tty: on Linux, closing the
    /// master hangs the tty up.
    fn terminal(master: File, reply: Vec<u8>) -> thread::JoinHandle<File> {
        thread::spawn(move || {
            let (mut seen, mut chunk) = (Vec::new(), [0; 1024]);
            while !seen.ends_with(b"\x1b[c") {
                let n = (&master).read(&mut chunk).unwrap();
                seen.extend_from_slice(&chunk[..n]);
            }
            assert_eq!(seen, queries());
            (&master).write_all(&reply).unwrap();
            master
        })
    }

    /// The terminal's settings, except PENDIN, which macOS sets itself when
    /// canonical mode is turned back on.
    fn settings(tty: &File) -> String {
        let mut settings = termios::tcgetattr(tty).unwrap();
        settings.local_modes.remove(LocalModes::PENDIN);
        format!("{settings:?}")
    }

    const LONG: Duration = Duration::from_secs(10);

    #[test]
    fn asks_and_keeps_keys_typed_meanwhile() {
        let (master, tty) = pty();
        let before = settings(&tty);
        let mut reply = iterm2();
        // Ctrl-V and Ctrl-O too, which macOS takes for itself unless IEXTEN is off
        reply.splice(0..0, b"x\x16\x0f\x1b[A".iter().copied());
        let terminal = terminal(master, reply);
        let Exchange::Answered { answers, keys } = exchange(&tty, LONG).unwrap() else {
            panic!("didn't answer");
        };
        let _master = terminal.join().unwrap();
        assert!(answers.kitty && answers.finished);
        assert_eq!(answers.background, Some([0x29, 0x29, 0x29]));
        assert_eq!(keys, b"x\x16\x0f\x1b[A");
        assert_eq!(settings(&tty), before);
    }

    #[test]
    fn gives_up_when_the_terminal_says_nothing() {
        let (_master, tty) = pty();
        let before = settings(&tty);
        let Exchange::Answered { answers, keys } = exchange(&tty, Duration::ZERO).unwrap() else {
            panic!("didn't ask");
        };
        assert_eq!(answers, Answers::default());
        assert_eq!(keys, b"");
        assert_eq!(settings(&tty), before);
    }

    #[test]
    fn keys_already_typed_stop_it_asking() {
        let (master, tty) = pty();
        let before = settings(&tty);
        // Typed without Enter, so only raw mode counts it
        (&master).write_all(b"ls").unwrap();
        // Linux passes typed keys on asynchronously; once echoed, they're there
        let mut echo = [0; 2];
        (&master).read_exact(&mut echo).unwrap();
        assert_eq!(&echo, b"ls");
        // As in a loop of charts
        for _ in 0..3 {
            assert!(matches!(exchange(&tty, LONG).unwrap(), Exchange::Busy));
        }
        assert_eq!(settings(&tty), before);
        // Not echoed again: what the tty writes next comes straight after
        (&tty).write_all(b"|").unwrap();
        let mut next = [0; 1];
        (&master).read_exact(&mut next).unwrap();
        assert_eq!(&next, b"|");
        let mut raw = termios::tcgetattr(&tty).unwrap();
        raw.local_modes.remove(LocalModes::ICANON);
        raw.special_codes[SpecialCodeIndex::VMIN] = 0;
        raw.special_codes[SpecialCodeIndex::VTIME] = 1;
        termios::tcsetattr(&tty, OptionalActions::Now, &raw).unwrap();
        let mut typed = [0; 8];
        let n = (&tty).read(&mut typed).unwrap();
        assert_eq!(&typed[..n], b"ls");
    }

    #[test]
    fn a_whole_line_typed_ahead_leaves_the_terminal_alone() {
        let (master, tty) = pty();
        // A chart just before, as in a loop, which on macOS leaves PENDIN set
        assert!(matches!(
            exchange(&tty, Duration::ZERO).unwrap(),
            Exchange::Answered { .. }
        ));
        (&master).write_all(b"ls\r").unwrap();
        let (mut seen, mut byte) = (Vec::new(), [0; 1]);
        while !seen.ends_with(b"ls\r\n") {
            (&master).read_exact(&mut byte).unwrap();
            seen.push(byte[0]);
        }
        assert!(matches!(exchange(&tty, LONG).unwrap(), Exchange::Busy));
        // Turning canonical mode back on would set PENDIN on macOS, which
        // echoes the line again
        let settings = termios::tcgetattr(&tty).unwrap();
        assert!(!settings.local_modes.contains(LocalModes::PENDIN));
        (&tty).write_all(b"|").unwrap();
        (&master).read_exact(&mut byte).unwrap();
        assert_eq!(&byte, b"|");
        let mut typed = [0; 8];
        let n = (&tty).read(&mut typed).unwrap();
        assert_eq!(&typed[..n], b"ls\n");
    }

    #[test]
    fn a_terminal_already_in_raw_mode_isnt_asked() {
        let (_master, tty) = pty();
        let mut raw = termios::tcgetattr(&tty).unwrap();
        raw.local_modes
            .remove(LocalModes::ICANON | LocalModes::ECHO);
        termios::tcsetattr(&tty, OptionalActions::Now, &raw).unwrap();
        let before = settings(&tty);
        assert!(matches!(exchange(&tty, LONG).unwrap(), Exchange::Busy));
        assert_eq!(settings(&tty), before);
    }

    #[test]
    fn ctrl_c_interrupts() {
        let (master, tty) = pty();
        let before = settings(&tty);
        let terminal = terminal(master, b"\x1b]10;rgb:0/0/0\x1b\\\x03\x1b[?62c".to_vec());
        assert!(matches!(
            exchange(&tty, LONG).unwrap(),
            Exchange::Interrupted
        ));
        let _master = terminal.join().unwrap();
        assert_eq!(settings(&tty), before);
    }
}
