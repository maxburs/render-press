# Research: why changes spread over so many files

[#18](https://github.com/maxburs/render-press/pull/18), which lets timelines and
flame charts draw offsets such as `start_ms`, changed 30 files in `src/`. This
looks at why, and at which ways of rearranging the code would make later changes
land in fewer places. It reads the diffs of five changes, compares them with
[#17](https://github.com/maxburs/render-press/pull/17), which stayed small, and
tries one option as a prototype. It was done on 2027-01-01 and 2027-01-02. It
began from commit 6b2ab1b, and the prototype was last compared with 2dd59d9.

**Decided on 2027-01-02:** fix the flame chart bugs found here first, which
[#19](https://github.com/maxburs/render-press/pull/19) did. Build [one module
that reads spans](#the-module-that-reads-spans) in one pull request, and drop it
if it turns out not to be worth it. Try sharing the time axis as part of "Axes
far from 0", and keep two if they don't fit together. Leave the rest as it is.

## Summary

- **The new charts didn't spread. New kinds of values did.** Bar and column
  charts put about 1,190 of their 1,299 new lines in their own folder. Offsets,
  times with no date and percents each changed 14 files or more.
- **Of #18's 30 files, about 17 had to change,** as far as I can judge. It was
  several features in one: offsets, ticks below a second, and placeholder dates.
  The other 13 changed because of how the code is organized.
- **Timelines and flame charts repeat the same steps.** That's the largest cause
  we can still remove. Of the 11 commits that changed the flame chart since
  `--type` was added, 8 changed how spans are read, and had to change the timeline
  too.
- **Each chart had its own rule for "is this column text?"** Some of them missed
  cases, which left bugs in flame charts. #19 gave them one rule.
- **Time axes are written twice,** for line charts and for spans.
- **The accepted RFCs fix much of the rest,** but none of these three. They
  don't need to change, except that one now suggests trying a shared time axis.
- **A prototype of the spans module works.** It gives the same plan, warnings or
  error for 94,269 random tables. If those 8 changes were made again on today's
  code, I estimate 12 edits to the two charts' files instead of 21. It has about
  100 more lines in all, so what it saves is places to edit, not code.

## What the changes touched

| Change | Files in `src/` | Why so many |
|---|---:|---|
| Times with no date ([#15](https://github.com/maxburs/render-press/pull/15)) | 30 | About 13 changed because an optional time zone became `Calendar`, a type that answers every question about showing times. That cost came once: later changes to it stay inside |
| Offsets ([#18](https://github.com/maxburs/render-press/pull/18)) | 30 | [Below](#what-spread-in-18) |
| Percents (fc8b8b7) | 14 | Panels, ranges, units and labels each list every type of measure. The [quantities RFC](../../rfc/2026-12-28-quantities/README.md) fixes most of this |
| Durations from text (7c5c43f) | 12 | Every rule that looked for text also had to accept text that's now read as a duration, such as `5m` |
| Bar and column charts (a781adc) | 10 | Nearly all in their own folder. The edits to shared code are small |
| Timelines that hide data ([#17](https://github.com/maxburs/render-press/pull/17)) | 4 | Nearly all in the timeline's planning |

The [picking RFC](../../rfc/2026-12-22-picking-columns/README.md#what-a-chart-can-see)
says that reading a new format changes type detection and nothing else. That has
held for plain formats: file sizes from text took 4 files, and thousands
separators 7. It broke in two places. Charts had no way to ask for "text, however
it was read". And `spans.rs` asks how columns of times were written, to tell
clocks from offsets.

### What spread in #18

| Cause | Files that needn't have changed |
|---|---|
| Timelines and flame charts repeat the steps that read spans | The timeline's `plan` and `draw`; the flame chart's `draw`, and its `plan/mod`, `plan/columns` and `plan/report` |
| Type detection is told whether the chart draws spans | `charts/mod.rs`, and tests in `categories.rs` and `pick.rs` |
| An axis's title now depends on its ticks, and time axes are written twice | `barchart/draw.rs`, `linechart/plan.rs`, `draw/xy.rs` |
| An exception made for spans earlier was taken out | `report.rs` |

`draw/bars.rs`, which lays out the axis for spans, had to change either way.

## Options

| Option | What it would save | Decision |
|---|---|---|
| **One rule for text,** which every chart uses | Edits like those for durations and percents, in about 3 files each. It also fixes the bugs below | Built in [#19](https://github.com/maxburs/render-press/pull/19) |
| **One module that reads spans,** for timelines and flame charts | The 6 files in the first row above, 3 of which wouldn't change today either. Over all 8 commits that changed how both charts read spans, about [9 of 21 edits](#the-module-that-reads-spans) | Build it, in one pull request |
| **One time axis,** for line charts and spans | About 3 files of #18. "Axes far from 0", in the [exact numbers RFC](../../rfc/2027-01-01-value-formats/README.md#pull-request-3-axes-far-from-0), would otherwise write origins and short labels twice | Try it there, and [keep two](#the-two-time-axes) if it doesn't fit |
| **Detect types without knowing the chart** | 3 files of #18, mostly tests | No: little to gain, and not tried |
| **Leave it** | | For everything else |

None of these helps temperatures, stacked bars or area charts. With all of them,
#18 would still have changed about 20 files.

**What the accepted RFCs fix:** [quantities](../../rfc/2026-12-28-quantities/README.md)
puts each measure's rules in one place, which is most of why percents took 14
files. [Exact numbers](../../rfc/2027-01-01-value-formats/README.md) hides how a
column stores its values. Neither covers the steps that read spans, the two time
axes or the rules for text.

### The module that reads spans

Since `--type` was added on 2026-12-22, 11 commits have changed the flame chart.
8 of those changed how spans are read, and had to change the timeline too. This
counts the files each one changed in the two charts' folders. The last two
columns estimate, from its diff, how many it would change if it were made again
on today's code, and with this module. Today's is lower because some of those
edits moved steps into shared code:

| Change | Then | Today | With the module |
|---|---:|---:|---:|
| Offsets (7b84f1e, #18) | 8 | 5 | 2, for help text and a setting |
| Times with no date (eeeaa0f, #15) | 6 | 3 | 0 |
| Say where a bad value is (603d7e5) | 4 | 4 | 4, but with fewer lines |
| `--type` (e38e526) | 3 | 3 | 3 |
| Warn about starts with no date (a87f35e) | 2 | 2 | 2 |
| Say why nothing can be the start (80c5be9) | 2 | 0 | 0 |
| Read `temp_min` as a number (e6b5d35) | 2 | 2 | 0 |
| Durations from text (7c5c43f) | 2 | 2 | 1, as only flame charts have paths |
| **All eight** | **29** | **21** | **12** |

So it would save about 9 of 21 edits. Files outside the two folders aren't
counted: most of these changes edit `spans.rs` or type detection too, and still
would. Two planned changes touch the same steps: exact numbers and axes far from
0.

Doing it twice also leaves mistakes. Until #19, if every row ended before it
started, a timeline gave an error that said so, but a flame chart drew an empty
picture.

John Ousterhout calls this
[information leakage](https://web.stanford.edu/~ouster/cgi-bin/cs190-winter18/lecture.php?topic=modularDesign):
one decision that several modules have to know. A common cause, he says, is
arranging code by the order its steps run in. `spans.rs` is arranged that way:
each chart calls 13 of its functions, in an order it has to know.

**When:** after `--explain` for agents, which is being built and changes how
both charts report, and before "Words from the glossary", "Smaller cells" and
"Exact numbers". Nothing else can be open while one of them is, and the last two
rewrite how spans are read. This way, they do it once.

Other ways to do it, and why not:

- **Do it inside "Exact numbers".** One fewer pull request, but that one already
  changes how every chart reads values. A move that changes nothing is easier to
  check on its own.
- **Share what the time roles mean too.** That would save 3 more edits: 2 in
  a87f35e and 1 in e38e526. A first prototype did, but it took a trait that
  fills in another trait, which was harder to follow than two short lists.
- **Keep the axis's parts as fields of each plan.** The snapshots wouldn't change.
  But both charts would still have to pass the start, the end and the times to
  each function that writes a title, summary, warning or `--explain`.
- **Plan both charts with one planner.** What's left in each after this, lanes
  and nesting, has nothing in common.
- **Share only the small parts,** such as the flags and the colors. Cheap, but
  the steps are what changed in most of the eight commits.

### The two time axes

Line charts have `X`, in `plan/xy.rs`, and spans have `Times`, in
`plan/spans.rs`. Each has its own code for the axis's title, padding, ticks and
what `--explain` says, in `draw/xy.rs` and `draw/bars.rs`. They differ in ways
that may not be worth merging:

- spans are kept in milliseconds, and a line chart's x in its axis's unit;
- a line chart's x can be a number or a row, and have a log scale;
- each pads a single value differently;
- spans keep the label at 0 inside the image;
- saved plans write them differently, and old ones must still load.

## Bugs found

#19 fixes these, all in flame charts:

- Names and IDs such as `5m` or `1d` were ignored, because they were read as
  durations. This had worked before durations were read from text.
- Paths such as `5%` were ignored, for the same reason.
- If every row was left out, the chart was empty. A timeline gives an error that
  says why.

It also fixes one in both charts: if two names differed only by a leading zero,
such as `v1` and `v01`, their colors could change from run to run.

Two more aren't fixed. Both are in [bugs](../../bugs.md): flame charts nest by
`parent_name` if it comes before `parent_id`, and don't recognize `span_id` with
`parent_id`.

## The prototype

[spans-module.patch](spikes/spans-module.patch) applies to commit 2dd59d9, which
has #17 and #19, and needs the Rust in `flake.nix`. It leaves out the updated
snapshots. A chart uses the module like this:

```rust
let (mut pick, times) = spans::pick("timeline", &mut table, flags.times, others, |_| true)?;
// … pick its other columns …
let picked = pick.done();
let spans = times.read(table, picked, |_| None)?;
for (row, start, end) in spans.drawable() {
    // put the span in its lane
}
// … choose the lanes that fit …
let axis = spans.axis(drawn);
```

The two closures are for flame charts, which also need a path or a pair of IDs.
The first says whether a column can be a length, as text such as `5m` in a column
named `path` can't. The second gives the column a row has nothing in, such as its
path.

| | What it does |
|---|---|
| `TimeFlags` | `--start`, `--end` and `--duration`, with their help, for both charts |
| `SpanRole` | Each chart's list of roles says which are the start, end and duration |
| `spans::pick` | Works out whether clocks and numbers are datetimes or offsets, and picks the columns of times. Returns the picker, for the chart's other columns, and `SpanColumns`. Fails if nothing can be the start |
| `SpanColumns` | The columns picked. Says which is the start, and whether rows are state changes, which have no end. `read` reads every row. It fails if only one of the start and end has dates, or if no row can be drawn, and says why |
| `Spans` | The rows that can be drawn, with their starts and ends, and for the others, the reason: a value that can't be read, no start, an end before the start, or no path. Also how each column was used, and the warnings |
| `SpanAxis` | What the chart saves and draws: the names of the columns, the first and last time, and how to show times. It writes its own title, and its part of the summary, warnings and `--explain`. `Spans::axis` makes it from the spans the chart drew |

Each call needs what the one before it returned, so a chart can't make them out
of order. Once `read` returns, the rows that can be drawn are settled. A chart
still chooses which of them fit, such as by leaving out lanes. `drawable` gives
each row with its start and its end, or no end for a state change or a span
that's still going, and the chart decides where to end those.

Colors for states, such as red for `failed`, move out of `spans.rs` into a module
of their own, as bar charts use them too. Each chart keeps its lanes or nesting,
its list of roles, its help, and its warnings about rows left out.

**It behaves the same.** 20,000 random tables were planned as each of the five
kinds of chart, before and after, skipping tables the tests can't use. All
94,269 gave the same plan, `--explain`, warnings and summary, or the same error.
Of the 36,523 timelines and flame charts, 28,331 were errors. The other 8,192
were drawn with each version, from its own plans and from the other's, and every
SVG was the same. Only the order of the axis's keys in saved plans changed. All
the checks pass once 12 snapshots have the new order.

**It takes about the same time.** Each version drew a CSV of 400,000 spans
12 times, taking turns. These are medians, with the lowest and highest:

| | Processor time before | After | Memory before | After |
|---|---:|---:|---:|---:|
| Timeline | 0.94 s (0.89–1.08) | 0.96 s (0.90–1.04) | 360 MB (336–373) | 364 MB (356–370) |
| Flame chart | 1.42 s (1.31–1.54) | 1.42 s (1.34–1.57) | 505 MB (470–508) | 513 MB (483–513) |

**#17 was a test of it.** The module was first built without #17, which adds
128 lines to the timeline's planning. Fitting it in took two small methods: one
for the start column, and one for a row's start as text.

**Lines of code,** with comments and tests:

| | Before | After |
|---|---:|---:|
| The timeline's `plan.rs` | 803 | 710 |
| The flame chart's `plan/mod.rs` | 536 | 477 |
| The flame chart's `columns.rs`, `nesting.rs` and `report.rs`, in `plan/` | 852 | 840 |
| Smaller changes to 10 other files | | −13 |
| `spans.rs`, then the new module and `states.rs` | 1,054 | 1,331 |
| All of `src/` | | +100 |
