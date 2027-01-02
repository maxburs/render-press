# RFC: Reading spans in one place

**Status:** proposed, 2027-01-02.

Timelines and flame charts both draw **spans**, stretches of time with a start
and an end. They find and read them in the same steps, but each chart calls the
steps itself. So a change to how spans are read, such as
[#18](https://github.com/maxburs/render-press/pull/18)'s offsets, has to be made
in both.

This RFC proposes one module that does all the steps. Each chart gives it the
table and the flags, and gets back each row's start and end, or why the row
can't be drawn.

Accepting it means:

1. **`plan::spans` picks the columns that say when spans start and end, reads
   every row, and makes the time axis.** The steps in between become private.
2. **Each chart keeps what only it does:** lanes and state changes in timelines,
   nesting and levels in flame charts.
3. **Colors for states,** such as red for `failed`, move out of `spans.rs` into a
   module of their own, as bar charts use them too.
4. **Nothing users see changes,** except the order of some keys in saved plans.
5. **It's one pull request,** in the charts track, straight after
   [`--explain` for agents](#order), which is being built now. So it puts the
   rest of that track back by one pull request.

The [research](../../research/2027-01-02-code-organization/README.md) has the
changes studied, the other options, and a prototype that passes the checks on
`main`.

## Why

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

Doing it twice also leaves mistakes. Until
[#19](https://github.com/maxburs/render-press/pull/19), if every row ended before
it started, a timeline gave an error that said so, but a flame chart drew an
empty picture.

John Ousterhout calls this
[information leakage](https://web.stanford.edu/~ouster/cgi-bin/cs190-winter18/lecture.php?topic=modularDesign):
one decision that several modules have to know. A common cause, he says, is
arranging code by the order its steps run in. `spans.rs` is arranged that way:
each chart calls 13 of its functions, in an order it has to know.

## Proposal

Today, a timeline does this, and a flame chart nearly the same:

```rust
let mut given = spans::time_flags(flags.start, flags.end, flags.duration);
given.extend([/* its own flags */]);
let settled = spans::settle("timeline", cols, &given, zone, places)?;
let mut pick = Picker::new("timeline", cols, &given)?;
let (start, end) = spans::pick_times(&mut pick, cols, &settled, |_| true)?;
let Some(start) = start else {
    return Err(spans::no_start(&pick));
};
// … pick its other columns …
let calendar = end.calendar(&mut cols, start, &table.zone).map_err(/* … */)?;
for r in 0..table.rows {
    // call misfit, time, early and at, and count the rows left out
}
// find the first and last time, or call nothing_to_draw
// … choose the lanes that fit …
// call dates_warning, check whether the spans are whole days, and call Times::new
```

With the module, it does this:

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

### What charts see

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

The module is a folder: `mod.rs` with the table above, `axis.rs`, and a private
`columns.rs` with the rules for picking, which are today's.

### What it makes easier

- **Exact numbers** changes how times are kept. Reading them, leaving rows out
  and making the axis would change in one place. Each chart's own list of spans,
  and its layout and totals, still change in each.
- **Axes far from 0** changes one type for spans. That's also where a time axis
  shared with line charts could start, if the
  [exact numbers RFC](../2027-01-01-value-formats/README.md#pull-request-3-axes-far-from-0)
  finds that it fits.
- **The planned test that every row is drawn or counted** gets the reason for
  each row left out while reading. Rows left out later, such as those in lanes
  that don't fit, are still counted by each chart.

It doesn't help temperatures, stacked bars, area charts or scatter charts, which
have no spans.

### Order

- **After `--explain` for agents,** which is being built now and changes how
  both charts report. The prototype was built against `main` from before it, so
  the module has to be fitted to it. That took little for
  [#17](https://github.com/maxburs/render-press/pull/17).
- **Before "Words from the glossary", "Smaller cells" and "Exact numbers".**
  Nothing else can be open while one of them is, and the last two rewrite how
  spans are read. This way, they do it once.

## Costs

- **About 100 more lines** in all. The charts' planning loses about 165, and the
  module and the states' colors gain about 275, mostly for types and comments.
  What it saves is places to edit, not code.
- **A wide change to review,** though mostly moves: 19 files in `src/`.
- **Keys in saved plans move.** `zone`, `format` and `domain` go beside `start`
  and `end`, which changes 12 snapshots. Nothing else in them changes, and a plan
  saved by either version draws the same chart in the other.

On a table of 400,000 rows, it took about the same processor time, and 1 to
2% more memory. For 36,523 random timelines and flame charts, the prototype gave
the same plan, warnings or error as `main`. Most random tables have no spans, so
28,331 of those were errors. The other 8,192 were drawn, and every picture was
the same.

## What stays in both charts

Each of these is small, or differs more than it looks:

- the list of roles, and what each role means for warnings;
- the help that says how columns are picked, and the setting that says a chart
  draws spans, which type detection reads;
- the legend's colors, and how `--explain` lists them;
- warnings about rows left out: a timeline counts them, and a flame chart names
  them.

## Alternatives

- **Leave it.** It costs nothing now, and no other chart with spans is planned.
  But the two changes above would each be made in both charts.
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
- **Share a time axis with line charts too.** It's a different set of files, and
  may not fit. The exact numbers RFC tries it where both axes change anyway.
