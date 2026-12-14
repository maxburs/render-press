use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use render_press::draw::{self, Style, Theme};
use render_press::plan::{self, Options, Plan, Request};
use render_press::{input, terminal};

/// Draw a chart of a table inline in the terminal, picking the columns by itself
#[derive(Parser)]
#[command(name = "render", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Draw lines over time, or over any sorted measure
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
    },
    /// Print the module that adds `render` commands to a shell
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
    /// dark or light [default: dark inline, light for --out]
    #[arg(long)]
    theme: Option<Theme>,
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
        Command::Init { shell: Shell::Nu } => {
            write_stdout(include_str!("../render/mod.nu").as_bytes())
        }
        Command::Draw { to, theme, width } => {
            let plan: Plan = serde_json::from_slice(&read_stdin()?)
                .map_err(|e| format!("render draw: not a plan: {e}"))?;
            let saved = Style {
                theme: theme.unwrap_or(Theme::Light),
                width: width.unwrap_or(800),
                max_height: None,
            };
            match to {
                DrawTo::Terminal => show(&plan, theme),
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
        Some(out) => save(&plan, out, common.theme),
        None => show(&plan, common.theme),
    }
}

fn show(plan: &Plan, theme: Option<Theme>) -> Result<(), String> {
    let fit = terminal::fit(&terminal::Env::current()).map_err(|why| {
        format!(
            "render: didn't draw a {} ({}): {why}. Use --out chart.png or --out chart.md to write a file, or --explain.",
            plan.chart(),
            plan.summary()
        )
    })?;
    let style = Style {
        theme: theme.unwrap_or(Theme::Dark),
        width: fit.width,
        max_height: fit.max_height,
    };
    let png = draw::png(plan, &style);
    terminal::show(&png, &fit, &mut io::stdout().lock()).map_err(|e| format!("render: {e}"))
}

fn save(plan: &Plan, out: &Path, theme: Option<Theme>) -> Result<(), String> {
    let style = Style {
        theme: theme.unwrap_or(Theme::Light),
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
