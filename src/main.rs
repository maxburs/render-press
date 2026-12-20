use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use render_press::draw::{self, Height, Style, TerminalColors, Theme};
use render_press::input;
use render_press::kit::terminal;
use render_press::plan::{self, Options, Plan, Request, Zone};

/// Draw a chart of a table inline in the terminal, picking the columns by itself
#[derive(Parser)]
#[command(name = "render", version, after_long_help = RENDER_HELP)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

const RENDER_HELP: &str = "\
render reads a table: CSV with a header row, a JSON array of records, or JSON
Lines, from a file or stdin. Text that reads as numbers, bools or ISO 8601
dates is read as them. One other value in a column, such as unavailable, keeps
the whole column as text, though empty cells don't. It picks the columns
itself, so shape the table first, by selecting, renaming or filtering columns,
and use flags only when it picks wrong. `render <COMMAND> --help` says how each
chart picks.

Times with an offset, such as Z or -07:00, are drawn in the local time zone:
the one TZ names, else the system's. The axis shows the zone, such as PDT/PST;
set TZ=UTC for UTC. Times without an offset are drawn as written, unless a
column or span mixes them with times that have one: then they're read as
local time.

It draws inline in iTerm2, kitty and VS Code's terminal, as wide as the
terminal and no taller than it. It asks the terminal for its colors and
whether it shows images, and draws in dark colors if it gets no colors;
--theme dark or light draws in fixed colors instead, and RENDER_NO_QUERIES=1
stops it asking. --height sets its height in terminal rows, though timelines
and flame charts stop short once their bars are as thick as they get.
Elsewhere, or when stdout isn't a terminal, as in a script or a coding agent,
it says why on stderr and exits with 1: use --out to write a file, or
--explain to see the columns it picked. It does the same when the terminal
answers without saying it shows images, as VS Code's does until
terminal.integrated.enableImages is on. It warns on stderr and under the
chart when it leaves data out, such as CSV fields past the header, or when
the data could mislead, such as a few words keeping a column as text or times
with no offset read as local time.

Examples:
  render linechart daily-users.csv
  render timeline --out runs.png < ci-runs.json
  render flamechart --explain run-steps.json";

const LINECHART_HELP: &str = "\
How it picks columns, unless flags name them:
  --x   the first datetime, preferring names like time, date or *_at; else a
        number or duration already sorted in the input, if another measure is
        left for y; else the row number
  --y   every number, duration and file size left, except columns named like
        IDs (id, uuid, *_id); bools, drawn as steps, only if there's nothing
        else
  --by  text columns whose values repeat, each kept if it splits the rows
        further: one line for each value

It draws at most 10 lines, counting each measure in each series. When it
leaves some out, it keeps those with the largest totals if they're counts,
durations or sizes, else the first. A wide table, with a column for each
series, works as it is. Measures whose units or ranges differ get their own
panels, which share the x axis. Irregular times, as from sensors that report
on change, are drawn as steps.

Examples:
  render linechart daily-users.csv
  render linechart --y active_users --by platform daily-users.csv
  render linechart --out users.png daily-users.csv";

const TIMELINE_HELP: &str = "\
Rows are intervals when they have an end: --end or --duration, a datetime
named like an end (end, finished_at, completed_at, until), or a duration
column, such as a number named took_ms. Otherwise they're state changes, as in
Home Assistant history: each state lasts until its lane's next change, and the
last one runs to the end of the data.

How it picks columns, unless flags name them:
  --start  a datetime named like a start (started_at, created_at), or for
           state changes, like a change (last_changed); else the first
           datetime
  --by     a text column whose values repeat and that isn't named like a
           state, such as entity_id or stage: one lane for each value
  --color  a column named like a state (state, status, result, conclusion),
           else another text column that tells a lane's rows apart

Common states have fixed colors: on, ok and success are green; off, idle and
skipped are gray; unavailable, error and failed are red. It draws at most 24
rows of lanes, counting the extra rows that overlapping spans take.

Examples:
  render timeline ci-runs.json
  render timeline --by branch --out runs.png ci-runs.json";

const FLAMECHART_HELP: &str = "\
Each span is drawn on the row below its parent. Siblings that overlap in time,
such as parallel jobs, each get a band of rows. It draws at most 64 rows, and
leaves out the deepest levels past that.

How it picks columns, unless flags name them:
  --parent  a column named like a parent (parent_id, parentId, parent,
  --id      parent_span_id), and the id it points into (id, span_id)
  --path    without those, a column named like a path (path, stack, frames):
            a list, or text split on ; or /
  --start   a datetime named like a start, else the first datetime
  --end     a datetime named like an end, else a duration column
  --name    a text column named like a name (name, task, step, operation),
            else the text column with the most values
  --color   a column named like a state (result, status), else the name

