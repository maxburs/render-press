# RFC: Organizing the source by chart

**Status:** accepted, 2026-12-19. See [Outcome](#outcome).

`render`'s source is organized by stage: `input` reads a table, `plan` picks
the columns, `draw` makes the image, and `terminal` shows it, as the
[v0.1 RFC](../2026-12-13-first-release/README.md#3-modules) decided. Each
chart is spread across those stages and `main.rs`.

Accepting this RFC means:

1. Each chart has a folder under `src/charts/` with its flags and help, the
   planning only it does, and its drawing. The flame chart's planning, 1,411
   lines in one file today, is split into several.
2. Planning the charts share stays in `src/plan/` and drawing they share in
   `src/draw/`, so shared code is still sorted by stage. Code the charts copy
   today moves there.
3. Each chart implements one trait, and `src/charts/mod.rs` lists the charts:
   apart from the chart's own folder and its command in the Nushell module,
   that list is the only place a chart is added.
4. `main.rs` keeps the top-level help and the `draw` and `init` commands,
   and hands off to a new `run.rs`, which reads the table, plans the chart,
   and draws it or writes it out without naming any chart.
5. Type detection runs once, before any chart plans, and gives every chart
   the same typed, columnar table.
6. Code that isn't specific to render-press moves to `src/kit/`, which
   imports nothing else from this crate.
7. Behavior doesn't change: flags, help, plan JSON, warnings, errors and the
   Nushell module stay as they are.
8. It's done on one branch, as one pull request with six commits.

This replaces the module layout in section 3 of the v0.1 RFC. A panel of
Claude Opus 5.5, GPT 6.3 Astra and Gemini 4 Carbon reviewed a first sketch,
and GPT 6.3 Astra reviewed this draft against the code; the typed table,
the trait's shape, the commits and the bounds of `kit/` follow their
findings.

## Why

- **A chart is spread out.** The timeline's flags are written three times:
  in `Command::Timeline` in `main.rs`, in `plan::Request::Timeline`, and in
  `timeline::Flags`. Its help text is in `main.rs`, its planning in
  `plan/timeline.rs`, and its drawing in `draw/timeline.rs`, with matches
  over the charts in `plan/mod.rs` and `draw/mod.rs`. Adding a chart touches
  all of them.
- **The charts copy each other's planning.** Each runs type detection over
  every column, defines the same `ColumnUse` struct with its own roles, and
  has the same `ignored()` function. Their `explain()` and `warnings()` build
  the same shared parts, and their `choose()` functions look up flagged
  columns and report misspelled ones the same way.
- **Generic code is mixed in.** Showing images in the terminal and asking it
  for its colors, reading CSV and JSON, drawing on an SVG canvas with an
  embedded font, color contrast math and time zones know nothing about
  charts, but sit among the code that does.
- **`main.rs` does more than parse flags.** Its 480 lines also read input,
  write files and draw inline.
- **Room for later.** We may want to turn charts on and off, choose at build
  time which charts are built or which renderer draws them, and add
  experimental charts. None of that is planned yet, but the layout should
  leave room for it.

## Proposal

### Layout

```
src/
  main.rs            top-level help, the `draw` and `init` commands, and a
                     subcommand for each chart; hands off to run.rs
  run.rs             reads the table, plans, then prints the plan or explains
                     it, writes a file, or draws inline; runs `render draw`
  lib.rs             the library main.rs and the tests use: everything below
  input.rs           the Nushell module's typed JSON, and the hint for tables
                     drawn as text; reads the rest with kit::table
  charts/
    mod.rs           the Chart trait and the list of charts
    common.rs        the flags every chart shares: the file, --out, --theme,
                     --height, --explain, --verbose, --no-detect-types, and
                     the hidden --plan the Nushell module uses
    linechart/
      mod.rs         its flags, its help, and its Chart impl
      plan.rs        choosing x, y and by; lines, panels, gaps
      draw.rs
    timeline/
      mod.rs, plan.rs, draw.rs
    flamechart/
      mod.rs
      plan/          mod.rs (the plan and its main function), columns.rs,
                     nesting.rs, layout.rs, report.rs
      draw.rs
  plan/              planning the charts share
    mod.rs           Options, Error
    typed.rs         type detection, and the typed table (today's kinds.rs)
    names.rs         what column names say, for more than one chart
    times.rs         time axis labels and zone warnings
    units.rs         units for durations and file sizes
    spans.rs         what timelines and flame charts share
    columns.rs       finding flagged columns; "no column named" errors
    report.rs        how each column was used, ignored columns, and the
                     shared parts of explain and warnings
  draw/              drawing the charts share
    mod.rs           Style, Theme, Height
    bars.rs, axes.rs (today's scale.rs), theme.rs, warnings.rs
  kit/               not specific to render-press
    terminal/        kitty images, asking the terminal for its colors,
                     fitting the window
    table.rs         CSV, JSON arrays and JSON Lines, read into columns
    svg/             the plotters canvas, the embedded font, SVG to PNG
    color.rs         sRGB, WCAG contrast and OKLab (from theme.rs)
    zone.rs
```

`run.rs` belongs to the program, not the library, since it prints, reads
stdin and exits.

Each chart's own planning stays with it: the line chart's lines and panels,
the timeline's lanes and state changes, and the flame chart's nesting and
rows. The flame chart's planning is split into five files of about 200 to
500 lines. Its name rules (`is_name`, `is_category`, `is_parent`,
`is_parent_of` and `is_path`) move into its folder.

### The trait

Each chart's flags implement it:

```rust
pub(crate) trait Chart: clap::Args + Default {
    /// What it draws from: no pixels or colors, and it round-trips through JSON.
    type Plan: Serialize + DeserializeOwned + Report;

    fn plan(&self, table: TypedTable) -> Result<Self::Plan, Error>;
    /// The chart as SVG.
    fn draw(plan: &Self::Plan, warnings: &[String], style: &Style) -> String;
}

/// What a plan says about itself, as today.
pub(crate) trait Report {
    fn summary(&self) -> String;
    fn warnings(&self) -> Vec<String>;
    fn info(&self) -> Vec<String>;
    fn explain(&self) -> serde_json::Value;
}
```

`plan` takes the typed table by value. Once a timeline or flame chart picks
its start and end columns, if only one of them has offsets it rewrites the
other's times as local times, and nothing needs the table afterwards.

### The list of charts

`charts/mod.rs` names each chart once, in a `macro_rules!` list:

```rust
charts! {
    "linechart" => Linechart(linechart::Flags, linechart::LinePlan),
    "timeline" => Timeline(timeline::Flags, timeline::TimelinePlan),
    "flamechart" => Flamechart(flamechart::Flags, flamechart::FlamePlan),
}
```

It names each chart's plan type next to its flags, rather than through the
trait, because the trait is private to the crate while the enums below are
public, for `main.rs` and the tests. From that list the macro makes:

- `Request`, an enum of each chart's flags, and `charts::plan(table,
  &request, options)`, which the tests call, as they call `plan::plan`
  today. It checks for an empty table, runs type detection, and calls the
  chart. Tests can still build flags clap would reject, to check the
  planner's own errors.
- `Command`, the subcommands, each chart's flags followed by the shared ones.
  `main.rs` flattens it into its own command enum with
  `#[command(flatten)] Chart(Box<charts::Command>)`; boxed, because clippy
  warns about one variant much larger than the others. `run.rs` splits it
  into a `Request` and the shared flags.
- `Plan`, tagged `"chart"` with the same literal names, so plan JSON doesn't
  change, with `summary`, `warnings`, `info` and `explain`, and `svg` and
  `png`, which call each chart's `draw`. `charts/` sits above both stages,
  so this doesn't break the rule that planning never uses drawing.

The names are literals because serde's `rename` won't take a constant. A
test checks that each chart's subcommand and JSON tag match.

`run.rs` works with `Request`, `Plan` and the shared flags, and never names a
chart; `render draw` reads a `Plan` and calls `svg` or `png`. The Nushell
module still has a command for each chart.

### The typed table

Type detection becomes a step of its own. It takes the table `input.rs`
read, and gives a table whose columns are today's detected columns plus
their cells:

```rust
pub(crate) struct TypedTable {
    pub(crate) rows: usize,
    /// The zone to show times in, and to read times without an offset in.
    pub(crate) zone: Zone,
    /// What reading the input left out.
    pub(crate) warnings: Vec<String>,
    pub(crate) columns: Vec<TypedColumn>,
}

pub(crate) struct TypedColumn {
    // today's Typed: name, kind, converted, naive, integers, values,
    // distinct, present, caveats
    /// The cells as read, for labels, ids and lists.
    pub(crate) cells: Vec<Value>,
}
```

It keeps the cells because charts label rows from the cells of any column,
not only text: a flame chart's ids, where `001` and `1` differ, a timeline's
lanes and colors, a line chart's series, and lists of path names. Detection
takes the read table by value, so the cells are moved, not copied. Today
each chart runs detection itself, then reads values from the detected
columns and labels from the read table.

With `--no-detect-types`, detection still runs but reads no numbers or
dates out of text, as today, so text columns stay text. Types the Nushell
module declares, such as durations, are used either way.

The table stays our own, columnar as it is today, and keeps the name
"table". (The [Outcome](#outcome) changes the name.) Arrow's `arrow-array` requires chrono, which the
[time zones RFC](../2026-12-18-local-time-zones/README.md) moved off, and
its type inference wouldn't replace ours: it doesn't know Home Assistant's
`unavailable` among numbers, durations named like `took_ms`, times without
an offset, or Nushell's declared types. Polars is far larger, and its
strength is operations like grouping and joins, which `render` doesn't
need. Either could be reconsidered for reading Parquet or for tables of
millions of rows.

### Shared planning

The shared code in `plan/` is what more than one chart does the same way:
type detection, flag lookup and its errors, how each column was used, the
list of ignored columns, and the warnings every chart gives, about input,
time zones and columns kept as text.

Where charts differ on purpose, they keep their own code. A line chart warns
about every column of numbers kept as text, while timelines and flame charts
warn only about the columns they might have used. Each chart still puts its
warnings together itself, so their order doesn't change. `ColumnUse`
becomes generic over each chart's own `Role` enum, so
`"use": "x"` and `"use": {"ignored": "…"}` serialize as today.

### `kit/`

`kit/` holds code that could be its own crate. Two parts of what's there
today are specific to render-press, so they stay outside it:

- **Input:** the Nushell module's typed JSON, marked `"render-press":
  "table"`, and the hint to load the module when the input is a table drawn
  as text, go in `input.rs`. `kit/table.rs` reads CSV, JSON arrays and JSON
  Lines, and keeps a type the source declared, if any.
- **Terminal:** `RENDER_NO_QUERIES` is read in `run.rs`, which then doesn't
  ask the terminal for its colors. `kit/terminal/` keeps the other reasons
  not to ask, such as Linux without a way to put keys back.

The embedded font is registered with plotters by `kit/svg`, where the canvas
is made, so any code that draws gets it. The time zone tests parse their
times with jiff rather than with type detection.

### Rules

- **Planning never uses drawing:** nothing in `plan/` or a chart's planning
  imports `draw/`, `kit/svg` or `kit/terminal`, so plans hold no pixels or
  colors.
- **`kit/` imports nothing else from this crate:** `tools/check.nu` fails if
  a file in `kit/` uses anything in the crate outside `kit/`.
- **Nothing visible changes:** help, plan JSON, warnings and errors are
  snapshotted before the move, and the snapshots don't change.

### Delivery

One branch and pull request, in six commits, each passing `tools/check.nu`:

1. **Snapshots of what mustn't change:** `render --help` and each
   subcommand's `--help`, every fixture's whole plan JSON, and the whole
   error and warning output the command-line tests check. Today's snapshots
   cover the summary and explain output, not the plan, and some
   command-line tests check only the start or a phrase of a message.
2. **The move:** `git mv` of whole files into the new folders, changing only
   paths, imports and visibility, so Git shows renames and history follows
   the files. About 90 items shared between files go from `pub(super)` to
   `pub(crate)`.
3. **The bounds of `kit/`:** the Nushell module's typed JSON split out into
   `input.rs`, `RENDER_NO_QUERIES` read in the program, the color math split
   out of `theme.rs`, the font registered by `kit/svg`, the time zone tests
   parsing with jiff, and the rule in `tools/check.nu`.
4. **The typed table and shared planning.**
5. **The trait and the list:** the `Chart` trait, the `charts!` list, the
   shared flags in the library, and `run.rs`.
6. **The flame chart's split,** and its name rules moved into its folder.

The tests change how they build a request and call the library, not what
they check. A GPT model reviews each commit's changes before they're
committed, as [AGENTS.md](../../../AGENTS.md) asks. The same pull request
updates the overview in `lib.rs`, the `src/` row in AGENTS.md's table, and
adds a note to section 3 of the v0.1 RFC pointing here.

## Room for later

None of this is built now:

- **Turning charts on and off at build time:** a cargo feature on a line of
  the list, as `#[cfg(feature = "flamechart")]`. The Nushell module's
  command for that chart would then get an error from `render`.
- **At run time:** a filter on the list before clap parses the flags, which
  `render draw` and the Nushell module also need to respect.
- **Another renderer:** plans hold no plotters types, so a chart could have
  a second drawing module, such as `draw_typst.rs`, chosen by a feature or a
  flag. Today `draw` returns SVG; a renderer that makes PNG directly would
  change that, in each chart's `draw` and in the list.
- **Experimental charts:** a new folder and a hidden line in the list.
- **Bare `render`,** which picks the chart: each chart's flags have a
  default, so it could plan the table with each.

## Alternatives

- **Keep the stage folders,** and only move the generic code to `kit/`. A
  smaller move, but a chart stays spread across `main.rs`, `plan/` and
  `draw/`, and its flags are still written up to three times.
- **Make `kit/` separate crates** in a Cargo workspace. The compiler would
  enforce the boundary, but publishing `render` to crates.io would mean
  publishing each crate. Folders can become crates later.
- **Charts as trait objects,** with subcommands built at run time. More open,
  but plans would need type erasure to round-trip through JSON, and clap's
  builder API instead of its derive. With three charts known at build time,
  enums are simpler.
- **Write the enums by hand** instead of with a macro. Easier to read, but
  each chart appears in about ten places in `charts/mod.rs`.

## Costs

- A diff over nearly all of the 8,900 lines in `src/`, though the second
  commit is renames.
- The `charts!` macro is harder to read than plain enums, and its compiler
  errors are worse.
- The library depends on clap, for each chart's flags and the shared ones.
- About 90 items become visible to the whole crate rather than one module.
- Research folders and saved notes cite today's paths. Research is a record,
  so it stays as it is.

## Outcome

Accepted on 2026-12-19, as proposed. The `charts!` macro is on trial, since
it may be hard to read without knowing Rust macros well. Once it's built, it
gets a walkthrough, and it's changed, or replaced by hand-written enums, if it isn't
worth what it costs to read.

### What was built differently

- **Each chart's `Role` implements a trait.** `ColumnUse` is generic over
  a `report::Role` trait. Each role says whether its column was ignored, and
  why, and whether it's a time, which the shared warnings need.
- **Each chart passes its own rule for columns kept as text.**
  `report::column_warnings` takes that rule as a function: a line chart
  warns about every such column, while timelines and flame charts warn only
  about those they might have used.
- **The macro makes less than proposed.** It makes `Request`, `Command`,
  `Plan` and `charts::plan`, but of `Plan`'s methods only `chart` and `svg`.
  To keep the macro short, `summary`, `warnings`, `info` and `explain` are
  written out by hand, through a method that gives the plan as a
  `&dyn Report`, and so is `png`, which calls `svg`. `Command::split` gives
  `run.rs` the `Request` and the shared flags.
- **The shared flags have no doc comment,** since clap would show it as
  each chart's description, in place of the chart's own.
- **The flame chart's name rules** went into
  `charts/flamechart/plan/columns.rs`, the one file that uses them, with
  their test.

### Changed later

- **The types `Table` and `TypedTable` are to be called `DataFrame` and
  `TypedDataFrame`,** decided on 2026-12-27. `render` may get a `table` chart
  one day, as Kusto has, and "table" in the code would then mean two things.
  "Dataframe" also suggests that it's stored by column. Help, errors and docs
  still say "table": see the [glossary](../../glossary.md).
