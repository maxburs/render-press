# RFC: Picking columns in one place

**Status:** accepted, 2026-12-22. See [Outcome](#outcome).

`render` works out what each column holds, then each chart picks the columns
it draws. The first step is shared: type detection runs once, before any
chart plans, as the
[source layout RFC](../2026-12-19-source-layout/README.md) decided. The
second isn't: `columns.rs` finds the columns flags name, but each chart has
its own code for checking their types, ranking the rest and tracking what's
taken. The [data types RFC](../2026-12-21-data-types/README.md) would have to
change all of it, and the chart RFCs would add more. This RFC moves picking
into one module first, with no change to what `render` draws, apart from two
[edge cases](#checking-it).

Accepting this RFC means:

1. Type detection alone decides what a column holds. Charts see each
   column's kind, name, values and shape, and can draw its cells as written,
   but can't ask which format the values were in.
2. One module, `src/plan/pick.rs`, finds and checks the columns flags name,
   tracks which are taken and reports how each was used. A chart gives it an
   ordered list of rules for each role, such as "a datetime named like a
   time, then any datetime, then a sorted number".
3. Line charts, timelines and flame charts move to it in one pull request.
   Their plans and warnings don't change, apart from those edge cases, and
   `--explain` only gains a line saying why each column was picked.
4. The data types RFC leaves out a column `render` would have picked if
   some of its values don't fit its type. This module does that, by going
   on to the next column that matches, so no chart has code for it.
5. It comes after the [chart options](../2026-12-20-chart-options/README.md)
   and before the data types and the new charts, which can then be built in
   parallel.

## Why

- **There are three pickers, and more are coming.** They're about 530 lines:
  `choose` in the line chart, the timeline and the flame chart, and what the
  last two share in `spans.rs`. The accepted chart RFCs add one for
  [bars, columns and pies](../2026-12-21-bar-and-pie-charts/README.md#picking-columns)
  and one for
  [scatters](../2026-12-22-area-and-scatter-charts/README.md#picking-columns-for-scatters);
  areas pick as line charts do, but never bools.
- **They do the same work in different words.** Whether a column is still
  available is `free` in one, `used` in another and `open` in the third. The
  code that reports each column's use is written three times. The reasons
  for ignoring a column, and the words for one of the wrong type, are each
  written twice.
- **The data types RFC would change every one.** Naming the bad value when a
  flag's column doesn't fit, leaving out a column whose bad values kept it
  from being picked, and suggesting a flag that fixes it are all part of
  picking a column.
- **A chart's rules are hard to read.** The order in which a line chart
  looks for its x is spread over 30 lines of closures.

## Proposal

### What a chart can see

| A chart can use | Such as | Not |
|---|---|---|
| Kind | datetime, number, duration, file size, bool, text, nested, and whether a number is a percent | The format: ISO 8601, clock text, a number named `took_ms` |
| Name | like an ID, a time, an end or a state | |
| Values | nanoseconds, bytes or microseconds since 1970, always in one unit for each kind | The unit they were written in |
| Shape | sorted, whole numbers, how many different values text has (a chart counts any others itself), whether times have offsets | |
| Cells as written | for labels, IDs and lists | For anything else |

A chart works out anything else from the values. Charts that need the same
test share a helper: whether times are binned by hour or day will be one, in
`src/plan/times.rs`.

So `1.5s`, `PT1.5S` and Nushell's own duration are the same to every chart.
Reading a new format changes type detection and nothing else, and every
chart gets it. Adding a chart doesn't touch type detection. Only something
new for charts to tell apart touches both, as the data types RFC's percents
do: they're numbers, but a pie or a stack can't add them up.

A rule can therefore ask for a datetime, but not for an ISO 8601 one. If
charts could ask for formats, one column could be a time in one chart and a
number in another, while `--explain` shows a single type for it. No rule in
the accepted RFCs needs a format. The nearest is the bar chart's x, which
wants times binned by day or hour, and that's a question about the values:
`2026-12-22` and a midnight from a database both pass.

One exception stays for now. Timelines and flame charts take a number as a
duration if its name ends in a unit, which is a rule about names. Moving it
to type detection changes what line charts draw, so the data types RFC does
that, not this one.

### Rules, in order of preference

A chart asks for each role in turn. Each rule says what a column must be,
and the first rule that matches a free column, one no role or flag has
taken, wins. Between columns that match the same rule, the first in the
table wins. This is a line chart's x and y:

```rust
let measure = Rule::of(MEASURES).unless_named(names::is_id);
let x = pick.first(Role::X, &[
    Rule::of(&[Datetime]).named(names::is_time),
    Rule::of(&[Datetime]),
    Rule::of(&[Number, Duration])
        .unless_named(names::is_id)
        .that(TypedColumn::is_sorted)
        .leaving(Role::Y, &measure),
]);
let y = pick.all(Role::Y, &[measure, Rule::of(&[Bool])]);
```

`first` takes one column. `all` takes every free column that matches the
first rule with any match, so bools are drawn only when no measure is free.
Both return the flags' columns if they were given, without trying a rule.
`leaving` asks for another column to be left for a role: one that the role's
flag names or that's free, and that matches the rule given. So a sorted
number is x only if there's another measure to draw against it.

What each chart picks today, written as preferences:

| Chart | Role | In order of preference |
|---|---|---|
| Line | x | A datetime named like a time; any datetime; a sorted number or duration not named like an ID, if another measure is left for y; else the row number |
| Line | y | Every measure not named like an ID; else every bool |
| Line | by | *Code:* text whose values repeat, each kept if it splits the rows further |
| Timeline, flame | end or duration | A datetime named like an end, if another is left for the start; the first column that's a duration, or a number with a unit in its name; else none: a timeline then draws each row as a change of state, lasting until the next, and a flame chart fails |
| Timeline, flame | start | If there's no end, a datetime named like a change. Then, with or without an end: one named like a start; one named like a time; any datetime |
| Timeline | color | A column named like a state; else, once lanes are picked, *code:* one that tells apart each lane's rows |
| Timeline | by | Text whose values repeat, not named like a state, with more than one value if possible; but with no end and no color yet, from a flag or a name like a state, a lone such column is left to be the color. With no end, *code:* also a column that tells apart rows sharing a lane and a time, as below |
| Flame | id, parent | *Code:* pairs of columns whose names match |
| Flame | path | Text or a list named like a path |
| Flame | color | A column named like a state |
| Flame | name | *Code:* text named like a name, then other text, ranked by its number of different values |

The accepted charts fit too. A bar chart's x is binned datetimes, then text
or bools with more than one value, then IDs no two rows share. A scatter's x
is the first measure not named like an ID, if another is left for y, then a
datetime named like a time, then any datetime.

**Rules don't try to say everything.** Five picks above are marked as code:
they compare columns with each other, or rank them, and a rule sees one
column at a time. For those, a chart lists the free columns that match a
rule with `matching`, chooses among them itself, and records its choice, and
why, with `take`. A line chart's limit of 10 lines still applies after
picking, since it depends on what was picked.

**A timeline of state changes may add a column to its lanes.** A lane shows one
state at a time, so of rows that share a lane and a time, only the latest is
drawn: the last in the table, or the first if the table lists the newest first.
If there are any such rows, and no `--by`, the lanes also split by the first
column, text before numbers, that meets all of these:

- It's text that could name the lanes, or whole numbers that repeat. If the
  column of states isn't known from a flag or its name, it's only numbers, as
  the text may be the states.
- It differs in all the rows that share a lane and a time.
- It has no more values in the average lane than the most rows that share one
  lane and one time. This keeps out readings, such as temperatures.
- It doesn't follow from the lane and the state, as an `alarm` that's 1 in one
  state and 0 in the others does.

If rows still share a lane and a time, even with `--by`, a warning counts those
whose state isn't the one drawn. Of the columns that meet the first condition,
it suggests the one that would leave the fewest rows sharing a lane and a time,
if it makes at most one lane for every two rows.

### The module

`pick.rs` replaces `columns.rs`, which finds the columns flags name and
words the errors about them:

```rust
/// Picks a chart's columns: those its flags name, then the best of the rest
/// for each role, as the chart asks for them.
pub(crate) struct Picker<'a, R> { /* … */ }

impl<'a, R: Role> Picker<'a, R> {
    /// Fails if a flag names a column that isn't there, is named twice, or
    /// isn't what its role takes.
    fn new(chart: &'static str, cols: &'a [TypedColumn], flags: &[Flag<R>])
        -> Result<Self, Error>;
    /// The columns a flag named for this role.
    fn given(&self, role: R) -> &[usize];
    /// The flag's column, or the first free one the earliest rule matches.
    fn first(&mut self, role: R, rules: &[Rule<R>]) -> Option<usize>;
    /// The flag's columns, or every free one the earliest rule matches.
    fn all(&mut self, role: R, rules: &[Rule<R>]) -> Vec<usize>;
    /// The free columns a rule matches, for a chart to choose among.
    fn matching(&self, rule: &Rule<R>) -> Vec<usize>;
    /// Takes a column the chart chose, with the reason for `--explain`.
    fn take(&mut self, role: R, column: usize, why: String);
    /// An error for this chart, with help listing the table's columns.
    fn fail(&self, message: String) -> Error;
    /// Ends picking, so the plan can change the columns.
    fn done(self) -> Picked<R>;
}

impl<R: Role> Picked<R> {
    /// Ignores a column and says why, such as a line past the limit.
    fn leave_out(&mut self, column: usize, why: &str);
    /// How every column was used, once the plan is done with them.
    fn report(self, cols: &[TypedColumn]) -> Vec<ColumnUse<R>>;
    fn fail(&self, message: String) -> Error;
}
```

Roles stay each chart's own `enum`, as today. A `Flag` is a role, the
columns named for it, what the role takes, whether it reads cells as
written, as `--by` does, and whether another role may have its columns too,
as only a flame chart's `--color` allows. What the role takes is both the
check and the error's words: "not a datetime, number or duration". The chart
writes the words, so they can end with a hint, such as an area chart's that
a timeline draws bools. Behind this:

- columns flags name are found and checked for their kind before anything is
  picked;
- a column named twice, by two flags or by one, is refused, and one a flag
  names is never picked for another role. A flame chart's `--color` is the
  exception to both, and a column it shares is reported under its other
  role;
- errors are worded in one place, and so are the reasons `--explain` gives
  for ignoring a column. A line chart gives three reasons of its own with
  `leave_out`: a bool beside measures, text that doesn't split the lines
  further, and a line past its limit.

A chart checks the rest itself and words the error with `fail`: that a
number given to `--duration` has a unit in its name, that `--end` and
`--duration` aren't both given, or that a pie's `--y` names one column. It
also has the table's columns, so it can look at any of them, taken or not.

`Picked` is separate because a plan isn't done with its columns once they're
picked. A line chart drops lines past its limit, a log scale drops values,
and a span chart may read a column without offsets as local time, which
`--explain` then says. Some errors come after picking too, such as `--x-log`
leaving nothing to draw.

What a chart then does with a column it used stays in its plan, and in the
chart's own lines of `--explain`, as with the lines a line chart leaves out.
A stack that puts some measures together as `(k others)` says so there.

Names stay in `names.rs`, and those only flame charts use stay in their
folder. What timelines and flame charts share stays in `spans.rs`, written
as rules.

### Values that don't fit

The data types RFC reads a column as what most of its values are, and
[decides](../2026-12-21-data-types/README.md#malformed-data) what happens to
the few that don't fit. If a flag that needs that type, such as `--y`, names
the column, the chart fails and says which value is wrong. If `render` would
have picked it, the column is left out with a warning. That RFC's `--type`
flag turns those values into gaps instead, so the column fits, however it's
picked.

Flags are checked for this where they're checked for their kind, unless the
flag reads cells as written: then every value fits. For the rest, `first`
and `all` do it: when a rule reaches a column with values that don't fit,
they note a warning, one for each column however many rules reach it, and go
on to the next column, then the next rule. So with one bad date in `day,
pipeline, runs`, a bar chart's x is `pipeline`. A line chart's x, which
can't be text, is the row number. The column keeps the kind most of its
values have, so no rule picks it as text instead. In more detail:

- **A rule that reads cells as written says so,** with `.as_written()`, and
  takes the column anyway. A timeline's color is one: its `status` can be
  numbers and an `error`.
- **`leaving` and `matching` skip these columns,** unless the rule reads
  cells as written. So the picks are the ones the table would give without the
  column. `matching` gives no warning when it skips one, so a rule must read
  cells as written if the chart may take what it matches. That suits those
  picks, which are text, IDs and names.
- **`leaving` looks for a column besides the one being tried,** rather than
  for two in all, since the one being tried may be passed over. So a span's
  bad end is still tried, and warned about, when its start is the only other
  datetime. So is a scatter's x when there's one other measure.
- **If the chart then fails,** as a flame chart does with no end, the error
  gives its own reason and then the warnings, which name the bad values and
  the `--type` that would keep the column. The bar chart above fails too if
  its pipelines repeat.

A bar, column or pie chart's `--x` reads cells as written, since any text can
be a category. So one bad date there makes every date text, drawn in the
table's order rather than by date. The chart draws them, with a warning that
names the bad value and the `--type` that puts the dates back in order.

No chart has code for leaving out a column. A bar chart does look at the
table itself to tell events from a summary, so there a time column with one
bad value still counts as times. And a span chart needs to know which gaps
were values that didn't fit, since it leaves out those rows, while an empty
end means the span is still running. So type detection marks them.

Until the data types RFC is built, every column's values fit its kind. So
this RFC's pull request has none of this, and that RFC's pull requests add
it.

## Checking it

- **Nothing drawn changes.**
  [`tests/unchanged.rs`](../../../tests/unchanged.rs) holds each fixture's
  whole plan and `--explain` output for each chart, and runs that fail or
  warn, 72 of them once chart options merge, printed in full. It was written
  for the source layout RFC's move. The other snapshots cover the drawings.
  All must pass as they are until the last commit, which only adds a line to
  `--explain`, with two exceptions:
  - a command with two mistakes, such as a misspelled `--x` and a `--y` of
    text, may report the other one first;
  - in a line chart, a number that `--by` names no longer counts as a measure
    left for y. In a table of `step` and `status`, `--by status` makes `step`
    x today and then fails, with nothing to plot. It will draw `step` against
    the row number.
- **More tables, before anything moves.** No fixture there draws a line
  chart against a number, a duration or the row number, or draws bools, or
  nests a flame chart by a path. Other tests check parts of these, but not
  the whole plan. The first commit adds a table for each rule the fixtures
  miss, and for what's easy to get wrong in the move:
  - a flame chart's `--color` naming its start, end or name;
  - `--x` naming the only measure, beside a bool;
  - a line chart's `--by` naming a number, beside a sorted one;
  - a timeline's `--by` naming one of two datetimes;
  - a timeline whose color is its only text column, or a bool;
  - reasons for ignoring a column that depend on the flags given.
- **The module is tested through `Picker`,** with a small table for each
  case: an earlier rule beats an earlier column; a flag beats every rule; a
  taken column isn't picked again, apart from a flame chart's color; `all`
  goes on to the next rule when a match is taken; `leaving` counts a column
  the role's flag names, but not one taken by another role, nor the one being
  tried; each error's words; and each reason a column was picked or ignored.

## Delivery

One pull request, after chart options merge, with a commit for each step:

1. Cases for the rules no fixture reaches.
2. `pick.rs` with its tests.
3. The line chart.
4. Timelines and flame charts together, since they share `spans.rs`. Then
   `columns.rs` is removed. In [architecture.md](../../architecture.md),
   "detect types, pick columns" becomes two boxes, so the seam between them
   shows.
5. Words for each rule, and a line in `--explain` that gives them for the
   columns `render` picked itself, as it does today for those it ignored:

   ```json
   "picked": "started_at (a datetime named like a time), duration_s (a measure)"
   ```

The bar chart RFC asks for that last one. It's here because it changes what
every chart prints, so adding it in the bar chart's pull request would clash
with the others built at the same time.

After that, the data types and the new charts can be built at once. The
chart RFCs say they start after chart options; with this RFC, they wait for
its pull request too. The work overlaps in shared drawing, such as axis
units and ticks, in the flags every chart takes, and in the test for regular
times. The bar chart's pull request moves that test to `src/plan/times.rs`,
and the area chart's, which moves the line chart's planning, puts it there
too if it merges first. Whichever merges second adapts:

| Work | Changes |
|---|---|
| [Data types](../2026-12-21-data-types/README.md#delivery) | The readers, type detection, the parsers flags share, `--type` on every chart, `spans.rs`, axis units and ticks, and `pick.rs` for values that don't fit |
| [Bars, columns and pies](../2026-12-21-bar-and-pie-charts/README.md#delivery) | Their folders, and shared drawing |
| [Areas and scatters](../2026-12-22-area-and-scatter-charts/README.md#delivery) | Their folders, and the planning areas share with line charts |

The area RFC's first pull request, which moves what lines and areas share,
stays as planned, with the line chart's rules among what moves.

## Room for later

- **Choosing the chart.** If a bare `render` ever picks the chart, as
  [ideas.md](../../ideas.md) suggests, "do these rules find every role?" is
  a question the module can answer.

## Alternatives

- **Leave each chart its own picker,** and add the data types RFC's changes
  to each. That's least work now, but five copies of the bad-value rule, each
  to be kept the same, and the new charts would start by copying a picker.
- **Share only the bookkeeping:** flags, errors and reports, with each chart
  still ranking columns in its own code and calling `take`, which could
  refuse a column whose values don't fit. It removes most of the repetition
  and rewrites less. But the order a chart prefers would still be spread
  over closures, and each would have to remember which columns are free, and
  that `take` can refuse.
- **Pick twice:** let the chart pick columns with values that don't fit,
  then leave those out and pick again. A draft of this RFC did. But the
  first round can fail where the second wouldn't, so it needs its own rules
  for errors. Going on to the next column needs none.
- **Rules as data only,** with no code, as a table a chart fills in. It
  reads best, but pairs of IDs, lanes and series can't be written that way
  without adding a word to the rules for each.
- **Let charts ask for a format,** as in "ISO 8601, then any datetime, then
  a number". See [above](#what-a-chart-can-see).
- **Describe what a column can do instead of its kind,** such as "can be
  measured" or "can be ordered". There are nine kinds and the charts mostly
  want one or two, so it would add words without removing any.
- **Do it after the data types.** The types would then be written into three
  pickers and moved afterwards.

## Costs

- About 530 lines that work are rewritten with little new to show for it.
  The snapshots guard the output, but only for the tables they hold.
- Data types and the new charts wait for one more pull request.
- Three charts shape the module, and the next may not fit. That's why it has
  few methods, and a chart can always choose for itself with `matching` and
  `take`.
- A rule is one more thing to learn before changing how a chart picks.

## Outcome

Accepted on 2026-12-22, after a review by a panel of models, three rounds of
review by a fresh reader, and a check of the chart RFCs' picks against it.
The decisions:

- **Picking moves into one module first,** in one pull request after chart
  options. The data types and the new charts start once it merges, and can
  then be built in parallel.
- **Charts ask for kinds, not formats,** in order of preference, and can
  still choose in their own code.
- **A column with values that don't fit is passed over** for the next that
  matches, with a warning, in one pass rather than by picking twice.
- **`--explain` says why each column was picked,** in this pull request's last
  commit rather than in the bar chart's.
- **A line chart whose `--by` names a number may draw where it failed,**
  against the row number, when no other measure is left. That and which of
  two mistakes is reported first are the only other changes to what's
  printed or drawn.
- **A bad value in the column that a bar, column or pie chart's `--x` names**
  makes the column text, drawn in the table's order, with a warning. Failing,
  and leaving out the row, were the other choices: `--type day=datetime`
  already leaves it out.

Three things were settled while building it. The first and last add to the
changes in output above:

- **A line chart whose `--by` names a number may change even where it
  didn't fail.** x takes a sorted number or duration only if that leaves a
  measure for y, and the one `--by` names no longer counts. In a table of a
  sorted `step`, a numeric `status` and a bool `up`, `--by status` drew `up`
  against `step`. It now draws `step` against the row number, and `--x step`
  brings back the old chart. Keeping it would have taken an exception for
  bools, one more rule to explain. Where x becomes the row number, `--x-log`
  now fails, as row numbers have no log scale.
- **The plan stores why each column was picked,** in `picked` beside the
  column's `use`. `--explain` only prints it, as it does the reasons for
  ignoring a column. The field is optional, so older saved plans still draw.
- **Columns are told apart by position, not name,** as two can share one.
  Before, when a line chart left out a column for being over the line limit,
  `--explain` gave any other column of that name the same reason.

**Changed 2027-01-01: a timeline's lanes can be numbers,** if state changes
share a lane and a time, as [the rules](#rules-in-order-of-preference) now say.
Before, only text could name them, so numbered devices shared one lane. Of those
that changed at the same time, all but the last in the table vanished, with no
warning.

- **Two public logs of numbered factory machines shaped the rule:**
  [company A's 9 and company B's 18](https://github.com/HumanCenteredTechnology/SME-Manufacturing-Dataset).
  Both now get a lane for each machine. Of 7,056 short tables cut from them,
  3,345 do, 1,904 get a warning that suggests the machines' column, and 8 get
  lanes by another column, with no warning. None leaves out rows with no
  warning, as 5,046 did before.
- **The limit on values favors a warning over wrong lanes.** With up to one
  lane for every two rows instead, 1,870 more of those tables would get a lane
  for each machine. But 170, not 8, would get wrong lanes with no warning, such
  as one for each `power_avg`, and [one car's log](https://github.com/teslamate-org/teslamate/blob/main/elixir/test/fixtures/import/05_dst/TeslaFi102019.csv)
  would be split by `sleepNumber`.
- **In a table listed newest first, the first of the rows at one time is
  drawn,** as it's the latest. GitHub [lists a commit's statuses that way](https://docs.github.com/en/rest/commits/statuses#list-commit-statuses-for-a-reference).
  In [one commit's](https://api.github.com/repos/elastic/elasticsearch/commits/49fde5520051f71abfe42ec04fa4942e96b73cc2/statuses),
  `CLA` went from pending to success within a second, and was drawn as pending.