Examples:
  render flamechart run-steps.json
  render flamechart --explain run-steps.json";

const INIT_HELP: &str = "\
For Nushell, save the module each time Nushell starts, so it always matches the
program, and load it from Nushell's autoload folder. Add this to config.nu
(open it with `config nu`), after anything that puts render on PATH, then
start a new Nushell:

  mkdir ($nu.default-config-dir | path join scripts render)
  render init nu | save -f ($nu.default-config-dir | path join scripts render mod.nu)
  mkdir ($nu.data-dir | path join vendor autoload)
  'use render *' | save -f ($nu.data-dir | path join vendor autoload render.nu)

Nushell loads the autoload folder after config.nu, so this works from the first
start. The scripts folder is where `use` looks by default, so your own modules
and scripts can `use render *` too, even when run with `nu script.nu`, which
doesn't autoload. Write `use render *`, not `use render`, so its commands keep
their names. A command or script that ends with a chart draws it, as at the
prompt; in a loop or a list, use `render show`. To test a command without
drawing, read its chart's summary field, or pass --explain to the render
command it calls.

Without the module, render in Nushell runs this program instead, and Nushell
pipes tables to it drawn as text, which it can't read.";

const NU_INIT: &str = include_str!("../render/mod.nu");

#[derive(Subcommand)]
enum Command {
    /// Draw lines over time, or over any sorted measure
    #[command(after_long_help = LINECHART_HELP)]
    Linechart {
        /// Column for the x axis
        #[arg(long)]
        x: Option<String>,
        /// Columns to plot, separated by commas
        #[arg(long, value_delimiter = ',')]
        y: Vec<String>,
        /// Columns that split the rows into one line per value, separated by commas
        #[arg(long, value_delimiter = ',')]
        by: Vec<String>,
        #[command(flatten)]
        common: Common,
    },
    /// Draw spans of time in lanes: intervals, or state changes that last until the next
    #[command(after_long_help = TIMELINE_HELP)]
    Timeline {
        /// Column for when each span starts
        #[arg(long)]
        start: Option<String>,
        /// Column for when each span ends
        #[arg(long, conflicts_with = "duration")]
        end: Option<String>,
        /// Column for how long each span lasts, instead of --end
        #[arg(long)]
        duration: Option<String>,
        /// Columns that split the spans into one lane per value, separated by commas
        #[arg(long, value_delimiter = ',')]
        by: Vec<String>,
        /// Column that colors the spans, such as a state or result
        #[arg(long)]
        color: Option<String>,
        #[command(flatten)]
        common: Common,
    },
    /// Draw nested spans of time, each on the row below its parent, such as a pipeline's steps
    #[command(after_long_help = FLAMECHART_HELP)]
    Flamechart {
        /// Column for when each span starts
        #[arg(long)]
        start: Option<String>,
        /// Column for when each span ends
        #[arg(long, conflicts_with = "duration")]
        end: Option<String>,
        /// Column for how long each span lasts, instead of --end
        #[arg(long)]
        duration: Option<String>,
        /// Column that names the spans
        #[arg(long)]
        name: Option<String>,
        /// Column that colors the spans [default: a state such as result, else the name]
        #[arg(long)]
        color: Option<String>,
        /// Column that identifies each span, for --parent
        #[arg(long, conflicts_with = "path")]
        id: Option<String>,
        /// Column with the id of each span's parent
        #[arg(long, conflicts_with = "path")]
        parent: Option<String>,
        /// Column with each span's path from the root: a list, or text split on / or ;
        #[arg(long)]
        path: Option<String>,
        #[command(flatten)]
        common: Common,
    },
    /// Draw a plan from `--plan` on stdin: inline, or as PNG or SVG bytes
    #[command(hide = true)]
    Draw {
        #[arg(long, default_value = "terminal")]
        to: DrawTo,
        #[arg(long)]
        theme: Option<Theme>,
        /// Width in CSS pixels, for png and svg
        #[arg(long)]
        width: Option<u32>,
        #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
        height: Option<u16>,
    },
    /// Print the module that adds the `render` commands to a shell
    #[command(after_long_help = INIT_HELP)]
    Init { shell: Shell },
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Shell {
    Nu,
}

#[derive(Args)]
struct Common {
    /// A CSV, JSON or JSON Lines file; without one, reads stdin
    file: Option<PathBuf>,
    /// Print the chosen columns as JSON instead of drawing
    #[arg(long, conflicts_with = "out")]
    explain: bool,
    /// Write a .png, a .svg, or a .md with a .png beside it, instead of drawing
    #[arg(long)]
    out: Option<PathBuf>,
    /// dark or light [default: the terminal's colors inline, light for --out]
    #[arg(long)]
    theme: Option<Theme>,
    /// Height in terminal rows; 16 pixels a row in an SVG, 32 in a PNG [default: what the chart needs, up to the terminal's height inline]
    #[arg(long, value_name = "ROWS", value_parser = clap::value_parser!(u16).range(1..))]
    height: Option<u16>,
    /// Keep text columns as text, instead of reading numbers and dates in them
    #[arg(long)]
    no_detect_types: bool,
    /// Also print info on stderr, such as the columns ignored; warnings are always printed
    #[arg(long)]
    verbose: bool,
    /// Print the summary, warnings, info and whole plan as JSON, for the Nushell module
    #[arg(long, hide = true, conflicts_with_all = ["explain", "out"])]
    plan: bool,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum DrawTo {
    Terminal,
    Png,
    Svg,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Linechart { x, y, by, common } => chart(Request::Linechart { x, y, by }, common),
        Command::Timeline {
            start,
            end,
            duration,
            by,
            color,
            common,
        } => chart(
            Request::Timeline {
                start,
                end,
                duration,
                by,
                color,
            },
            common,
        ),
        Command::Flamechart {
            start,
            end,
            duration,
            name,
            color,
            id,
            parent,
            path,
            common,
        } => chart(
            Request::Flamechart {
                start,
                end,
                duration,
                name,
                color,
                id,
                parent,
                path,
            },
            common,
        ),
        Command::Init { shell: Shell::Nu } => write_stdout(NU_INIT.as_bytes()),
        Command::Draw {
            to,
            theme,
            width,
            height,
        } => {
            let plan: Plan = serde_json::from_slice(&read_stdin()?)
                .map_err(|e| format!("render draw: not a plan: {e}"))?;
            let saved = Style {
                theme: theme.unwrap_or(Theme::Light),
                width: width.unwrap_or(800),
                height: fill(height).unwrap_or(Height::Auto),
            };
            match to {
                DrawTo::Terminal => show(&plan, theme, height),
                DrawTo::Png => write_stdout(&draw::png(&plan, &saved)),
                DrawTo::Svg => write_stdout(draw::svg(&plan, &saved).as_bytes()),
            }
        }
    }
}

fn chart(request: Request, common: Common) -> Result<(), String> {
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
    let options = Options {
        detect_types: !common.no_detect_types,
        zone: Zone::local(),
    };
    let plan = plan::plan(&table, &request, options).map_err(|e| e.to_string())?;
    if common.plan {
        // The plan is a string, so Nushell passes it to `render draw` as it is
        let made = serde_json::json!({
            "summary": plan.summary(),
            "warnings": plan.warnings(),
            "info": plan.info(),
            "plan": serde_json::to_string(&plan).expect("plans serialize"),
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
    for warning in plan.warnings() {
        eprintln!("render {}: warning: {warning}", plan.chart());
    }
    match &common.out {
        Some(out) => save(&plan, out, common.theme, common.height),
        None => show(&plan, common.theme, common.height),
    }
}

/// `--height` rows as a height to fill.
fn fill(rows: Option<u16>) -> Option<Height> {
    rows.map(|rows| Height::Fill(u32::from(rows) * terminal::PIXELS_PER_ROW))
}

fn show(plan: &Plan, theme: Option<Theme>, rows: Option<u16>) -> Result<(), String> {
    let env = terminal::Env::current();
    let didnt_draw = |why: terminal::Unsupported| {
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
    let png = draw::png(plan, &style);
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
    let what = format!("{}: {}", plan.chart(), plan.summary());
    match out.extension().and_then(|e| e.to_str()) {
        Some("png") => {
            write(out, &draw::png(plan, &style))?;
            println!("wrote {} ({what})", out.display());
        }
        Some("svg") => {
            write(out, draw::svg(plan, &style).as_bytes())?;
            println!("wrote {} ({what})", out.display());
        }
        Some("md") => {
            let png = out.with_extension("png");
            write(&png, &draw::png(plan, &style))?;
            let name = png.file_name().expect("has a file name").to_string_lossy();
            write(out, format!("![{what}]({name})\n").as_bytes())?;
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

fn read_stdin() -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("render: can't read stdin: {e}"))?;
    Ok(bytes)
}

fn write_stdout(bytes: &[u8]) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(bytes)
        .and_then(|()| stdout.flush())
        .map_err(|e| format!("render: {e}"))
}
