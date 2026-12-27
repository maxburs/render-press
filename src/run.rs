//! What `render` does once it has parsed its flags: reads the table, plans
//! the chart, then prints the plan or explains it, writes a file, or draws
//! it inline; and `render draw`, which draws a plan from the Nushell module.

use std::io::{self, Read, Write};
use std::path::Path;

use render_press::charts::{self, Common, Plan};
use render_press::draw::{Height, Style, TerminalColors, Theme};
use render_press::input;
use render_press::kit::scene::{Compression, Scene};
use render_press::kit::terminal;
use render_press::plan::{Options, Zone};

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum DrawTo {
    Terminal,
    Png,
    Svg,
}

#[derive(Clone, Copy)]
enum WarningMode {
    All,
    New,
}

pub(crate) fn chart(command: charts::Command) -> Result<(), String> {
    let (request, common) = command.split();
    let bytes = match &common.file {
        Some(path) => std::fs::read(path).map_err(|e| {
            format!(
                "render {}: can't read {}: {e}",
                request.chart(),
                path.display()
            )
        })?,
        None => read_stdin()?,
    };
    let table = input::read(&bytes).map_err(|e| format!("render {}: {e}", request.chart()))?;
    let zone = Zone::local();
    let options = Options {
        detect_types: !common.no_detect_types,
        types: common.types.clone(),
        today: zone.today(),
        zone,
    };
    let plan = charts::plan(table, &request, options).map_err(|e| e.to_string())?;
    finish(&plan, &common)
}

fn finish(plan: &Plan, common: &Common) -> Result<(), String> {
    if common.plan {
        // The plan is a string, so Nushell passes it to `render draw` as it is
        let made = serde_json::json!({
            "summary": plan.summary(),
            "warnings": plan.warnings(),
            "info": plan.info(),
            "plan": serde_json::to_string(plan).expect("plans serialize"),
        });
        return write_stdout(made.to_string().as_bytes());
    }
    if common.explain {
        return write_stdout(format!("{:#}\n", plan.explain()).as_bytes());
    }
    if common.verbose {
        for info in plan.info() {
            eprintln!("render {}: {info}", plan.chart());
        }
    }
    match &common.out {
        Some(out) => save(plan, out, common.theme, common.height),
        None => show(plan, common.theme, common.height, WarningMode::All),
    }
}

/// `render draw`: draws a plan from stdin.
pub(crate) fn draw(
    to: DrawTo,
    theme: Option<Theme>,
    width: Option<u32>,
    height: Option<u16>,
) -> Result<(), String> {
    let plan: Plan = serde_json::from_slice(&read_stdin()?)
        .map_err(|e| format!("render draw: not a plan: {e}"))?;
    let saved = Style {
        theme: theme.unwrap_or(Theme::Light),
        width: width.unwrap_or(800),
        height: fill(height).unwrap_or(Height::Auto),
    };
    match to {
        DrawTo::Terminal => show(&plan, theme, height, WarningMode::New),
        DrawTo::Png => {
            write_stdout(&scene(&plan, &saved, WarningMode::New).png(Compression::Balanced))
        }
        DrawTo::Svg => write_stdout(scene(&plan, &saved, WarningMode::New).svg().as_bytes()),
    }
}

fn scene(plan: &Plan, style: &Style, mode: WarningMode) -> Scene {
    let (scene, layout_warnings) = plan.scene_with_warnings(style);
    let warnings = match mode {
        WarningMode::All => plan.warnings_for_draw(&layout_warnings),
        WarningMode::New => plan.warnings_for_redraw(&layout_warnings),
    };
    for warning in warnings {
        eprintln!("render {}: warning: {warning}", plan.chart());
    }
    scene
}

/// `--height` rows as a height to fill.
fn fill(rows: Option<u16>) -> Option<Height> {
    rows.map(|rows| Height::Fill(u32::from(rows) * terminal::PIXELS_PER_ROW))
}

