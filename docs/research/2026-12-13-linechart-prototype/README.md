# Research: a `render linechart` prototype

Findings from a one-day prototype of `render linechart` as a Nushell module,
with `nu-render` for bash, built from the
[RFC's recommendation](../../rfc/2026-12-13-render-architecture/README.md#recommendation)
and [heuristics](../../rfc/2026-12-13-render-architecture/README.md#proposed-heuristics).
The questions are in [the brief](./prompt.md); the code is in
[spikes/](./spikes/).

Tested on macOS 27.2.1 (arm64) with Nushell 0.117.0, vl-convert 1.9.0
(Vega-Lite 5.21), iTerm2 3.7.10, and [term-harness](../../../tools/README.md)
(the xterm.js build VS Code 1.150 ships), all from the Nix dev shell.

## Summary

- **Column choice:** with no options it chose the columns the fixture READMEs
  ask for in 5 of 7 cases. It plotted `release`, an integer code, as a measure
  in daily-users.csv (`--y [active_users]` fixes it), and raw CI runs want a
  timeline. Even with the right columns, Home Assistant's %, °F and W sensors
  share one axis, which no single option fixes.
- **Chart values work, once the hook stops collecting streams.** `let`,
  `$chart`, `save chart.png`, scripts, `nu -c`, `use render *` twice and a
  user's closure hook all behave. The first hook collected every stream before
  showing it; Nushell's `peek` command fixed that. Loops need `render show`.
  **Recommendation: chart values**, with the `peek`-based hook.
- **Agents:** captured output had no escape bytes in any run, errors list the
  columns and their types, and `--help` plus the "didn't draw" message are
  enough to get from CSV to a PNG and linked Markdown.
- **Rendering** is right in iTerm2 and VS Code's engine: transparent dark
  charts blend with both. Problems: height ignores the terminal (two panels
  take 38 rows), nothing at all appears in VS Code with images off (its
  default), and lone points between gaps vanish.
- **Speed:** about 0.5 s from Enter to picture for typical fixtures, nearly
  all of it vl-convert. 100k rows took 3.7 s at the prompt with `--by`, and
  6 s from bash with no options: vl-convert 1.8 s, the rest Nushell.
- **Size:** 368 lines for the module and 47 for `nu-render`, at the 400-line
  stop. The plan seam was worth it, but the plan has to carry the normalized
  rows, not just column roles.

## Running the spike

In the dev shell (`nix develop -c nu`), from the repo root:

> **Note (2026-12-19):** the dev shell no longer has vl-convert. Put
> [vl-convert 1.9.0](https://github.com/vega/vl-convert/releases/tag/v1.9.0)
> on `PATH` first.

```nu
use docs/research/2026-12-13-linechart-prototype/spikes/render *
open tests/fixtures/synthetic/daily-users.csv | render linechart
open tests/fixtures/synthetic/daily-users.csv | render linechart --explain
open tests/fixtures/synthetic/daily-users.csv | render linechart --y [active_users] --out users.md
let chart = open tests/fixtures/synthetic/daily-users-wide.json | render linechart
$chart | save users.png
```

From bash, in the dev shell, also from the repo root:

```sh
spikes=docs/research/2026-12-13-linechart-prototype/spikes
$spikes/nu-render linechart --out users.png < tests/fixtures/synthetic/daily-users.csv
nu $spikes/bench.nu tests/fixtures/seattle/fremont-bridge.csv   # time each step
# Type commands into an interactive nu, then screenshot it as VS Code would
nu $spikes/repl.nu session.txt "use $spikes/render *" 'open tests/fixtures/synthetic/daily-users.csv | render linechart'
node tools/term-harness/src/capture.ts --rows 50 shot.png session.txt
```

It draws inline only when stdin and stdout are terminals and `TERM_PROGRAM` is
`iTerm.app` or `vscode` (or `TERM` is `xterm-kitty`); it never queries the
terminal. `$env.NU_RENDER_MODE = "draw"` switches to drawing at once and
returning nothing, for comparison.

## Column choice on real data

What `render linechart` picks with no options, against what each fixture's
README says a person would want:

| Input | Picks | Wanted | Verdict | Fix |
|---|---|---|---|---|
| daily-users.csv | x=`date`; y=`release` and `active_users`, in two panels; by=`platform` | y=`active_users` only | Wrong: `release`, an integer code, counts as a measure | `--y [active_users]` |
| daily-users-wide.json | x=`date`; y=`web`, `mobile`, `desktop`, `tablet` on one axis | One line each | Right, narrowly: the largest maximum is 9.1× the smallest, under the 10× limit for sharing an axis | |
| ci-runs.json, daily success rate per pipeline | x=`day`; y=`success_rate`; by=`pipeline` | One line per pipeline | Right; 15 missing pipeline-days break the lines | |
| ci-runs.json, daily success rate and median duration | The same, with `median_s` in a second panel | One line per pipeline | Right: 0–100 and 200–3,200 get separate panels | |
| ci-runs.json, raw runs | x=`started_at`; y=`duration_s`; by=`pipeline · branch · result · trigger`, 10 of 33 lines, as steps | A timeline | Not a line chart; the 10-line limit worked and said what it left out | `--by pipeline` |
| fremont-bridge.csv | x=`date`; y=all three counts on one axis | One line per count | Right; the empty counts at spring forward become gaps | |
| history.json, numeric sensors | x=`last_changed` (UTC); y=`state`; by=`entity_id`, as steps | One line per sensor | Right columns, but %, °F and W share an axis, and `power_1` draws nothing | None; filter by `unit_of_measurement` |

The aggregated CI tables and the sensors came from these pipelines; the
module only sees their output:

```nu
open tests/fixtures/synthetic/ci-runs.json
| where result != null
| insert day {|r| $r.started_at | into datetime | format date '%Y-%m-%d' }
| group-by day pipeline --to-table
| each {|g| {day: $g.day, pipeline: $g.pipeline,
    success_rate: (($g.items | where result == succeeded | length) / ($g.items | length) * 100),
    median_s: ($g.items.duration_s | math median)} }

open tests/fixtures/home-assistant/history.json | flatten | flatten | where entity_id starts-with 'sensor.'
```

![Home Assistant sensors: four sensors with different units share one axis](./ha-sensors.png)

![Daily CI success rate and median duration per pipeline, in two panels, with gaps on missing days](./ci-daily.png)

What worked:

- **The RFC's rules got x right every time**: the first datetime, preferring
  names like `date` and `*_at`, with ISO strings counted as datetimes. IDs
  (`run_id`) were never plotted, and a second datetime (`finished_at`,
  `last_updated`) was left out.
- **Three rules the RFC doesn't have were needed**:
  - **Strings of numbers are numbers,** with `""`, `unavailable` and
    `unknown` as gaps. Home Assistant's `state` is a string, CSV's empty cells
    are empty strings, and the Seattle portal's JSON quotes every number.
  - **A string column with one value isn't a series** (`state_class`).
  - **A string column that doesn't split the lines further is left out.**
    Home Assistant's `friendly_name`, `device_class` and `unit_of_measurement`
    each follow from `entity_id`. Combining every repeating string, as the RFC
    says, would label lines
    `sensor.humidity_1 · measurement · % · humidity · Humidity 1`.
- **Gaps:** filling missing steps on an evenly spaced x broke the lines where
  the fixtures say they should (11 October, and 3 November for tablet).

What didn't:

- **Codes look like measures.** Nothing in the RFC's rules separates
  `release` from `active_users`. One signal is that `release` is constant for
  days at a time within each platform; it's untested.
- **Units belong in panels.** A unit column such as `unit_of_measurement`
  should split panels, not lines; the axis-sharing rule only compares columns,
  not values within one.
- **Uneven spacing isn't enough reason for steps.** Sensors that report on
  change want steps, but CI run durations are events and read better as lines
  or points.
- **A lone point between gaps isn't drawn,** because a line needs two points.
  This hides `power_1` (reported for under a second at a time) and fragments
  sparse pipelines; such points need a point mark.
- **The 10× axis-sharing limit is fragile:** daily-users-wide shares an axis
  at 9.1×, and would split into panels with slightly different data.

## Chart values or return nothing

Both models were built: chart values, drawn by a display hook that
`use render *` installs, and drawing at once with nothing returned
(`$env.NU_RENDER_MODE = "draw"`). The prompt cases were typed into an
interactive `nu` in a pseudo-terminal ([repl.nu](./spikes/repl.nu)) and
screenshotted with term-harness; the captured, streaming and string-hook cases
ran under `nu -c`.

| Case | Chart values | Draw and return nothing |
|---|---|---|
| `open x.csv \| render linechart` at the prompt | Draws | Draws |
| `let c = open x.csv \| render linechart` | Draws nothing; `$c` is the chart | Draws now; `$c` is nothing |
| `$c` | Draws | Nothing |
| `$c \| save c.png` | Writes the PNG, light theme | Not possible; use `--out` |
| `for f in $files { open $f \| render linechart }` | Draws nothing (`for` discards values) | Draws each |
| `$files \| each { open $in \| render linechart }` | A table of chart records; add `\| each { render show } \| ignore` | Draws each, then prints "empty list" |
| A script, at the top level or from `def main` | The hook runs on its output: draws in a terminal, prints the one-line message when captured | Draws |
| `nu -c`, captured | One-line message on stderr | One-line message on stderr |
| `use render *` twice | One hook, not two | Not applicable |
| An existing closure hook | Still runs for everything that isn't a chart, streams included | Untouched |
| An existing string hook | Replaced by the default; a string can't be run from a closure | Untouched |
| A streaming command such as `1..4 \| each {\|i\| sleep 700ms; $i }` | Streams (first rows at 1.44 s, as without the module) | Untouched |
| `use render` without `*` | Commands become `render render linechart` and `render to png`, so `save` can't find `to png` | Commands become `render render linechart` |

What broke on the way, and how it was fixed:

- **The first hook held back every stream.** Checking the type of `$in`
  collects it, so streamed output appeared only when the stream ended (2.86 s
  instead of 1.44 s in the case above), and an endless stream would never
  appear. Marking charts with pipeline metadata
  (`metadata set --content-type`) kept streams streaming but lost the mark on
  `let`, so `$chart` showed a table. Nushell's `peek` (in 0.117) solves both: it
  reports whether the input is a stream and its type without consuming it, so
  the hook collects only record values, which costs nothing.
- **`save x.png` sends every binary value through `to png`,** not just charts,
  once the module defines it. `--out` broke on the PNG bytes it was saving, and
  `$bytes | save copy.png` would too. Byte streams (`open --raw`, `http get`)
  are written directly. `to png` now passes binary through.
- **A string hook can't be chained.** Nushell has no way to run a string as
  code, so a user's non-default string hook is lost; only closures chain.
- **A list of charts isn't drawn.** The hook sees a list, not a chart; drawing
  each needs `render show`.

**Recommendation: chart values,** with the `peek`-based hook. They give the
vision's `let`, `$chart` and `save chart.png`; the hook also covers scripts
and `nu -c`; and with `peek` they cost other output nothing. Drawing and
returning nothing is simpler and handles loops, but `let` draws immediately
and saving needs `--out`. The costs to document: `use render *` is required,
`render show` is needed in loops, and a string `display_output` hook should
become a closure.

## Agent path

`nu-render` was run from bash with stdout and stderr captured to files, as an
agent would:

| Command | Output | Exit |
|---|---|---|
| `nu-render linechart < daily-users.csv` | stderr: `render: didn't draw a linechart (x=date, y=release,active_users, by=platform, 355 rows): output isn't a terminal. Use --out chart.png or --out chart.md to write a file, or --explain.` | 1 |
| `nu-render linechart --out users.png < daily-users.csv` | `wrote users.png (linechart: x=date, y=release,active_users, by=platform, 355 rows)` | 0 |
| `nu-render linechart --y active_users --out report/users.md < daily-users.csv` | `wrote report/users.md and report/users.png (…)`; the Markdown links `users.png` | 0 |
| `nu-render linechart --x datee < …` | `nu-render: no column named 'datee'; columns: date (datetime), platform (string), release (number), active_users (number)` | 1 |
| `nu-render linechart --y platform < …` | `nu-render: --y platform is string, not a number; columns: …` | 1 |
| `nu-render linechart --xx date < …` | Nushell's parser error: ``The `nu-render linechart` command doesn't have flag `xx`. … Use `--help` to see available flags`` | 1 |
| `nu-render linechart --out users.svg < …` | `nu-render: --out must end in .png or .md, not 'svg'` | 1 |
| `nu-render linechart --explain < …` | The chosen columns as JSON | 0 |
| `nu-render linechart` with no input | `nu-render: no data on stdin: pipe CSV or JSON in, for example: …` | 1 |

- **No escape sequences:** stdout and stderr of every run above, of
  `nu-render --help`, and of `nu -c '… | render linechart'` contained no ESC
  bytes (counted with `tr -cd '\033' | wc -c`). Nushell left colors out of
  tables and error reports by itself when the output was captured.
- **No terminal queries:** nothing is written to the terminal unless stdin and
  stdout both are one, and kitty images are sent with `q=2`, which suppresses
  replies. `term size` asks the kernel, not the terminal.
- **`--help` and the errors are enough.** The bare command says to use `--out`;
  `nu-render linechart --help` lists the flags with three examples; wrong
  columns list the real ones with their types.

Gaps:

- **A plausible but wrong chart passes silently.** Without options it plotted
  `release`; the summary line says `y=release,active_users`, but an agent has
  to read it, or look at the PNG, to notice.
- **`--y` differs between bash and Nushell.** A script's `main` can't take a
  list flag from bash (`--y '[a b]'` is a parse error), so `nu-render` takes
  `--y a,b` while the module takes `--y [a b]`.
- **Some errors don't say what to do.** Home Assistant's history is a list of
  lists, and the error dumps its type (`expected a table or a list of numbers,
  got list<table<entity_id: string, …>>`) without suggesting `flatten`. If
  vl-convert isn't on the PATH, Nushell's external-command error points into
  the module's source.
- **`--explain` under `nu -c` is hard to read:** its lists show as
  `[list 2 items]`. Plain strings (`y: release, active_users`) would read
  better.

## Rendering

![iTerm2 3.7.10 showing a chart inline below the command, with a transparent background](./iterm-inline.png)

![VS Code's terminal engine showing the two-panel daily-users chart, which is taller than a 30-row terminal](./vscode-daily-users.png)

What's right:

- **iTerm2** draws the chart crisply at 100 columns, with labels about the size
  of terminal text. The dark theme's transparent background blends with the
  terminal's own.
- **VS Code's engine** draws it too, slightly soft, as the
  [earlier research](../2026-12-13-charts-in-nushell/README.md) found.

What's wrong:

- **Nothing appears in VS Code with images off,** its default: just a blank
  line, with no hint about `terminal.integrated.enableImages`. Telling these
  apart needs the terminal probe the RFC describes.
- **Height ignores the terminal.** The two-panel chart is about 38 rows tall,
  more than a 30-row terminal. Width is set from the terminal at drawing time,
  so narrowing the window afterwards clips the image (iTerm2).
- **Time axis:** Vega-Lite's default labels mixed `Fri 02`, `Oct 18` and
  `November` on one axis; a single format chosen from the time span fixed it.
  Times with an offset are shown in UTC, marked "(UTC)", and times without one
  as written. Nushell's own datetimes, which are local, are shown in UTC too,
  which may surprise.
- **Legend:** combined series names are cut off with "…", and a series with no
  drawable segment (`power_1`) still gets an entry.
- **Panels** leave a gap between each panel's title and its plot.
- **Theme:** there's no way to tell a light terminal without probing, and the
  dark theme's light grey text would be unreadable on one.
- **PNG size:** 0.3–1 MB at 2x, sent as 0.4–1.4 MB of escape codes per chart.

## Speed

Time per step, from [spikes/bench.nu](./spikes/bench.nu) (Nushell's profiler
for the steps inside `render linechart`, which adds some overhead), in
milliseconds:

| Step | daily-users.csv (355 rows) | fremont-bridge.csv (1,464 rows) | 100k CI runs, `--by pipeline` | 100k CI runs, no options |
|---|---:|---:|---:|---:|
| Open and parse the file | 0 | 1 | 300 | 304 |
| Classify columns | 2 | 30 | 534 | 540 |
| Pick roles | 1 | 0 | 1 | 935 |
| Build the chart: normalize, series, gaps, spec | 5 | 21 | 763 | 2,324 |
| `to json` | 1 | 2 | 96 | 94 |
| vl-convert | 472 | 582 | 1,827 | 1,814 |
| Base64 and kitty chunks | 2 | 9 | 6 | 12 |
| **From Enter to picture, at the prompt** | **486** | | **3,740** | |
| **`nu-render --out`, from bash** | **480** | **660** | | **6,070** |

- **For typical tables, vl-convert is the cost:** 0.47–0.58 s per chart,
  close to the RFC's 0.4 s estimate. Rendering at 2x adds about 0.08 s and
  makes the PNG 2.5 times larger; an SVG alone takes 0.47 s, so most of the
  time is starting the JavaScript engine and laying out the chart, not
  drawing pixels.
- **At 100k rows, Nushell costs as much as vl-convert.** The slow parts are
  closures that run once per row (building series labels from four columns,
  checking for whole numbers before choosing the 10 lines to keep, converting
  times to integers for the gap check) and repeated `select | uniq` passes
  when choosing series columns. Checking strings with `where $it =~ $pattern`
  took 1.6 s per 100k-value column; running `str replace -r` over the whole
  list instead cut classifying from 3.6 s to 0.5 s.
- **Getting 100k rows under a second** needs downsampling (vl-convert drew
  100k points in 1.8 s) and no per-row closures in Nushell, or that work moved
  into Rust.

## Size and shape

| Part | Lines | Code lines |
|---|---:|---:|
| [render/mod.nu](./spikes/render/mod.nu) | 368 | 302 |
| — constants | | 7 |
| — column types: detection, strings parsed as dates and numbers | | 49 |
| — picking x, y and series, with errors | | 50 |
| — building the chart: normalizing, series, the line limit, gaps, shared axes | | 61 |
| — the Vega-Lite spec and the theme | | 40 |
| — PNG, kitty output, the terminal check, `render show` | | 41 |
| — `render linechart` itself: flags, `--explain`, `--out` | | 34 |
| — the display hook | | 20 |
| [nu-render](./spikes/nu-render) | 47 | 29 |
| [bench.nu](./spikes/bench.nu) | 36 | 30 |
| [repl.nu](./spikes/repl.nu) | 25 | 16 |

Where it got complicated:

- **Types.** CSV and JSON give strings, and missing values arrive as `""` or
  `unavailable`, so most columns need parsing before any rule applies.
  `describe` returns a type as text, which has to be parsed too.
- **Honesty rules.** Gap filling is 19 lines and produced the worst bug: for
  irregular times the most common step was tiny, and building a grid with it
  hung Nushell until the grid size was capped.
- **Vega-Lite's limits.** Fitting a chart to a width doesn't work with panels
  (vl-convert failed with "SVG has an invalid size"), and a custom `formatType`
  for the axis was silently dropped.
- **Nushell traps**, each found by a failure: `each` drops nulls unless given
  `--keep-empty`, which misaligned columns; `group-by` won't take a column name
  from a variable; an optional positional parameter before a required one
  shifted the arguments; bare words in `if` blocks run as commands.

**The chart-plan seam helped.** The code split along it without trying:
classify and pick (column roles), build the chart (normalized rows and
decisions: lines kept, axes, gaps, steps), the Vega-Lite spec, `to png`, and
`render show`. `--explain` is the plan, so column choice can be tested without
vl-convert, and only the 27-line spec function is specific to Vega-Lite. One
correction: the plan can't be roles alone, because the line limit, gap filling
and axis sharing all need the values. It has to carry the normalized rows. The
seam between rendering and the terminal was needed anyway, for `--out`, `save`
and the hook.

## Recommendations

For the [vision](../../vision.md):

- **Answer the open question with chart values,** and note the costs: `use
  render *` is required, and loops need `render show`.
- **Show `nu-render`'s `--y` as `--y a,b`,** and say it exits with 1 when it
  draws nothing.
- **Decide what `nu-render` does at a human's terminal.** With a file on stdin,
  stdin isn't a terminal, so it prints the message instead of drawing. It could
  draw when stdout is a terminal, querying through `/dev/tty`.

For the [RFC](../../rfc/2026-12-13-render-architecture/README.md):

- **Step 6:** return chart values, drawn by a `peek`-based `display_output`
  hook, with `to png` passing binary values through.
- **Heuristics:** add the three rules above (strings of numbers with
  null-like words, one-value strings, columns that don't split the lines), and
  work out rules for codes, unit columns, when to draw steps, and lone points.
  Make `--explain` return plain strings.
- **Downsampling and per-row work:** 100k rows took 3.7 s at the prompt, well
  over the one-second target.
- **The chart plan:** define it as roles plus normalized rows plus decisions,
  and keep the spec builder as the only renderer-specific part.
- **Height:** size charts to the terminal's rows as well as its columns, and
  give panels a total height budget.

Development aids the prototype showed we need:

- **Column-choice tests:** the seven cases in
  [Column choice](#column-choice-on-real-data), run with `--explain` and
  compared with approved output.
- **A captured-output check:** run `nu-render` and `nu -c` cases with output
  captured, and fail on any ESC byte or non-zero exit where success is
  expected. Done by hand here with `tr -cd '\033'`.
- **A REPL driver:** [repl.nu](./spikes/repl.nu) types commands into an
  interactive `nu -n` in a pseudo-terminal, and term-harness screenshots the
  transcript. It tested the hook, `let`, loops and a user's hook without
  opening iTerm2. Worth moving to `tools/`.
- **A benchmark:** [bench.nu](./spikes/bench.nu) at three sizes, including the
  100k file from `tests/fixtures/synthetic/make.nu --rows 100000`.
- **A spec check:** render each fixture's spec to SVG and count the lines
  drawn, to catch charts that come out empty, like `power_1`'s.
- **Nushell notes for agents:** the traps above, plus `save` routing binary
  values through a module's `to png`, `where $it =~` being slow on long lists,
  and a list piped into an external command arriving as a drawn table, in
  AGENTS.md or a skill.
