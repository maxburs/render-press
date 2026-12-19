//! Asks the terminal for its colors, cell size and image support the way
//! `render` could: through /dev/tty, so it works with stdin piped, in raw mode,
//! with every query sent at once and DA1 last, giving up after a timeout.
//! Prints what came back as JSON. A spike for ../../README.md; Rust 1.99,
//! libc 0.2, macOS.
//!
//!   query-terminal [--only fg,bg,palette,cell,window,kitty] [--timeout-ms 1000]
//!                  [--wait-ms 0] [--skip-if-pending] [--push-back] [--json out.json]
//!
//! --wait-ms waits before querying, so a test can type ahead. --skip-if-pending
//! doesn't query when keys are waiting to be read, checking after switching to
//! raw mode too, since a line without Enter is counted only then. --push-back
//! puts bytes that weren't replies back in the terminal's input with TIOCSTI.
//! `polls` in the JSON counts the waits for input; it showed that poll() spins
//! on /dev/tty on macOS, where select() waits.

use std::fs::OpenOptions;
use std::io::{self, IsTerminal, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

fn queries(only: &[String]) -> String {
    let mut all = vec![
        ("fg", "\x1b]10;?\x1b\\".to_string()),
        ("bg", "\x1b]11;?\x1b\\".to_string()),
        (
            "palette",
            (0..16).map(|i| format!("\x1b]4;{i};?\x1b\\")).collect(),
        ),
        ("cell", "\x1b[16t".to_string()),
        ("window", "\x1b[14t".to_string()),
        (
            "kitty",
            "\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\".to_string(),
        ),
    ];
    if !only.is_empty() {
        all.retain(|(name, _)| only.iter().any(|o| o == name));
    }
    let mut out: String = all.into_iter().map(|(_, q)| q).collect();
    out.push_str("\x1b[c");
    out
}

/// One escape sequence from the terminal, or a byte that isn't part of one.
enum Token {
    Reply(String),
    Stray(u8),
    /// The rest of the buffer may be the start of a reply.
    Incomplete,
}

fn next_token(buf: &[u8]) -> (Token, usize) {
    if buf[0] != 0x1b {
        return (Token::Stray(buf[0]), 1);
    }
    let Some(&kind) = buf.get(1) else {
        return (Token::Incomplete, 0);
    };
    let end = match kind {
        // OSC, APC and DCS end with BEL or ST.
        b']' | b'_' | b'P' => (2..buf.len()).find_map(|i| match buf[i] {
            0x07 => Some(i + 1),
            b'\\' if buf[i - 1] == 0x1b => Some(i + 1),
            _ => None,
        }),
        // CSI ends with a byte from @ to ~.
        b'[' => (2..buf.len())
            .find(|&i| (0x40..=0x7e).contains(&buf[i]))
            .map(|i| i + 1),
        _ => return (Token::Stray(buf[0]), 1),
    };
    match end {
        Some(end) => (
            Token::Reply(String::from_utf8_lossy(&buf[..end]).into_owned()),
            end,
        ),
        None => (Token::Incomplete, 0),
    }
}

fn name_reply(reply: &str) -> String {
    let (kind, body) = (&reply[1..2], &reply[2..]);
    match kind {
        "]" if body.starts_with("10;") => format!("fg {}", trim_st(&body[3..])),
        "]" if body.starts_with("11;") => format!("bg {}", trim_st(&body[3..])),
        "]" if body.starts_with("4;") => format!("palette {}", trim_st(&body[2..])),
        "_" if body.starts_with('G') => format!("kitty {}", trim_st(&body[1..])),
        "[" if body.starts_with("6;") && body.ends_with('t') => format!("cell {body}"),
        "[" if body.starts_with("4;") && body.ends_with('t') => format!("window {body}"),
        "[" if body.starts_with('?') && body.ends_with('c') => format!("da1 {body}"),
        _ => format!("other {reply:?}"),
    }
}

fn trim_st(s: &str) -> &str {
    s.trim_end_matches('\x07').trim_end_matches("\x1b\\")
}

fn fionread(fd: i32) -> i32 {
    let mut n: libc::c_int = 0;
    let rc = unsafe { libc::ioctl(fd, libc::FIONREAD, &mut n) };
    if rc == -1 { -1 } else { n }
}

/// Waits until `fd` can be read or `timeout` passes. Uses select, because on
/// macOS poll on /dev/tty returns POLLNVAL at once, so a poll loop spins.
fn readable(fd: i32, timeout: Duration) -> bool {
    let mut tv = libc::timeval {
        tv_sec: timeout.as_secs() as libc::time_t,
        tv_usec: timeout.subsec_micros() as libc::suseconds_t,
    };
    unsafe {
        let mut set: libc::fd_set = std::mem::zeroed();
        libc::FD_SET(fd, &mut set);
        libc::select(
            fd + 1,
            &mut set,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut tv,
        ) > 0
            && libc::FD_ISSET(fd, &set)
    }
}

fn main() -> io::Result<()> {
    let mut only = Vec::new();
    let mut timeout = Duration::from_millis(1000);
    let mut wait = Duration::ZERO;
    let mut skip_if_pending = false;
    let mut push_back = false;
    let mut json_path = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().expect("missing value");
        match arg.as_str() {
            "--only" => only = value().split(',').map(String::from).collect(),
            "--timeout-ms" => timeout = Duration::from_millis(value().parse().unwrap()),
            "--wait-ms" => wait = Duration::from_millis(value().parse().unwrap()),
            "--skip-if-pending" => skip_if_pending = true,
            "--push-back" => push_back = true,
            "--json" => json_path = Some(value()),
            _ => panic!("unknown argument {arg}"),
        }
    }

    let stdin_is_terminal = io::stdin().is_terminal();
    if !stdin_is_terminal {
        // Like `render draw`, which reads its plan from stdin.
        io::stdin().read_to_end(&mut Vec::new())?;
    }
    std::thread::sleep(wait);

    let mut tty = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
        .open("/dev/tty")?;
    let fd = tty.as_raw_fd();
    let pending_before = fionread(fd);

    let mut report = json!({
        "stdin_is_terminal": stdin_is_terminal,
        "pending_before": pending_before,
    });
    let mut saved: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(fd, &mut saved) } == -1 {
        return Err(io::Error::last_os_error());
    }
    let mut raw = saved;
    raw.c_lflag &= !(libc::ICANON | libc::ECHO);
    raw.c_cc[libc::VMIN] = 0;
    raw.c_cc[libc::VTIME] = 0;
    // TCSANOW: TCSAFLUSH would throw away keys typed ahead.
    unsafe { libc::tcsetattr(fd, libc::TCSANOW, &raw) };
    let pending_after_raw = fionread(fd);
    report["pending_after_raw"] = json!(pending_after_raw);
    // Keys typed ahead show up only once canonical mode is off, if the line
    // isn't finished. Put the mode back without reading them.
    if skip_if_pending && (pending_before > 0 || pending_after_raw > 0) {
        unsafe { libc::tcsetattr(fd, libc::TCSANOW, &saved) };
        report["skipped"] = json!(true);
        return finish(report, json_path);
    }

    let start = Instant::now();
    tty.write_all(queries(&only).as_bytes())?;
    tty.flush()?;

    let mut buf = Vec::new();
    let mut replies = Vec::new();
    let mut stray = Vec::new();
    let mut done = false;
    let mut polls = 0u64;
    while !done {
        let left = timeout.saturating_sub(start.elapsed());
        if left.is_zero() {
            break;
        }
        polls += 1;
        if !readable(fd, left) {
            continue;
        }
        let mut chunk = [0u8; 4096];
        let n = match tty.read(&mut chunk) {
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
            Err(e) => return Err(e),
        };
        buf.extend_from_slice(&chunk[..n]);
        let at = start.elapsed().as_secs_f64() * 1000.0;
        let mut used = 0;
        while used < buf.len() {
            match next_token(&buf[used..]) {
                (Token::Incomplete, _) => break,
                (Token::Stray(b), len) => {
                    stray.push(b);
                    used += len;
                }
                (Token::Reply(r), len) => {
                    let named = name_reply(&r);
                    done |= named.starts_with("da1");
                    replies.push(json!({"at_ms": (at * 10.0).round() / 10.0, "reply": named}));
                    used += len;
                }
            }
        }
        buf.drain(..used);
    }
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    report["polls"] = json!(polls);
    unsafe { libc::tcsetattr(fd, libc::TCSANOW, &saved) };

    if push_back {
        for b in &stray {
            unsafe { libc::ioctl(fd, libc::TIOCSTI, b as *const u8) };
        }
    }
    report["elapsed_ms"] = json!((elapsed * 10.0).round() / 10.0);
    report["timed_out"] = json!(!done);
    report["replies"] = Value::Array(replies);
    report["stray"] = json!(String::from_utf8_lossy(&stray));
    report["left_in_buffer"] = json!(String::from_utf8_lossy(&buf));
    finish(report, json_path)
}

fn finish(report: Value, json_path: Option<String>) -> io::Result<()> {
    let text = serde_json::to_string_pretty(&report).unwrap();
    match json_path {
        Some(path) => std::fs::write(path, text + "\n"),
        None => {
            println!("{text}");
            Ok(())
        }
    }
}
