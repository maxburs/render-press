mod run;

use std::process::ExitCode;

use clap::{Parser, Subcommand};
use render_press::charts;
use render_press::draw::Theme;
use run::DrawTo;

/// Draw a chart of a table inline in the terminal, picking the columns by itself
#[derive(Parser)]
#[command(name = "render", version, after_long_help = RENDER_HELP)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

const RENDER_HELP: &str = "\
render reads a table: CSV with a header row, a JSON array of records, or JSON
Lines, from a file or stdin. It picks the columns itself, so shape the table
first, by selecting, renaming or filtering columns, and use flags only when it
picks wrong. `render <COMMAND> --help` says how each chart picks.

Empty cells, and words for a missing value, such as unavailable or N/A, are
gaps. A text column is read as numbers, percents, durations, file sizes,
bools or ISO 8601 dates when more than half of its non-gap values fit.
Durations include 1.5s, 1h 2m, PT5M and 00:01:30; sizes include 12 MB and
128Mi. Percents such as 45% use their own axis; set its range with --y-max
100%. Cells take comma groups of three, as in 1,234 or 1,234 MB; ranges do
not. Where a reading is ambiguous, such as 5m (minutes or meters) or 12K
(sizes or counts), render warns and suggests a --type. A month alone, such
as 2026-01, stays text. If
any value doesn't fit, such as error among numbers, render doesn't pick the
column, and warns if it would have. Using the column for numbers or times, as
in --y load, is then an error. Both messages give the first value that doesn't
fit, and the --type that draws the others.

Numbers in a column whose name ends in a unit, such as took_ms, size_mb or
Duration (s), are durations or file sizes. A rate, such as read_mb_s, stays a
number. In a column named like ts_ms, created_at_ms or start_ms, numbers are
Unix times, counted from 1970, if most are large enough for dates after 2001,
and durations if not. In one named like start_unix, they're always Unix times.
--no-detect-types ignores units in names, and keeps text as text.

10:30 or 10:30:00 in a column named like a time, such as time, start_time,
start or end, is a time of day, and the axis shows no date. In other columns,
such as at, give --type at=datetime. For durations, such as race times, give
--type time=duration. If times pass midnight or cover several days, add dates.
In a timeline or flame chart, if the table's first start has seconds and is
under 01:00:00, such as 00:01:30, starts and ends are durations from the start
of a recording, and render warns.

If render reads a column wrongly, or as text, say what it holds with --type, as
in --type took=ms,day=datetime. The types are:

  number              45%, 21.5 °C or 12k. A k, M, G, B or T right after a
                      number multiplies it, so 512B is 512 billion; other text
                      after the numbers, such as %, is dropped if most have it
  percent             percents such as 45%, or bare numbers in percent
  duration            durations, such as 1m30s, 5m or PT5M
  filesize            file sizes, such as 4 MB, 10MiB or 12K; bare numbers are bytes
  ms, min, MB, ...    the same, with bare numbers in this unit: ns, us, ms, s,
                      min, h, day or wk; or B, kB, MB, KiB, MiB and so on
  datetime            ISO 8601, or a time of day such as 10:30
  unix, unix-ms,      time since 1970, in seconds, milliseconds, microseconds
  unix-us, unix-ns    or nanoseconds
  bool                true or false, yes or no, on or off, or 1 or 0
  string              text as written, such as a numeric code that names a line

A value that doesn't fit leaves a gap, except in an x, a start, an end or a
length, where its row is left out. A warning says where the first one is. If no
value in the column fits, that's an error. In a start or an end, values that
stand for a missing date, such as 0001-01-01 or infinity, count as empty.

Times with a date and an offset, such as Z or -07:00, are drawn in the local
time zone: the one TZ names, else the system's. The axis shows the zone, such
as PDT/PST; set TZ=UTC for UTC. Times without an offset are drawn as written,
unless a column or span mixes them with times that have one: then they're read
as local time. Times with no date, such as 10:30Z, are always drawn as written.

It draws inline in iTerm2, kitty and VS Code's terminal, as wide as the
terminal and no taller than it. It asks the terminal for its colors and
whether it shows images, and draws in dark colors if it gets no colors;
--theme dark or light draws in fixed colors instead, and RENDER_NO_QUERIES=1
stops it asking. --height sets its height in terminal rows, though timelines
and flame charts stop short once their bars are as thick as they get.
Elsewhere, or when stdout isn't a terminal, as in a script or a coding agent,
it says why on stderr and exits with 1: use --out to write a file, --explain
to check its choices, or both. It does the same when the terminal answers
without saying it shows images, as VS Code's does until
terminal.integrated.enableImages is on. It warns on stderr and under the
chart when it leaves data out, such as CSV fields past the header, or when
the data could mislead, such as times with no offset read as local time, or a
name such as temp_min, whose min may not be minutes.

--explain prints JSON instead of drawing: the columns it picked and why, what
the chart shows and leaves out, and its warnings, which then aren't on stderr
too. With --out, it also writes the file. If it can't make the chart or write
the file, the error is in the JSON and on stderr, and it exits with 1. Errors in
the command itself, such as an unknown flag, are only on stderr.

Examples:
  render linechart daily-users.csv
  render linechart --type started=unix,took=ms builds.csv
  render timeline --out runs.png < ci-runs.json
  render flamechart --explain --out steps.png run-steps.json";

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

`polars into-df` turns durations into nanoseconds and file sizes into bytes, as
plain integers, so render can't tell what they are, and would read those in a
column named took_ms as milliseconds. Give their types, as in
--type [took=ns size=B], or cast durations back first, as in
`polars cast duration<ns> took`.

Without the module, render in Nushell runs this program instead, and Nushell
pipes tables to it drawn as text, which it can't read.";

const NU_INIT: &str = include_str!("../render/mod.nu");

#[derive(Subcommand)]
enum Command {
    #[command(flatten)]
    Chart(Box<charts::Command>),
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

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Chart(command) => run::chart(*command),
        Command::Draw {
            to,
            theme,
            width,
            height,
        } => run::draw(to, theme, width, height),
        Command::Init { shell: Shell::Nu } => run::write_stdout(NU_INIT.as_bytes()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
