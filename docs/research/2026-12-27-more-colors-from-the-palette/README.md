# Research: more colors from the terminal's palette

Lines take six hues from the terminal's palette. A chart that needs a seventh
switches to Tableau 10, which changes the first six too. The
[terminal queries RFC](../../rfc/2026-12-19-terminal-queries/README.md#later)
planned to derive more colors from the palette if six proved too few. This
looks at how: what others do, which libraries could help, and how seven ways
of adding colors compare with today's switch on 1,327 real themes. Ten colors is
the most a chart needs now, since lines, bars per category and pie slices are
capped there. Done on 2026-12-27 and 28, on `render` at 1b3d281.

## Summary

- **Recommended: a hybrid, which starts with colors that suit the theme and
  widens its search when those run short.** It keeps the theme's own colors. The
  first ones it adds are new hues, at or near the lightness and chroma
  (vividness) of the theme's hues on either side. Once the next would be hard to
  tell from the rest, it picks from the theme's whole range of lightness and
  chroma instead. Below, the two halves are "matched" and "glasbey-like".
- **It reaches ten colors on 99% of themes,** and on 78% all ten come from
  matched, so they look like part of the theme. Adding a series doesn't change
  the earlier ones' colors, except on the few themes that run out.
- **It also stops most of today's switches to Tableau at six colors.** 19% of
  themes switch there now, because two of their hues are too close. Leaving out
  the second of the two, and adding a new one, cuts that to 1%.
- **Ten thin lines are still hard to follow on a muted theme.** Bars are easy,
  except on a few themes with mid-tone backgrounds. The closest pair in a chart
  is often two of the theme's own hues, which no approach changes.
- **Color-blind people will still find some colors too alike,** as they do with
  Tableau.
- **No library is worth adding.** None of those we found matches lightness and
  chroma hue by hue. Our own is about 260 lines and 33 KB, and takes 0.08 ms on
  Nord.
- **The theme's bright colors aren't enough:** half of the themes run out
  before ten.
- **A state's color can be split into two shades** on at least 94% of themes.
  Whether three work depends on the color. See
  [below](#shades-of-one-states-color).

On 2026-12-28 we decided to build the hybrid, and to leave out a theme hue that
clashes with an earlier one instead of switching the whole chart to Tableau.

Three terms used below:

- **Distance** is how different two colors look, measured in OKLab, where black
  to white is 1. `render` treats two colors under 0.05 apart as too close.
- **Contrast** is against the terminal's background. `render` wants at least
  3:1.
- A theme **falls back** when it can't supply all the colors a chart needs, so
  the whole chart uses Tableau 10.

## What others do

There are three ideas, and most tools use one of them.

**Spread hues evenly at one lightness and chroma.**
[ggplot2](https://github.com/r-lib/scales/blob/cfbd733/R/pal-hue.R) and
[seaborn's `husl`](https://github.com/mwaskom/seaborn/blob/b6a17ce/seaborn/palettes.py)
do this. It keeps one look, but every color moves when a series is added, and
it doesn't start from given colors.

**Vary the lightness of a few hues.**
[Tableau 20](https://github.com/vega/vega/blob/a23086c/packages/vega-scale/src/palettes.js)
pairs a dark and a light version of each hue.
[glasbey](https://github.com/lmcinnes/glasbey/tree/9275fed)'s block palettes
make several shades of each. [Leonardo](https://github.com/adobe/leonardo/tree/eb6481d)
makes shades that hit a given contrast with the background.

**Search for colors that are far apart.** Some add the farthest color one at a
time, and others adjust the whole set at once. Most can start from given
colors, which is what we need:

| Tool | Starts from given colors | Keeps to their look | Same result each time |
|---|---|---|---|
| [okpalette](https://crates.io/crates/okpalette/1.1.1) (Rust) | Yes | One lightness, chroma and hue range for all colors | Yes |
| [pastel](https://github.com/sharkdp/pastel/blob/01d4252/src/distinct.rs) (Rust) | Yes | No | No, unless you supply the random generator |
| [glasbey](https://github.com/lmcinnes/glasbey/tree/9275fed) (Python) | Yes, `extend_palette` | Works out one range for all from four or more colors | Yes |
| [qualpal](https://github.com/jolars/qualpal/tree/e0190b8) (C++) | Yes, `extend` | One range for all | Yes |
| [Colorgorical](https://github.com/connorgr/colorgorical/tree/9064965) (Python) | Yes | Hue and lightness limits | No |
| [distinctipy](https://github.com/alan-turing-institute/distinctipy/tree/2ad5703) (Python) | Yes, as colors to avoid | Only a `pastel_factor` | With a seed |
| [iWantHue](https://github.com/medialab/iwanthue/tree/b799a75) (JavaScript) | Not in its documented options | One range for all | With a seed |

None matches lightness and chroma hue by hue. That matters because a theme's
hues aren't all as light as each other: on 90% of themes, yellow is lighter than
blue.

**Terminal programs** mostly don't derive colors:

- [bottom](https://github.com/ClementTsang/bottom/blob/3b04192/src/options/config/style/themes/default.rs)
  lists eight bright and normal ANSI colors, then repeats them.
- [gping](https://github.com/orf/gping/blob/32c80e0/gping/src/colors.rs)
  counts up through the 256 indexed colors from 2.
- [btop](https://github.com/aristocratos/btop/blob/58d661e/src/btop_draw.cpp)
  colors by value, along gradients in its own themes, not by series.
- [Terminals that generate their 256 colors from the theme](https://gist.github.com/jake-stewart/0a8ea46159a7da2c808e5be2177e1783)
  mix the first 16. `render` could ask for some of those, but it's off by
  default in [Ghostty](https://github.com/ghostty-org/ghostty/blob/7141f98/src/config/Config.zig)
  and [kitty](https://github.com/kovidgoyal/kitty/blob/8c549e4/kitty/options/definition.py),
  and they come from the 16 colors we could ask for anyway. Not tried.

**On how different colors must be,** we found two useful sources.
[Petroff](https://arxiv.org/abs/2107.02270v3) sets a minimum distance that
falls as colors are added, from 20 at six colors to 16 at ten, in CAM02-UCS and
counting color blindness. We measured in OKLab, so our figures can't be
compared with those. [Stone, Szafir and Setlur](https://graphics.cs.wisc.edu/Papers/2014/SAS14/2014CIC_48_Stone_v3.pdf)
found that small marks need bigger differences than large ones, and that
differences in lightness hold up better than differences in hue. That fits
what we saw: thin lines are much harder to tell apart than bars. It's also a
point for glasbey-like, which varies lightness more.

## Approaches compared

All start from the theme's own hues, in today's order, without any that's too
close to an earlier one.

| Approach | What it adds |
|---|---|
| Bright | The theme's bright colors, where far enough from the rest |
| Shades | The theme's hues, 0.16 lighter or darker |
| Gaps | A hue in the middle of the widest gap, at its neighbors' lightness and chroma |
| Any sRGB | The farthest color there is, as pastel aims for |
| Glasbey-like | The farthest color within the theme's whole range of lightness and chroma |
| Matched | The farthest hue near its neighbors' lightness and chroma |
| Hybrid | Matched's colors until the next would be too close, then glasbey-like's |
| Tableau 10 | Today's switch: replaces all the colors |

At ten colors, over the 1,327 themes:

| Approach | Themes that fall back | Median distance | Distance 95% of themes beat | At least 0.06 | At least 0.08 | Median, green-blind | Median, red-blind | Could pass for red or green |
|---|---|---|---|---|---|---|---|---|
| Bright | 51% | 0.063 | 0.051 | 29% | 8% | 0.031 | 0.036 | 40% |
| Shades | 7% | 0.098 | 0.056 | 85% | 65% | 0.055 | 0.051 | 3% |
| Gaps | 45% | 0.065 | 0.051 | 37% | 14% | 0.019 | 0.027 | 4% |
| Any sRGB | 1% | 0.220 | 0.189 | 99% | 99% | 0.078 | 0.070 | 0% |
| Glasbey-like | 1% | 0.123 | 0.078 | 99% | 93% | 0.055 | 0.055 | 0% |
| Matched | 3% | 0.083 | 0.063 | 94% | 66% | 0.038 | 0.040 | 2% |
| **Hybrid** | **1%** | **0.083** | **0.071** | **99%** | **70%** | **0.038** | **0.040** | **2%** |
| Tableau 10 | – | 0.088 | 0.047 | 86% | 66% | 0.046 | 0.016 | – |

- **Distance** is from an added color to the nearest other color in the chart,
  taking the closest such pair on each theme. For Tableau, the added colors are
  its last four.
- **Themes that fall back** count as failing in the "at least" columns, and are
  left out of the others.
- **Green-blind and red-blind** columns simulate having no working green or
  red cones.
- **The last column** counts themes where an added color is within 25° of the
  hue of the theme's red or green, and within 0.12 of it.

**Bright and gaps fall back on about half of the themes, and the pictures rule
out shades and any sRGB.** We looked at eight well-known themes, which were
Nord, Dracula, Solarized Dark, Catppuccin Mocha and Latte, VS Code's dark and
light, and GitHub's light, and at a muted iTerm2 profile we test with. Each row
below has the theme's six hues, then up to eight more. "Today" is Tableau 10,
which replaces them all.

![The colors each approach gives on nine themes, as bars and as lines](./images/swatches.png)

- **Any sRGB** has the best numbers, but adds pure magenta, green, white or
  black, which look nothing like the theme.
- **Shades** turns yellow white on Nord and VS Code's dark theme, and nearly
  black on GitHub's light one.
- **Bright** adds neon colors to the muted iTerm2 profile, and grays to
  Solarized, whose bright slots hold other colors. Nord and Catppuccin
  Latte get none.
- **Gaps** looks the most like the theme, but adds nothing on Nord and only
  two colors on the muted iTerm2 profile.

## Why a hybrid

By eye, matched looks better. But glasbey-like's colors are farther apart, and it
runs out on fewer themes: 14 at ten colors, against 35. Each added color leaves
the earlier ones alone, so a chart can start with one and carry on with the
other.

| Colors | Approach | Fall back | Normal vision | Green-blind | Red-blind | Closest pair | Change in lightness |
|---|---|---|---|---|---|---|---|
| 7 | Matched | 2% | 0.101 | 0.056 | 0.075 | 0.081 | 0.001 |
| | Glasbey-like | 1% | 0.167 | 0.085 | 0.093 | 0.083 | 0.125 |
| | **Hybrid** | **1%** | **0.101** | **0.057** | **0.075** | **0.081** | **0.001** |
| | Tableau | – | 0.128 | 0.085 | 0.047 | 0.082 | – |
| 8 | Matched | 2% | 0.089 | 0.047 | 0.054 | 0.080 | 0.001 |
| | Glasbey-like | 1% | 0.146 | 0.070 | 0.071 | 0.083 | 0.119 |
| | **Hybrid** | **1%** | **0.090** | **0.047** | **0.053** | **0.080** | **0.001** |
| | Tableau | – | 0.128 | 0.085 | 0.016 | 0.082 | – |
| 10 | Matched | 3% | 0.083 | 0.038 | 0.040 | 0.078 | 0.060 |
| | Glasbey-like | 1% | 0.123 | 0.055 | 0.055 | 0.082 | 0.102 |
| | **Hybrid** | **1%** | **0.083** | **0.038** | **0.040** | **0.078** | **0.060** |
| | Tableau | – | 0.088 | 0.046 | 0.016 | 0.082 | – |

Every column after "Fall back" is a median, leaving out themes that fall back:

- **Normal vision, green-blind and red-blind** are distances for the added
  colors, as in the table above. For Tableau, those are the seventh color on.
- **Closest pair** is the distance between the closest two colors in the whole
  chart, the theme's own included, with normal vision.
- **Change in lightness** is how far an added color is from the lightness of
  the theme's hues on either side.

What that means:

- **Matched looks more like the theme.** It looked like part of it on all nine,
  and filled in hues the theme lacks, such as orange and purple. Glasbey-like
  stood out on four: bright pink and cyan on the muted iTerm2 profile, olive and
  mint on Nord, pale pink and cyan on VS Code's dark theme, and dark plum on its
  light one.
- **Matched is also closer than glasbey-like to a person's choice.** Base16
  themes have an orange, chosen by the author, that a terminal's 16 colors leave
  out. We added four colors to 200 of
  [those schemes](https://github.com/tinted-theming/schemes/tree/6f92e2d). The
  nearest one to the author's orange was a median of 0.059 away for matched,
  0.060 for the hybrid and 0.143 for glasbey-like. Tableau came as close, at
  0.061, but with ten colors to pick from.
- **The hybrid's gain is on the themes where matched does worst.** The medians
  hardly move, because most themes never leave matched. At ten colors, 95% of
  themes now beat 0.071 instead of 0.063, and 14 fall back instead of 35.
- **It could go past ten.** The hybrid reaches 16 colors on 98% of themes and 24
  on 93%. Matched reaches 12 on 92%, 14 on 55% and 16 on none.
- **Against Tableau,** for normal vision, the hybrid is about level at ten
  colors and behind at seven and eight. For someone red-blind it's ahead at
  every count, and for someone green-blind it's behind at every count.
- **Across the whole chart, no approach helps much.** The theme's own hues are
  already a median of 0.082 apart at their closest, and adding colors can't move
  them apart.
- **Next to each other in the legend,** at ten colors, there's little between
  them: a median of 0.095 for the hybrid, 0.104 for glasbey-like and 0.093 for
  Tableau.

Here are ten series on five themes. Kanagawa Dragon has two hues that clash, so
it starts from five. It's also the only one of the five where the hybrid leaves
matched, for its last two colors:

![Line and bar charts of ten series on five themes, with Tableau 10, glasbey-like and the hybrid](./images/charts.png)

We also drew nine of the hybrid's twelve worst themes. All still looked like the
theme. But The Great Road and Drooper have mid-tone backgrounds and very dark
hues, so the added colors are very dark too, and a chart's ten colors are hard
to tell apart even as bars. Tableau does better there.

### When to leave matched

The hybrid leaves matched when its next color would score under 0.07. The score
is the distance to the nearest color, lowered if color-blind people would find
the two hard to tell apart. We chose 0.07 by eye, from these. The distances are
for the added colors, at ten colors and with normal vision:

| Leave matched under | Themes with the same ten colors as matched | Median distance | Distance 95% of themes beat |
|---|---|---|---|
| 0.06 | 94% | 0.083 | 0.064 |
| **0.07** | **78%** | **0.083** | **0.071** |
| 0.08 | 66% | 0.085 | 0.078 |
| 0.10 | 5% | 0.108 | 0.078 |

All four fall back on 14 themes at ten colors. At 0.06 there's little gain over
matched. At 0.08, Everforest gets a vivid blue and cyan from the eighth color
on, where matched's own colors still looked fine.

We also tried having matched leave the theme's lightness sooner, by changing the
0.08 in step 4 [below](#how-they-work) to 0.12. The spikes call this "in
between". It gave fewer kinds of color: on VS Code's light theme it adds three
purples and pinks, where matched adds pink, blue, amber and violet.

### Color blindness

- **Tableau 10 does badly.** Its closest pair, of any two colors, is 0.007
  apart for someone green-blind and 0.016 for someone red-blind.
- **The theme's own hues do better, but not well,** at 0.029 and 0.038 on the
  median theme. With ten colors that becomes 0.028 and 0.032 for the hybrid,
  and 0.029 and 0.036 for glasbey-like.
- **All of these are under 0.05,** so color alone isn't enough for these
  viewers, whichever we choose.
- **For colors next to each other in the legend,** Tableau does best for
  someone green-blind: 0.084, against 0.062 for glasbey-like and 0.054 for the
  hybrid. For someone red-blind, there's little between them.

## How they work

Matched and glasbey-like both score a candidate by its distance to the nearest
color so far, counting red-green color blindness: the score is the smallest of
the plain distance and three times each color-blind one. For matched at ten
colors, that raises the green-blind median from 0.026 to 0.038 and the red-blind
one from 0.031 to 0.040. The cost is bigger changes in lightness: a tenth of the
added colors move by about 0.12 or more, up from 0.08.

1. Take the theme's hues in today's order, leaving out any closer than 0.05 to
   an earlier one. With fewer than three left, fall back. (A chart that needs
   only one or two could still use them. Our figures don't count that. It would
   save three themes at two colors.)
2. List candidates every 10° of hue:
   - **Matched:** one per hue, with lightness and chroma between those of the
     theme's nearest hues on either side.
   - **Glasbey-like:** every 0.03 of lightness, from 0.05 darker than the
     theme's darkest hue to 0.05 lighter than its lightest, at four levels of
     chroma across the theme's range.
3. Drop candidates under 3:1 contrast, or within 25° of the theme's red or
   green, which mean bad and good. Drop any that sRGB can't show at near the
   intended chroma: matched needs 75% of it, and glasbey-like 90%.
4. Take the one with the best score. If matched's best is under 0.08, it also
   tries candidates 0.06 lighter and darker, then 0.12, up to 0.05 past the
   theme's own lightest and darkest. Matched also keeps the hues it adds 25°
   apart.
5. Repeat. The hybrid uses matched until its best score is under 0.07 or it has
   none left, and glasbey-like from there on. Whatever the score, a color's plain
   distance from every color so far must be at least 0.05. If none has that, the
   theme has run out, so fall back.

Nothing is random, so a palette always gives the same colors. The rule in step
3 almost always works, but a hue can shift when it's fitted into sRGB, and
nearly gray reds and greens are ignored.

How many of the 1,327 themes fall back, by how many colors a chart needs:

| Colors | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|
| Today | 7 | 20 | 124 | 212 | 248 | all | all | all | all |
| Matched | 8 | 8 | 9 | 10 | 14 | 21 | 22 | 28 | 35 |
| Glasbey-like | 8 | 8 | 8 | 9 | 9 | 11 | 13 | 13 | 14 |
| **Hybrid** | **8** | **8** | **8** | **9** | **9** | **11** | **13** | **13** | **14** |

Eight of the hybrid's 14 have only one or two distinct hues, such as HaX0R Gr33N.
The other six run out while it adds colors.

**States** could use the added colors too. Timelines and flame charts switch
to Tableau past four states that are neither good nor bad.

**One bug to fix with it.** When a normal color is under 3:1, `render` takes
the bright one, even where that's an unrelated color. On 5 themes this makes two
hues clash. It's in [bugs.md](../../bugs.md#rare-or-minor).

## Cost

Adding four colors to Nord, in a release build on an M1 Max:

| | Time | Added to a small program | Other crates | License |
|---|---|---|---|---|
| Hybrid, our own | 0.08 ms | 33 KB | 0 | – |
| okpalette 1.1.1 | 3.6 ms, or 2.9 ms kept to the theme's range | 100 KB | 31 | MIT |
| pastel 0.12.0 | 86–100 ms | 17 KB | 34 | MIT or Apache-2.0 |

- **It takes longer when it leaves matched,** which it doesn't on Nord until the
  thirteenth color: 0.8 ms for fourteen. Over all the themes, reaching ten
  colors takes 0.14 ms on average and 1.7 ms at most.
- **`render` is 5.8 MB** and already has the color math our version needs, so
  it would grow by less than 33 KB.
- **okpalette could do much of what glasbey-like does.** It can keep to the
  theme's range and to 3:1, but we found no way to keep it clear of a theme's
  own red and green. It's also very new: first published in August 2026, with
  82 downloads on 2026-12-28. We only looked at its colors on Nord.

## Shades of one state's color

States that mean the same share a color: `failed` and `timeout` are both red,
and `cancelled` and `skipped` both gray. In a bar chart of CI runs by result,
they look the same. Could they be shades of it?

**Two shades work. Whether three do depends on the color:** a third red fails
on half of the dark themes. We kept the hue and moved the lightness by at least
0.12, keeping each shade clear of the colors for other states. Themes where
that works:

| | Two, dark | Two, light | Three, dark | Three, light |
|---|---|---|---|---|
| Bad (red) | 94% | 99% | 50% | 93% |
| Good (green) | 100% | 99% | 94% | 88% |
| Off (gray) | 98% | 99% | 74% | 80% |

- **For files,** `--theme dark` and `light` both have room for two of each.
  For three, dark has room only in green.
- **Two still read as the state** on the ten themes we drew, two of them for
  files. The exception is Dracula, which has no room for a second red. On dark
  themes a third red turns pink.
- **On dark files, the second red is close to Tableau's pink,** so it can't be
  used in a chart that also has that color.
- **Color-blind viewers should be able to tell a state's two shades apart,**
  since they differ in lightness. But a shade of red can come closer to a shade
  of green: for someone green-blind, the median closest pair drops from 0.066
  to 0.047, just under our limit.

This uses a different rule from the one for series, which spreads hues. It
could share the same color math.

## Limits

- **The themes** are the Ghostty files in
  [iTerm2-Color-Schemes](https://github.com/mbadolato/iTerm2-Color-Schemes/tree/7694793)
  with duplicates left out: 959 dark and 368 light. It counts every theme
  once, however many people use it. Each theme's colors, which the pictures
  here show, belong to its author.
- **Nobody but us judged the pictures,** and none was seen in a terminal. The
  charts were drawn by `render` with Tableau, then recolored.
- **Matched and the hybrid were tuned on these same themes,** by numbers and by
  eye. The others weren't, so the comparison may favor them.
- **Color blindness** was simulated with Machado, Oliveira and Fernandes's
  2009 model at full strength, which is the rarer kind. Partial color
  blindness is more common and less severe.

## Running the spikes

They're in [spikes/](./spikes/), and ran on the dev shell's Node 24.22.3
and Rust. Clone the themes first, to where [themes.ts](./spikes/themes.ts) looks:

```sh
git clone https://github.com/mbadolato/iTerm2-Color-Schemes /tmp/palette-research/themes
git -C /tmp/palette-research/themes checkout 76947939522a9f595f907b032e9afc0f9ccdd3d1
```

| Spike | What it does |
|---|---|
| [approaches.ts](./spikes/approaches.ts) | The approaches, and shades of a state. The hybrid is `hybrid`, matched is `match`, and glasbey-like is `optimizer` |
| [baseline.ts](./spikes/baseline.ts) | Today's figures |
| [measure.ts](./spikes/measure.ts) | The comparison |
| [authors.ts](./spikes/authors.ts) | The check against base16's oranges |
| [bright-slots.ts](./spikes/bright-slots.ts) | Unrelated bright colors |
| [shades-of-states.ts](./spikes/shades-of-states.ts) | Shades of red, green and gray |
| [swatches.ts](./spikes/swatches.ts), [charts.ts](./spikes/charts.ts) | Pictures |
| [timing/](./spikes/timing/) | The Rust version, timed, with okpalette and pastel |
| [themes-for-rust.ts](./spikes/themes-for-rust.ts) | Checks the Rust version against the TypeScript |

The Rust version of the hybrid gives the same colors as the TypeScript on 1,322
of the themes. The other five are nearly gray, and there it adds nothing.
