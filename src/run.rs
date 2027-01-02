//! What `render` does once it has parsed its flags: reads the table, plans
//! the chart, then prints the plan or explains it, writes a file, or draws
//! it inline; and `render draw`, which draws a plan from the Nushell module.

use std::io::{self, Read, Write};
use std::path::Path;

use render_press::charts::{self, Common, Drawn, Plan, Request};
use render_press::draw::{Height, Style, TerminalColors, Theme};
use render_press::input;
use render_press::kit::scene::{Compression, Scene};
use render_press::kit::terminal;
use render_press::plan::{Error, Options, Zone};
use serde_json::{Value, json};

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

/// Why `render` didn't make a chart.
struct Failure {
    /// What stderr gets.
    text: String,
    // The same, in the parts `--explain` prints.
    error: String,
    help: Option<String>,
    warnings: Vec<String>,
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Failure {
            text: error.to_string(),
            error: error.message,
            help: error.help,
            warnings: error.warnings,
        }
    }
}

/// From text that starts with `render: ` or the chart, as in
/// `render linechart: `, and can end with help on a line of its own.
impl From<String> for Failure {
    fn from(text: String) -> Self {
        let (_, message) = text.split_once(": ").unwrap_or(("", &text));
        let (error, help) = match message.split_once("\nhelp: ") {
            Some((error, help)) => (error, Some(help.to_owned())),
            None => (message, None),
        };
        Failure {
            error: error.to_owned(),
            help,
            warnings: Vec::new(),
            text,
        }
    }
}

/// What to tell `--explain` if the next step fails.
#[derive(Default)]
struct SoFar {
    warnings: Vec<String>,
    wrote: Vec<String>,
}

pub(crate) fn chart(command: charts::Command) -> Result<(), String> {
    let (request, common) = command.split();
    let mut so_far = SoFar::default();
    make(&request, &common, &mut so_far).map_err(|failure| {
        if common.explain {
            let mut warnings = so_far.warnings;
            warnings.retain(|w| !failure.warnings.contains(w));
            warnings.extend(failure.warnings);
            let mut out = json!({
                "chart": request.chart(),
                "wrote": so_far.wrote,
                "warnings": warnings,
                "error": failure.error,
            });
            if let Some(help) = failure.help {
                out["help"] = help.into();
            }
            // If this can't be printed either, the first failure matters more.
            let _ = write_stdout(a_line_each(&out).as_bytes());
        }
        failure.text
    })
}

fn make(request: &Request, common: &Common, so_far: &mut SoFar) -> Result<(), Failure> {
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
    so_far.warnings.clone_from(&table.warnings);
    let options = Options {
        detect_types: !common.no_detect_types,
        types: common.types.clone(),
        zone: Zone::local(),
    };
    let plan = charts::plan(table, request, options)?;
    so_far.warnings = plan.warnings();
    finish(&plan, common, so_far)
}

fn finish(plan: &Plan, common: &Common, so_far: &mut SoFar) -> Result<(), Failure> {
    if common.plan {
        // The plan is a string, so Nushell passes it to `render draw` as it is
        let made = json!({
            "summary": plan.summary(),
            "warnings": plan.warnings(),
            "info": plan.info(),
            "plan": serde_json::to_string(plan).expect("plans serialize"),
        });
        return Ok(write_stdout(made.to_string().as_bytes())?);
    }
    let saved = Style {
        theme: common.theme.unwrap_or(Theme::Light),
        height: fill(common.height).unwrap_or(Height::Auto),
        ..Style::saved()
    };
    if common.explain {
        match &common.out {
            Some(out) => save(plan, out, &saved, true, so_far)?,
            None => so_far.warnings = plan.draw(&saved).warnings,
        }
        let explained = plan.explain(&so_far.warnings, &so_far.wrote);
        return Ok(write_stdout(a_line_each(&explained).as_bytes())?);
    }
    if common.verbose {
        for info in plan.info() {
            eprintln!("render {}: {info}", plan.chart());
        }
    }
    match &common.out {
        Some(out) => {
            save(plan, out, &saved, false, so_far)?;
            println!("wrote {} ({})", so_far.wrote.join(" and "), described(plan));
            Ok(())
        }
        None => Ok(show(plan, common.theme, common.height, WarningMode::All)?),
    }
}

/// A JSON object with each field on its own line, and each item too if a list
/// is long and its items aren't short names.
fn a_line_each(object: &Value) -> String {
    let field = |(key, value): (&String, &Value)| {
        let mut text = value.to_string();
        if let Some(items) = value.as_array().filter(|_| text.len() > 100) {
            let items: Vec<String> = items.iter().map(Value::to_string).collect();
            if items.iter().any(|item| item.len() > 40) {
                text = format!("[\n    {}\n  ]", items.join(",\n    "));
            }
        }
        format!("  {}: {text}", Value::from(key.as_str()))
    };
    let fields: Vec<String> = object
        .as_object()
        .into_iter()
        .flatten()
        .map(field)
        .collect();
    format!("{{\n{}\n}}\n", fields.join(",\n"))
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
    let Drawn {
        scene,
        mut warnings,
        ..
    } = plan.draw(style);
    if matches!(mode, WarningMode::New) {
        let planned = plan.warnings();
        warnings.retain(|warning| !planned.contains(warning));
    }
    print_warnings(plan, &warnings);
    scene
}

fn print_warnings(plan: &Plan, warnings: &[String]) {
    for warning in warnings {
        eprintln!("render {}: warning: {warning}", plan.chart());
    }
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
            print_warnings(plan, &plan.warnings());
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

/// Draws the chart into `out`, and prints its warnings, unless they're to be
/// `explained` and nothing fails.
fn save(
    plan: &Plan,
    out: &Path,
    style: &Style,
    explained: bool,
    so_far: &mut SoFar,
) -> Result<(), Failure> {
    let extension = out.extension().and_then(|e| e.to_str()).unwrap_or_default();
    if !["png", "svg", "md"].contains(&extension) {
        let chart = plan.chart();
        return Err(format!("render {chart}: --out must end in .png, .svg or .md").into());
    }
    let drawn = plan.draw(style);
    so_far.warnings.clone_from(&drawn.warnings);
    let written = write_files(plan, &drawn.scene, out, extension, &mut so_far.wrote);
    if !explained || written.is_err() {
        print_warnings(plan, &drawn.warnings);
    }
    Ok(written?)
}

/// Writes `out`, and a Markdown file's PNG beside it, adding each to `wrote`.
fn write_files(
    plan: &Plan,
    scene: &Scene,
    out: &Path,
    extension: &str,
    wrote: &mut Vec<String>,
) -> Result<(), String> {
    let mut write = |path: &Path, bytes: &[u8]| {
        let name = path.display().to_string();
        std::fs::write(path, bytes).map_err(|e| format!("render: can't write {name}: {e}"))?;
        wrote.insert(0, name);
        Ok(())
    };
    match extension {
        "svg" => write(out, scene.svg().as_bytes()),
        "png" => write(out, &scene.png(Compression::Balanced)),
        _ => {
            let png = out.with_extension("png");
            write(&png, &scene.png(Compression::Balanced))?;
            let name = png.file_name().expect("has a file name").to_string_lossy();
            let alt = markdown_text(&described(plan));
            write(out, format!("![{alt}]({name})\n").as_bytes())
        }
    }
}

/// What a file's chart is, such as `linechart: x=day y=users`.
fn described(plan: &Plan) -> String {
    let title = plan.title().map_or_else(|| plan.summary(), str::to_owned);
    format!("{}: {title}", plan.chart())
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
