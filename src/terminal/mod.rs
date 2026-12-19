//! Shows a PNG inline in terminals known to support the kitty graphics
//! protocol: iTerm2, VS Code and kitty, and asks them for their colors and
//! whether images are on. It writes nothing when output is captured.

use std::fmt;
use std::io::{self, IsTerminal, Write};

use base64::Engine;

#[cfg(unix)]
mod query;

#[cfg(unix)]
pub use query::ask;

/// Asks only on Unix.
#[cfg(not(unix))]
pub fn ask() -> Outcome {
    Outcome::Skipped
}

pub type Rgb = [u8; 3];

/// What the terminal said when [`ask`]ed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Answers {
    pub foreground: Option<Rgb>,
    pub background: Option<Rgb>,
    /// The 16 ANSI colors: the 8 normal ones, then the 8 bright ones.
    pub ansi: [Option<Rgb>; 16],
    /// Whether it answered the kitty graphics query, so shows kitty images.
    pub kitty: bool,
    /// Whether it answered DA1, asked last, so it won't answer anything else.
    pub finished: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// It didn't ask: turned off, not in the foreground, keys were waiting,
    /// or an error.
    Skipped,
    /// Ctrl-C was typed while it read the replies.
    Interrupted,
    Answered(Answers),
}

/// Whether the terminal's answers allow an image: one that answered DA1 but
/// not the kitty query doesn't show kitty images.
pub fn images_on(env: &Env, answers: &Answers) -> Result<(), Unsupported> {
    if !answers.finished || answers.kitty {
        return Ok(());
    }
    // GNU screen inside VS Code keeps TERM_PROGRAM=vscode
    let vscode = env.term_program.as_deref() == Some("vscode")
        && !env.term.as_deref().is_some_and(|t| t.starts_with("screen"));
    Err(Unsupported::ImagesOff { vscode })
}

/// What `render` knows about where its output goes.
#[derive(Debug, Clone, PartialEq)]
pub struct Env {
    pub stdout_is_terminal: bool,
    pub term_program: Option<String>,
    pub term: Option<String>,
    /// Columns and rows, when stdout is a terminal.
    pub size: Option<(u16, u16)>,
}

impl Env {
    pub fn current() -> Env {
        Env {
            stdout_is_terminal: io::stdout().is_terminal(),
            term_program: std::env::var("TERM_PROGRAM").ok(),
            term: std::env::var("TERM").ok(),
            size: terminal_size::terminal_size().map(|(w, h)| (w.0, h.0)),
        }
    }
}

/// Why a chart can't be shown here.
#[derive(Debug, Clone, PartialEq)]
pub enum Unsupported {
    NotATerminal,
    UnknownTerminal {
        term_program: Option<String>,
        term: Option<String>,
    },
    /// It answered, but not that it shows images.
    ImagesOff {
        vscode: bool,
    },
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unsupported::NotATerminal => f.write_str("output isn't a terminal"),
            Unsupported::UnknownTerminal { term_program, term } => write!(
                f,
                "TERM_PROGRAM={} TERM={} isn't known to show images",
                term_program.as_deref().unwrap_or(""),
                term.as_deref().unwrap_or("")
            ),
            Unsupported::ImagesOff { vscode: true } => f.write_str(
                "VS Code's terminal didn't answer that it shows images: turn on \
                 terminal.integrated.enableImages in its settings, and check \
                 terminal.integrated.gpuAcceleration isn't off",
            ),
            Unsupported::ImagesOff { vscode: false } => {
                f.write_str("the terminal didn't answer that it shows images")
            }
        }
    }
}

/// How big to draw a chart so it fits the terminal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// Columns the image spans; the terminal scales it to fit them.
    pub columns: u16,
    /// Width to draw at, in CSS pixels.
    pub width: u32,
    /// The tallest the chart can be without scrolling its top off screen.
    pub max_height: Option<u32>,
}

/// Columns to fill when the terminal doesn't say how wide it is.
const DEFAULT_COLUMNS: u16 = 100;
/// Charts are drawn 8 CSS pixels per column.
const PIXELS_PER_COLUMN: u32 = 8;
/// Terminal cells are about twice as tall as wide, so a row is about 16 CSS
/// pixels; erring low keeps the chart on screen. `--height` counts rows of
/// this size in files too.
pub const PIXELS_PER_ROW: u32 = 16;
/// Rows kept free for the prompt and the command above the chart.
const SPARE_ROWS: u16 = 4;

