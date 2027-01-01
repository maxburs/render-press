# Describing charts to people who can't see them

Research for `--describe`, in the [`--explain` and `--describe`
RFC](../../rfc/2026-12-30-explain-and-describe/README.md): which facts a chart's
description should give, and in what words.

The RFC was accepted with a draft of the sentences, and left two things to
research: whether other wording works better, and whether averages over parts
that split weeks unevenly mislead. What follows are recommendations. The RFC's
[Outcome](../../rfc/2026-12-30-explain-and-describe/README.md#outcome) says which
were accepted.

## Summary

Most of the draft holds. Five things should change:

| | Draft | Change to | Why | How sure |
|---|---|---|---|---|
| Averages | Five equal parts of the time | The calendar step that gives about four parts, such as months, and the name or start of each | A reader has to work out which days an equal part covers, and it can reverse a small change. Calendar steps got the fewest wrong answers and take less time to hear, but that rests on a few questions. [More](#averages-over-parts) | High on the problem, medium on the fix |
| Comparing lines | Nothing compares them | Start each line with its average, and put the highest first | From the draft, agents got two questions about ten lines wrong every time. With the averages, they got both right every time. [More](#comparing-lines) | High on the averages, medium on the order |
| Units and months | `12 min 41 s`, `Nov 7` | `12 minutes 41 seconds`, `November 7` | A common screen reader voice says `4 d 8 h` as "four dee eight aitch". [More](#numbers-dates-and-lengths-of-time) | High on units, medium on months |
| Timelines | Each state's count and total, and the longest span | The same, and the last state | Without it, nobody could say whether a light was on at the end. [More](#timelines) | Medium |
| Most items listed in a chart | 100 | 40 | A hundred bars would take four minutes to hear. [More](#listing-or-summarizing) | Low: 40 is a judgment |

Three smaller changes are judgments: write averages to three digits, name the
spans in each state near the start of a flame chart, and give the lowest and
highest of a list of more than five.

**Keep trend words out,** such as "rising" and "steady", and don't add "up 23%"
either. Blind readers want to know the trend, but in the test the averages alone
gave every agent the right one. How sure: medium, as the test couldn't show
whether words help people. [More](#trend-words)

With those changes, the RFC's example becomes:

```
Line chart of active_users by date, September 1 to November 29, 2026, with 4 lines by platform.
Lines go from the highest average to the lowest.
web: average 12,600; in parts 12,100 in September, 12,700 in October and 13,100 in November. Lowest 9,299 on September 5, highest 15,044 on November 24. 1 gap.
mobile: average 9,190; in parts 8,460 in September, 9,120 in October and 10,000 in November. Lowest 7,015 on October 7, highest 11,543 on November 28. 1 gap.
desktop: average 5,320; in parts 5,340 in September, 5,320 in October and 5,320 in November. Lowest 3,804 on November 7, highest 6,454 on November 10. 1 gap.
tablet: average 1,300; in parts 1,250 in September, 1,290 in October and 1,360 in November. Lowest 977 on October 7, highest 1,654 on November 28. 2 gaps.
```

That's the wording tested. "In parts" could go, as each part has a name.

It takes 90 seconds to say, against 93 for the draft. Four of the six
charts tested take longer, up to 24% more for a timeline: 151 seconds against 122.
Over the 24 charts
that our fixtures draw without flags, the median description grows from 637
characters to 786, and the longest from 2,333 to 2,953.

**The biggest gap:** nobody has tested any of this with blind readers, on
timelines and flame charts least of all.

## How it was done

- **48 researchers,** each a MAI Code 2.1 agent, took one slice of the subject,
  such as the W3C's guidance, Highcharts or studies with blind readers. Their
  brief and slices are in [prompt.md](prompt.md), and their reports in
  [reports/](reports/). `[16]` is report 16.
- **A Claude Opus 5.6 agent** read all 48, checked the sources that matter most,
  and wrote a synthesis, which this document replaces. The claims its
  recommendations rest on were then checked a second time, and held. ✓ means the
  source was opened and says what's claimed. Anything else is as a report gave
  it.
- **A test with 36 agents** compared twelve versions of the description. The
  scripts, descriptions and answers are in [spikes/](spikes/README.md).

The slices were chosen, not sampled, so counts show what exists, not how common
it is.

## The test

Each agent read all six charts in one version, and answered 65 questions from the
descriptions alone. Three agents read each version. The mix of questions roughly
follows the [979 that blind and low-vision people asked about
charts](#what-readers-ask), with 14 that compare lines or lanes. The true answers
come from the raw tables.

| Version | What differs from the draft | Right | Wrong | Can't tell |
|---|---|---:|---:|---:|
| `draft` | | 76% | 12% | 12% |
| `change` | "up 23% from first to last", share of time, states earlier in flame charts | 75% | 13% | 12% |
| `compare` | One sentence with each line's average, highest first | 81% | 10% | 9% |
| `order` | Lines sorted by average, each starting with it | 79% | 10% | 11% |
| `calendar` | Averages for each month, or each week if there are fewer than three months; the last state | 82% | 11% | 7% |
| `all` | Whole weeks with no dates, `change`, `compare`, the last state, in full words | 81% | 11% | 8% |
| `weeks` | Five parts at whole weeks, without saying when they start | 71% | 16% | 13% |
| `dated` | The same, with the start of each part | 80% | 10% | 10% |
| `final` | `dated`, `order`, the last state, states earlier in flame charts, in full words | 82% | 9% | 9% |
| `rounded` | `final`, with averages to three digits | 82% | 9% | 9% |
| `months` | `rounded`, cut as in `calendar` | 86% | 8% | 7% |
| **`steps`** | `rounded`, cut at about four calendar steps: what's recommended | **84%** | **5%** | **11%** |

**Small differences mean nothing here.** With three agents of one model, a few
points can be chance. One timeline question was right for one of three agents in
`draft` and all three in `dated`, though its text was the same in both. 48 of the
65 questions got the same marks in every version, so what counts is which of the
other 17 changed, and why. [The script](spikes/README.md) lists them all.

**What no version could answer:**

- **A value, or a lane's state, at one time.** The sheet asked for a best
  estimate, so agents gave the part's average, and were often far off: about
  13,000 web users on a Saturday that had 10,653, and 130 crossings in a rush
  hour that had 665.
- **How many values pass a limit,** such as days with more than 14,000 users.
- **Whether two lines ever cross.** Mobile was above web on some days. Of 36
  agents, 31 couldn't tell and five said no.

A description can't hold every value, so these need the data itself.

**What the test can't show:**

- **Agents aren't blind readers.** They can read a line again as often as they
  like, and forget nothing. Anything about speech, memory or patience has to come
  from studies.
- **Six versions were added after the first six had been scored:** `weeks`,
  `dated` and `final`, then `rounded`, `months` and `steps`. All answered the same
  questions, so the last scores are partly fitted to them.
- **Some questions suit the calendar.** Nine of the 65 ask about named months or
  weeks, such as the average in October. People do ask such things: in Chart
  questions, they ask by day, month and season of a chart whose points are weeks.

## Studies used

| Short name | People | Reports |
|---|---|---|
| [Four levels](https://vis.csail.mit.edu/pubs/vis-text-model/) ✓ | 120: 30 blind, 90 sighted | 13, 46, 47 |
| [Chart questions](https://pages.cs.wisc.edu/~yeaseulkim/assets/papers/2023_qna.pdf) ✓ | 24: 21 blind, 3 low vision | none: found while checking 17 and 18 |
| [Without visuals](https://arxiv.org/html/2108.03657) ✓ | 22: 21 blind, 1 low vision | 14, 46, 47 |
| [COVID data](https://shape.stanford.edu/research/DataAccessibility/COVIDHighlights/siu2021dataCovid-2.pdf) ✓ | 127 surveyed, blind or visually impaired | 21 |
| [Online charts](https://wildlab.cs.washington.edu/Publications_files/Sharif_ASSETS2021.pdf) ✓ | 9 interviewed, 36 tested, all screen reader users; 36 others | 15 |
| [VoxLens](https://wildlab.cs.washington.edu/Publications_files/Sharif_CHI2022.pdf) ✓ | 21 screen reader users | 15, 46 |
| [VoxLens follow-up](https://athersharif.me/documents/w4a-2023-voxlens-drilled-down.pdf) ✓ | 12 and 7 screen reader users | 15 |
| [Customization](https://vis.csail.mit.edu/pubs/customization.pdf) ✓ | 13: at least 10 blind | 13, 16, 46 |
| [Rich experiences](https://arxiv.org/html/2205.04917) ✓ | 13: 11 blind or nearly, 2 low vision | 13, 16, 46, 47 |
| [iGraph-Lite](https://ndownloader.figshare.com/files/47518775) ✓ | 20: 10 blind | 17 |
| [Bars by ear](https://inria.hal.science/hal-02544557v1/file/486811_1_En_16_Chapter.pdf) ✓ | 40: 20 visually impaired, 20 sighted | 20 |
| [UpSet text](https://arxiv.org/html/2503.17517) ✓ | 11, all blind | 13, 14 |
| [Web audit](https://accessiblegraphs.github.io/Papers/TheAccessibilityOfDataVisualizationsOnTheWebForScreenReaderUsers.pdf) ✓ | 12 in the follow-up, screen reader users | 21 |
| [Infosonics](https://muttler.net/research/papers/CHI2022Infosonics.pdf) ✓ | 18: 14 totally blind | 21 |
| [German survey](https://www.barrierefreies-webdesign.de/knowhow/textalternative/pdf/Gestaltung-von-Alternativtexten-Kitza.pdf) ✓ | 193, all blind | 08 |

## Trend words

**Keep them out, and don't add a percentage.**

Of the eleven studies that touch on trends:

- **Nine found that people want to know the trend:** Four levels, Chart
  questions, Without visuals, COVID data, Online charts, VoxLens follow-up,
  Customization, Rich experiences and Web audit. In Without visuals, 14 of 22
  people stressed it.
- **Three say something about words.** Without visuals quotes people who suggest
  phrases such as "overall increasing", but its authors call the data beside them
  "essential". iGraph-Lite's blind readers preferred "up" and "down" to
  "increasing" and "decreasing". Infosonics notes that "erratic" is open to
  interpretation.
- **None compares words with numbers** for the same trend.

**In the test, numbers were enough.** All seven questions about trends were right
in every version, for every agent, the draft included. So the test couldn't show
a gain from "up 23% from first to last" (`change`). A listener has to remember
numbers where an agent doesn't, so a percentage might still help people.

**Guidelines lean the other way.** Of 23 that take a position, 19 ask for or
allow trends in words, such as the
[W3C](https://www.w3.org/WAI/tutorials/images/complex/) ✓, GOV.UK and the BBC
[01–03, 05–09, 11, 12, 25]. Four lean to facts:
[Apple](https://developer.apple.com/design/human-interface-guidelines/charts) ✓
("rapidly, gradually, and almost" are your interpretation, so "use actual
values"), [BrailleR](https://journal.r-project.org/articles/RJ-2013-007/) ✓ ("as
fact, without forming an opinion"), BANA [04] and JCQ [03]. Nearly all of them
assume that a person is writing. We'd need rules, and none of the rules we found
in real tools works on our example:

| Rule | On our data |
|---|---|
| First value against last ([Highcharts demo](https://raw.githubusercontent.com/highcharts/highcharts/master/samples/highcharts/accessibility/accessible-sparklines/demo.js) ✓) | Wrong: says web "decreased", when its monthly averages rise by 8% |
| At least 65% of steps go up ([MatplotAlt](https://raw.githubusercontent.com/make4all/matplotalt/main/matplotalt/trend_helpers.py) ✓) | Silent: says nothing about mobile, up 19%, as only 55% of its steps go up |
| A fitted line, above a confidence the author sets ([Tableau Data Stories](https://help.tableau.com/current/pro/desktop/en-us/data_stories_analytics.htm) ✓) | Needs a person to choose |

**What the 19 of 30 objected to.** The RFC cites Four levels, where 19 of 30
blind readers said a description shouldn't hold the author's interpretation. They
meant "subjective interpretations, contextual information, or editorializing",
the study's fourth level. Trend words are its third, which blind readers ranked
about as useful as statistics, the second. So the study is a reason to leave
opinions out, not trend words. The reason to leave those out is that fixed rules
get them wrong, as the RFC also says.

## Comparing lines

**Start each line with its average, and sort them by it, highest first.**

- **Comparing by ear is hard.** Even with VoxLens, 25 of the 48 questions that
  people didn't get right compared points.
- **In the test, each line's average helped with two questions,** both on the
  chart with ten lines. How many times as long are one line's runs as another's?
  No version without the averages got that reliably right, and all seven with them
  did. Which line has the third longest runs? `draft` never got it right, and those
  seven always did, but so did `dated`, from its parts alone. The rows there are
  spread unevenly, so the average of five averages isn't the line's average, and a
  listener can't work it out.
- **One person asked for the order:** "I would like to get an order of the lowest
  to the highest, so I can maybe organize this in my head" (VoxLens follow-up).
  The
  [W3C's example](https://www.w3.org/WAI/tutorials/images/examples/long-description/) ✓
  starts with which site has the most visitors. No version sorted the lines
  without giving their averages too, so the test can't say what sorting adds.

**Sorting does as well as a sentence,** such as "Averages over the whole time,
highest first: web 12,635, mobile 9,191, …", and is shorter with many lines: 2,575
characters against 2,905 for ten. Its cost is that the lines are no longer in the
legend's order.

**Leave out crossings.** One
[blind presenter](https://www.applevis.com/forum/mac/presenting-scientific-paper-keynote-voiceover) ✓
wants to know where curves cross, if that's the figure's point. But web and mobile
cross six times, all around weekends, so a rule would report all six or need a
threshold.

## Averages over parts

**Cut at the calendar step that gives about four parts, and say what each part
covers.**

**Equal parts can reverse a small change,** which answers the RFC's question. The
change from the first part to the last, in our example:

| | Equal parts, 18 days each | Five parts at whole weeks | Months | Weekdays only | Weekends only |
|---|---:|---:|---:|---:|---:|
| desktop | **−2%** | +1% | −0.4% | +2% | +2% |
| mobile | +23% | +21% | +19% | +20% | +25% |
| tablet | +10% | +7% | +8% | +5% | +13% |
| web | +8% | +11% | +8% | +10% | +16% |

Desktop's last part has more weekend days than its first, and that hides its small
rise. No agent was misled: all called desktop "about the same", which is fair for
2%. Months don't show the rise either. They come closer, as each has four or five
weekends, but the reason to change is that a reader knows which days they cover.
Seasons can mislead in the same way over a year, as
[NIST](https://www.itl.nist.gov/div898/handbook/pmc/section4/pmc443.htm) ✓ says,
and none of these cuts fixes that.

No study or tool in the reports averages over parts like these, so the test is the
only evidence on how to cut them. Three versions differ in nothing else:

| | Five parts at whole weeks, with the start of each (`rounded`) | Months, or weeks if there are fewer than three months (`months`) | About four calendar steps (`steps`) |
|---|---:|---:|---:|
| Right, wrong, can't tell | 82%, 9%, 9% | 86%, 8%, 7% | 84%, 5%, 11% |
| The same, for seven questions about averages in named months or weeks | 76%, 24%, 0% | 100%, 0%, 0% | 86%, 0%, 14% |
| Numbers for each line: 3 months, 2 months | 5, 5 | 3, 10 | 3, 2 |
| Seconds to say: `users`, 3 months | 105 | 90 | 90 |
| `bridge`, 2 months | 76 | 97 | 59 |
| `pipelines`, 2 months | 105 | 145 | 79 |
| `runs`, 2 months | 284 | 368 | 228 |

- **`months` scores highest** because its weekly averages answer questions about a
  week. But two months take ten numbers for each line, which makes the ten lines
  of `runs` last six minutes.
- **`steps` is wrong least often,** but the lead rests on a few questions. It has 10
  wrong answers of 195, against 17 for `rounded` and 15 for `months`. Most of the
  difference from `rounded` is two questions: the change from March to April, and
  the average of one week. Agents with `steps` said they couldn't tell the second,
  where most with `rounded` gave a wrong number.
- **Parts need names or dates.** Whole weeks with neither (`weeks`) did worst of
  all: agents couldn't say which days an average covered.

So the rule borrows from `render`'s time axis, which already picks such steps
for its labels: 1 to 30 seconds or minutes, 1 to 12 hours, one or two days, a
week, 1 to 6 months, and whole years. Take the one whose number of parts is
closest to four by ratio, so that eight is as far off as two. Ninety days get
months, a month gets weeks, and a week gets parts of two days. Parts of one
month are named, and others are listed by when they start: "The parts of that
time start on July 1, July 7, July 14, July 21 and July 28."

**What it costs:**

- **Between two and about nine parts,** not always five. Two months give two
  numbers, which show a change but not a shape. The lowest and highest still say
  where the extremes are.
- **Only months were tested.** The line charts in the test cover two or three
  months, so weeks, days and hours are untested.
- **Parts shorter than the others can mislead.** In `months`, the last calendar week
  of the pipelines chart is one day, and all three agents named the wrong pipeline
  as the one that changed most. With `steps`, the last part of our sensor chart is
  11 hours. Joining an end part shorter than half a step to the one beside it would
  fix those, but wasn't tested. It wouldn't fix the July chart above, whose last
  part is four weekdays, or two-day parts, of which only some fall on a weekend.
- **Number axes keep five equal parts** for now. They could use their round steps in
  the same way, but no chart in the test has one.

**Keep the lowest and highest.** They're the best-supported facts in the draft:
19% of the questions about data in Chart questions asked for one, the most common
kind. All ten in the test were right in every version.

**Write averages to three digits.** Four digits give mixes such as "93.51, 77.84
and 108", and three are never off by more than 0.5%. Agents did as well with them
(`rounded` against `final`), and that example takes eight seconds less to say. In a
[study of risk estimates](https://pmc.ncbi.nlm.nih.gov/articles/PMC3222170/) ✓
(3,422 people reading on screen), whole numbers were remembered best. Keep the
lowest and highest exact, as those are real values.

## Listing or summarizing

**Keep listing up to ten values. Lower the limit for a whole chart from 100 to
40.**

| List up to | Source | Reason given |
|---|---|---|
| 6 | Bars by ear ✓ | At 6, people could answer from memory after one pass; at 15 they went back and forth |
| 10 | [BrailleR](https://ajrgodfrey.github.io/BrailleR/reference/VI.html) ✓; [ECharts](https://raw.githubusercontent.com/apache/echarts/master/src/visual/aria.ts) ✓, 10 series and 10 values; Smarter Balanced [03] | None |
| 200, 1,000 | Highcharts [22], MAIDR's table [27] | Size |

Other tools list up to between 3 and 20, and give no reason either [17, 23, 24,
27, 28, 35, 48].

- **Ten is close to where listing starts to take longer.** A listed bar takes
  about 2.4 seconds to say, and a summarized series about 20, so they meet at
  eight or nine.
- **Nothing supports 100.** A hundred bars would take about four minutes to hear,
  and a hundred timeline spans nearly seven. Forty take about a minute and a
  half, and under three.
- **It rarely matters.** Of our 24 charts, 40 changes one: a column chart goes
  from 2,441 characters to 1,877 in the recommended wording. The longest
  description, of ten lines, has nothing listed, and takes nearly four minutes.
- **Keep the data's order.**
  [W3C's G92](https://www.w3.org/WAI/WCAG21/Techniques/general/G92) ✓ lists bars
  from high to low, but because that chart is there to show leaders, which a rule
  can't know. Instead, when more than five values are listed, also give the
  lowest and highest: "Lowest 12 milliseconds for /health, highest 842 for
  /search." This is a judgment, and wasn't tested.

## Order, length and layout

**Keep the structure first, and a line for each series.**

- **First, the kind of chart.** Half of those in Without visuals (11 of 22)
  wanted it at the start, and 61% of the German survey wanted it at all.
- **What comes late gets missed.** In Customization, one person said of the end
  of a long text, "I didn't hear those averages before".
- **End every line with a period,** as the draft does.
  [Accessible descriptions](https://www.w3.org/TR/accname-1.2/) ✓ are flat
  strings, so an SVG's `<desc>` loses its lines, and
  [GitHub CLI's guide](https://github.com/cli/cli/blob/trunk/docs/primer/foundations/README.md) ✓
  says that punctuation makes a screen reader pause.

## Numbers, dates and lengths of time

**Write units and months in full.** This is what eSpeak NG 1.52, the kind of
voice that the NVDA screen reader comes with, makes of the draft. Its phonemes
were read, not listened to:

| Written | It says | |
|---|---|---|
| `12,112` | twelve thousand one hundred twelve | Right |
| `842 ms` | eight hundred forty-two M S | Wrong |
| `12 min 41 s` | twelve min forty-one ess | Wrong |
| `4 d 8 h` | four dee eight aitch | Wrong |
| `Nov 7` | nov seven | Poor |
| `14:30` | fourteen thirty | Right |
| `p95_ms`, `#482` | pee ninety-five M S, hash 482 | Names, so leave them |

- **Full words should be safer in any voice,** but only eSpeak NG was checked, not
  JAWS, VoiceOver or Narrator. Apple ✓ says "60 minutes" is clearer than "60m", and
  Vega ✓ writes months in full "to improve screen reader experience".
- **They take longer:** 3% for the draft of the example above, and between 8% and
  23% for charts of durations.
- **Keep the commas.**
  [Highcharts](https://raw.githubusercontent.com/highcharts/highcharts/master/ts/Accessibility/Options/LangDefaults.ts) ✓
  says many screen readers read `11 700` as two numbers.

## Timelines

**Keep each state's count, total and longest span, and add the last state:**
"Last: on, from January 11 09:00, still going."

- **No study with blind readers covers timelines of states.** Tools agree with
  the draft: [Home Assistant](https://www.home-assistant.io/integrations/history_stats/) ✓
  offers time, ratio and count for a state, and incident tools give the count,
  the total and the longest outage [36].
- **The last state is a judgment that the test supports.** No agent could say
  what state a light was in at the end from the six versions without it, and every
  agent could from the six with it. For a sensor that switches between two
  states, some worked it out from the counts.
- **A share of time isn't needed.** Glucose reports use one [38], and it would
  compare lanes at once. But agents worked it out from the totals every time, and
  it would take longer to hear.

## Flame charts

**Keep the path of longest spans, and move the spans in each state up,** to
straight after the first span.

- **The path is an established idea.**
  [Chrome](https://developer.chrome.com/docs/devtools/performance/reference) ✓
  has a "heaviest stack" table, and
  [Honeycomb](https://docs.honeycomb.io/investigate/analyze/explore-traces.md) ✓
  names the longest span at each depth.
- **Call it "longest", never "critical".**
  [Jaeger](https://raw.githubusercontent.com/jaegertracing/jaeger-ui/main/packages/jaeger-ui/src/components/TracePage/CriticalPath/index.ts) ✓
  follows the child that finishes last, which is a different path.
- **States come last in the draft,** after about 40 seconds, where things get
  missed. "failed: release #482, Deploy, Staging, smoke tests." then comes near
  the start, without the program knowing what "failed" means. This is a judgment:
  agents got every question about failures right either way.

## What the draft leaves out

**Add no more facts than those above.** Two that people asked for are out of
reach, at least for now:

- **Units and definitions.** 22% of all the questions in Chart questions were
  about context. Give the unit where the program knows it. It can't know the rest.
- **The full data.** People overwhelmingly preferred tables in Without visuals, and
  the W3C's example ✓ has one. Whoever ran the command has the data, but someone
  sent a file doesn't. Offering it with Markdown files and web pages is an idea for
  later.

Keep colors, advice and reasons out, as the draft does. Four levels and Apple
agree.

## What readers ask

Chart questions ✓ is the best source. People asked 979 questions, 715 of them
about the data, 131 of those about a line chart. The rest were about context
(219), reading the chart (91), or the description or table itself (55), with some
counted twice.

| Kind | All, of 715 | Line chart, of 131 | Does the recommended text answer it? |
|---|---:|---:|---|
| Lowest or highest | 139 (19%) | 25 (19%) | Yes |
| Value at a point | 137 (19%) | 19 (15%) | Only if listed |
| Average, count or change for a period or group | 131 (18%) | 34 (26%) | Partly |
| Which points meet a condition | 60 (8%) | 4 (3%) | No |
| Lowest or highest in a period or group | 59 (8%) | 6 (5%) | No |
| Average, count or change overall | 58 (8%) | 14 (11%) | Yes |
| Trend or relationship | 53 (7%) | 14 (11%) | Yes |
| Largest or smallest worked-out value, such as a change | 31 (4%) | 11 (8%) | Partly |
| Clusters, range, oddities, order | 28 (4%) | | Partly |

A few rare mixtures are left out. Trend is undercounted, as people had already
been given text that stated it. There's no such study for timelines or flame
charts, so the test's questions about those were made up.

## Claims to be careful with

Some of the reports' claims failed a check, or mean less than they seem to:

- **SumTime's readers preferred endpoints to averages [29].** No.
  [The paper](https://static.aminer.org/pdf/PDF/000/473/301/generating_english_summaries_of_time_series_data_using_the_gricean.pdf) ✓
  compares two ways to fit straight lines, by what forecasters write. It never
  mentions averages, and had no reader test.
- **Readers hid summaries while navigating [16].** This isn't in Customization.
  That averages were missed when placed late is there, from one person.
- **Several reports count Four levels' 19 of 30 against trend words.** It's
  [about opinion](#trend-words).
- **VoxLens raised correct answers from 34% to 75% [15].** True, but it's no
  evidence about summaries: questions and answers made up 72% of its use, and
  summaries 22%. The comparison group was from an earlier study.

## Gaps

- **Blind readers and timelines, flame charts or traces.** No study at all.
- **Words against numbers** for the same trend, with any readers.
- **Averages over parts,** in any number, with any readers.
- **Short against long** descriptions, by what people understood.
- **JAWS, VoiceOver and Narrator** on our units, dates and names.
- **Charts described in a terminal.** One study covers command lines [31].
- **Braille displays,** where full words cost more room than they do in speech.