fn show(
    plan: &Plan,
    theme: Option<Theme>,
    rows: Option<u16>,
    mode: WarningMode,
) -> Result<(), String> {
    let env = terminal::Env::current();
    let didnt_draw = |why: terminal::Unsupported| {
        if matches!(mode, WarningMode::All) {
            for warning in plan.warnings() {
                eprintln!("render {}: warning: {warning}", plan.chart());
            }
        }
        format!(
            "render: didn't draw a {} ({}): {why}. Use --out chart.png or --out chart.md to write a file, or --explain.",
            plan.chart(),
            plan.summary()
        )
    };
    let fit = terminal::fit(&env).map_err(didnt_draw)?;
    let answers = if queries_off() {
        None
    } else {
        match terminal::ask() {
            terminal::Outcome::Answered(answers) => Some(answers),
            terminal::Outcome::Skipped => None,
            terminal::Outcome::Interrupted => std::process::exit(130),
        }
    };
    if let Some(answers) = &answers {
        terminal::images_on(&env, answers).map_err(didnt_draw)?;
    }
    let terminal_theme = answers.and_then(|a| {
        Some(Theme::Terminal(TerminalColors {
            foreground: a.foreground?,
            background: a.background?,
            ansi: a.ansi,
        }))
    });
    let style = Style {
        theme: theme.or(terminal_theme).unwrap_or(Theme::Dark),
        width: fit.width,
        height: fill(rows).unwrap_or(fit.max_height.map_or(Height::Auto, Height::AtMost)),
    };
    let png = scene(plan, &style, mode).png(Compression::Fast);
    terminal::show(&png, &fit, &mut io::stdout().lock()).map_err(|e| format!("render: {e}"))
}

/// `RENDER_NO_QUERIES=1` stops `render` asking the terminal for its colors.
fn queries_off() -> bool {
    std::env::var_os("RENDER_NO_QUERIES").is_some_and(|v| !v.is_empty() && v != "0")
}

fn save(plan: &Plan, out: &Path, theme: Option<Theme>, rows: Option<u16>) -> Result<(), String> {
    let style = Style {
        theme: theme.unwrap_or(Theme::Light),
        height: fill(rows).unwrap_or(Height::Auto),
        ..Style::saved()
    };
    let write = |path: &Path, bytes: &[u8]| {
        std::fs::write(path, bytes)
            .map_err(|e| format!("render: can't write {}: {e}", path.display()))
    };
    let what = format!(
        "{}: {}",
        plan.chart(),
        plan.title().map_or_else(|| plan.summary(), str::to_owned)
    );
    match out.extension().and_then(|e| e.to_str()) {
        Some("png") => {
            write(
                out,
                &scene(plan, &style, WarningMode::All).png(Compression::Balanced),
            )?;
            println!("wrote {} ({what})", out.display());
        }
        Some("svg") => {
            write(out, scene(plan, &style, WarningMode::All).svg().as_bytes())?;
            println!("wrote {} ({what})", out.display());
        }
        Some("md") => {
            let png = out.with_extension("png");
            write(
                &png,
                &scene(plan, &style, WarningMode::All).png(Compression::Balanced),
            )?;
            let name = png.file_name().expect("has a file name").to_string_lossy();
            let alt = markdown_text(&what);
            write(out, format!("![{alt}]({name})\n").as_bytes())?;
            println!("wrote {} and {} ({what})", out.display(), png.display());
        }
        _ => {
            return Err(format!(
                "render {}: --out must end in .png, .svg or .md",
                plan.chart()
            ));
        }
    }
    Ok(())
}

/// Text that Markdown shows as it is, on one line, such as an image's
/// description: what it would read as syntax is escaped, except `_` inside
/// a word, as in `active_users`, which can't start or end emphasis.
fn markdown_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let inside_word = |i: Option<usize>| {
            i.and_then(|i| chars.get(i))
                .is_some_and(|c| c.is_alphanumeric())
        };
        match c {
            '\r' | '\n' => {
                if !(c == '\n' && i > 0 && chars[i - 1] == '\r') {
                    out.push(' ');
                }
            }
            '_' if inside_word(i.checked_sub(1)) && inside_word(Some(i + 1)) => out.push(c),
            '\\' | '*' | '_' | '`' | '~' | '[' | ']' | '<' | '&' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn read_stdin() -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("render: can't read stdin: {e}"))?;
    Ok(bytes)
}

pub(crate) fn write_stdout(bytes: &[u8]) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(bytes)
        .and_then(|()| stdout.flush())
        .map_err(|e| format!("render: {e}"))
}

#[cfg(test)]
mod tests {
    use super::markdown_text;

    #[test]
    fn markdown_text_shows_as_written_on_one_line() {
        assert_eq!(
            markdown_text("p99 of /api/*/logs\r\n[web] & `db`_v2 _x_ a\\b"),
            "p99 of /api/\\*/logs \\[web\\] \\& \\`db\\`\\_v2 \\_x\\_ a\\\\b"
        );
        assert_eq!(markdown_text("y=active_users"), "y=active_users");
    }
}