/// Where a chart can be shown and how big, or why it can't be.
pub fn fit(env: &Env) -> Result<Fit, Unsupported> {
    if !env.stdout_is_terminal {
        return Err(Unsupported::NotATerminal);
    }
    let known = matches!(env.term_program.as_deref(), Some("iTerm.app" | "vscode"))
        || env.term.as_deref() == Some("xterm-kitty");
    if !known {
        return Err(Unsupported::UnknownTerminal {
            term_program: env.term_program.clone(),
            term: env.term.clone(),
        });
    }
    let (columns, rows) = env.size.unwrap_or((DEFAULT_COLUMNS, 0));
    let columns = columns.max(1);
    let max_height = (rows > SPARE_ROWS).then(|| u32::from(rows - SPARE_ROWS) * PIXELS_PER_ROW);
    Ok(Fit {
        columns,
        width: u32::from(columns) * PIXELS_PER_COLUMN,
        max_height,
    })
}

/// Writes the PNG as a kitty graphics escape, in 4096-byte chunks with
/// replies turned off, then a newline.
pub fn show(png: &[u8], fit: &Fit, out: &mut impl Write) -> io::Result<()> {
    let data = base64::engine::general_purpose::STANDARD.encode(png);
    let chunks: Vec<&[u8]> = data.as_bytes().chunks(4096).collect();
    for (i, chunk) in chunks.iter().enumerate() {
        let more = u8::from(i + 1 < chunks.len());
        if i == 0 {
            write!(out, "\x1b_Ga=T,f=100,q=2,c={},m={more};", fit.columns)?;
        } else {
            write!(out, "\x1b_Gq=2,m={more};")?;
        }
        out.write_all(chunk)?;
        out.write_all(b"\x1b\\")?;
    }
    out.write_all(b"\n")?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(term_program: Option<&str>, term: Option<&str>) -> Env {
        Env {
            stdout_is_terminal: true,
            term_program: term_program.map(str::to_owned),
            term: term.map(str::to_owned),
            size: Some((120, 40)),
        }
    }

    #[test]
    fn known_terminals_fill_their_width() {
        for env in [
            env(Some("iTerm.app"), None),
            env(Some("vscode"), None),
            env(None, Some("xterm-kitty")),
        ] {
            assert_eq!(
                fit(&env),
                Ok(Fit {
                    columns: 120,
                    width: 960,
                    max_height: Some(576)
                })
            );
        }
        let unknown_size = Env {
            size: None,
            ..env(Some("vscode"), None)
        };
        assert_eq!(fit(&unknown_size).map(|f| f.columns), Ok(100));
    }

    #[test]
    fn other_terminals_and_captured_output_are_unsupported() {
        assert!(matches!(
            fit(&env(Some("Apple_Terminal"), None)),
            Err(Unsupported::UnknownTerminal { .. })
        ));
        let captured = Env {
            stdout_is_terminal: false,
            ..env(Some("iTerm.app"), None)
        };
        assert_eq!(fit(&captured), Err(Unsupported::NotATerminal));
    }

    #[test]
    fn images_are_off_when_only_da1_is_answered() {
        let off = Answers {
            finished: true,
            ..Answers::default()
        };
        assert_eq!(
            images_on(&env(Some("vscode"), Some("xterm-256color")), &off),
            Err(Unsupported::ImagesOff { vscode: true })
        );
        assert_eq!(
            images_on(&env(Some("vscode"), Some("screen-256color")), &off),
            Err(Unsupported::ImagesOff { vscode: false })
        );
        let on = Answers { kitty: true, ..off };
        assert_eq!(images_on(&env(Some("vscode"), None), &on), Ok(()));
        let silent = Answers::default();
        assert_eq!(images_on(&env(Some("vscode"), None), &silent), Ok(()));
    }

    #[test]
    fn narrow_terminals_draw_narrow_charts() {
        let narrow = Env {
            size: Some((60, 3)),
            ..env(Some("vscode"), None)
        };
        assert_eq!(
            fit(&narrow),
            Ok(Fit {
                columns: 60,
                width: 480,
                max_height: None
            })
        );
    }

    #[test]
    fn large_images_are_sent_in_chunks() {
        let fit = Fit {
            columns: 80,
            width: 640,
            max_height: None,
        };
        let mut out = Vec::new();
        show(&[0u8; 4000], &fit, &mut out).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(out.starts_with("\x1b_Ga=T,f=100,q=2,c=80,m=1;"));
        assert!(out.contains("\x1b\\\x1b_Gq=2,m=0;"));
        assert!(out.ends_with("\x1b\\\n"));
    }
}
