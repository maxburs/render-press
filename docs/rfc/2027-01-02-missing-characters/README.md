# RFC: Emoji, Japanese, Arabic and other characters Inter lacks

**Status:** proposed, 2027-01-02.

`render` draws text in Inter, which is built in and has Latin, Greek and
Cyrillic letters. A character Inter lacks is drawn as an empty box, with no
warning, so `東京都` and `大阪府` look the same.

This RFC proposes building in more fonts, so that emoji and 23 more scripts are
drawn, and a PNG is the same on every computer.

| Today | Proposed |
|---|---|
| ![Bar chart whose labels are rows of identical boxes](../../research/2027-01-02-missing-characters/pictures/before.png) | ![The same chart with every label readable](../../research/2027-01-02-missing-characters/pictures/after.png) |

**Why not use the computer's fonts?** macOS's Chinese font is in a format that
our drawing library can't read, and containers, CI and servers often have no
fonts at all.

**What it costs:** the program grows from 6.3 to 14.0 MB, and its download from
2.8 to 6.4 MB. Charts that only need Inter take as long as today, and the others
tried took at most 4 ms longer.

It was tried in `render` itself. The
[research](../../research/2027-01-02-missing-characters/README.md) has the
measurements.

Accepting this RFC means:

1. **Fonts for emoji, symbols and 23 more scripts are built in,** always.
   `render` never looks at the computer's fonts.
2. **Emoji are in color,** from Twemoji, in a font we build from its pictures.
   They're under CC-BY 4.0, which [asks for credit](#licenses).
3. **A character no font has is drawn as a box with its code in it,** and a
   warning names it.
4. **Labels are never cut inside a character,** such as a flag or a letter and
   its accent.
5. **SVG files and web pages still use the reader's fonts,** but each label's
   room is worked out from the new fonts.
6. **`render --licenses` prints the fonts' licenses,** and a PNG with a Twemoji
   in it has a credit in its metadata.
7. **It's one [pull request](#the-pull-request).**

## What we want

- **Labels can be read,** whatever language a table is in. Of the 11,823 city
  names in OpenStreetMap, 46% have a character that Inter lacks. Of 356 popular
  GitHub repositories, 5% have a workflow with an emoji in its name, and 1.4%
  have one with a Chinese name.
- **The same table draws the same chart everywhere.** A chart made in CI should
  look like the one on the author's laptop, and our picture tests depend on it.
- **It works with no setup,** including in a container with no fonts.
- **Nothing is missing without a warning.**
- **Charts stay fast.**

## What other tools do

| | Where other characters come from | If no font has one |
|---|---|---|
| [MuPDF](https://github.com/ArtifexSoftware/mupdf/blob/master/include/mupdf/fitz/config.h) | Built in: Droid Sans Fallback, Noto and an emoji font | Not checked |
| [WezTerm](https://wezterm.org/config/fonts.html) | The computer's fonts, with emoji built in | A placeholder |
| [Firefox](https://github.com/mozilla-firefox/firefox/blob/main/browser/fonts/moz.build) | The computer's fonts, with Twemoji built in on Windows and Linux | A box with [the character's code](https://support.mozilla.org/en-US/questions/1408845) |
| [Typst](https://github.com/typst/typst-assets/blob/main/src/lib.rs) | The computer's fonts, with 17 for Latin and math built in | A box |
| [matplotlib](https://matplotlib.org/3.6.3/users/explain/fonts.html) | Fonts the user lists | A box and a warning |
| [Puppeteer](https://github.com/puppeteer/puppeteer/blob/main/docker/Dockerfile) and [Grafana](https://github.com/grafana/grafana-image-renderer/pull/75), in Docker | Fonts installed in the image. Grafana added one after a report of [Chinese as boxes](https://github.com/grafana/grafana-image-renderer/issues/78) | A box |

We do what MuPDF does. It's the closest to `render`: it turns documents into
images, on any computer. Terminals and browsers run on desktops, which have
fonts.

## The fonts

| Font | For | Size | In the download |
|---|---|---:|---:|
| Twemoji 17, built by us | Emoji, in color | 1.8 MB | 0.9 MB |
| Droid Sans Fallback | Chinese, Japanese and Korean | 3.6 MB | 1.7 MB |
| Noto Sans, for 20 scripts | One font for each script | 1.9 MB | 0.8 MB |
| Noto Sans Symbols, and part of Symbols 2 | Symbols, such as `✘`, `❯` and `⠋` | 0.2 MB | 0.1 MB |

**Which scripts:** every script of a language that Unicode's
[CLDR](https://cldr.unicode.org/index/cldr-spec/coverage-levels) covers at its
highest level. Besides Latin, Greek, Cyrillic, Chinese, Japanese and Korean,
those are Arabic, Armenian, Bengali, Cherokee, Devanagari, Ethiopic, Georgian,
Gujarati, Gurmukhi, Hebrew, Kannada, Khmer, Lao, Malayalam, Myanmar, Oriya,
Sinhala, Tamil, Telugu and Thai. CLDR is a rule that someone else keeps up to
date, and it saves arguing about each script. Adding another takes a font and a
line in a table.

**One font is picked for each character** as a reader sees it, so a flag, or a
letter with its accent, counts as one. It's the first of these that has it:
Inter, the script's font, Twemoji, Droid Sans Fallback, Symbols, Symbols 2. So
what Inter has looks as it does today, with three exceptions:

- `⬜`, and characters followed by Unicode's mark for an emoji, as `⚠️` is and
  `⚠` isn't, try Inter last;
- characters followed by its mark for plain text try Twemoji last;
- digits, `#` and `*` only use Twemoji in keycaps, such as 1️⃣, as its glyphs
  for them alone are blank.

A font has a character if it can draw it, however it's written. macOS writes the
`한` in a file name as three letters, which the font draws as one.

**They're kept whole in the program, not compressed.** A chart opens only the
ones it needs. Unpacking one would take 2 to 14 ms in each chart that uses it,
and only save disk space, as downloads are compressed anyway.

### Emoji

They're in color because that's often what they say. In one color, 🟢 and 🔴 are
both circles, with different hatching.

Twemoji's flat shapes suit our drawing library, resvg. It draws some of the
emoji in Google's Noto font as black squares, and that font is 3.2 MB larger.

**✔, ✖ and 18 other symbols take the label's color.** Twemoji draws them in near
black, so on a dark terminal they'd [nearly
disappear](../../research/2027-01-02-missing-characters/README.md#emoji).

The last Twemoji font in a format we can use is from 2022, but its pictures are
kept up to date. So we build the font from them, with Google's
[nanoemoji](https://github.com/googlefonts/nanoemoji). Unicode adds a few emoji
every September, and Twemoji follows some months later. Until we rebuild the
font, they're drawn as [boxes](#characters-no-font-has). Unicode 18's nine, such
as a lighthouse, would be boxes today.

## Drawing a label

Neighboring characters that share a font and a direction are drawn as one piece.
So Arabic letters join, Devanagari stacks, and right-to-left words run the right
way in a label that also has Latin letters or digits. A label that only needs
Inter is drawn as it is today.

**A label's direction is that of its first letter,** as Unicode suggests, so the
`!` in `שלום!` is on the left, where its readers expect it. A label with no
letters runs left to right. The chart's layout doesn't change: names are still
to the left of their bars.

**What's measured is what's drawn.** resvg has its own way of falling back to
other fonts, but it redraws the whole label in them, Latin letters included, and
with widths that `render` wouldn't know. Instead, `render` picks the fonts, and
gives resvg each piece with its place.

**`…` and line breaks never split a character.** Today they can split a flag in
two or take a letter's accent off, as they count code points. They'll count what
Unicode calls grapheme clusters, using the
[unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation)
crate. It's the only crate this adds, and it needs no others. The values that
warnings quote are cut the same way.

## Characters no font has

The character becomes a box with its code in it, as in Firefox, such as `020BB7`
for `𠮷`. Two different names then still look different.

- **Only what's missing is a box.** A letter whose accent is missing is still
  drawn, with a box for the accent.
- **An emoji joined from several shows its parts** if the font doesn't have it
  whole, as [Unicode
  advises](https://www.unicode.org/reports/tr51/#Emoji_ZWJ_Sequences). So a new
  kind of family is drawn as its members.
- **Codes set aside for private use are always boxes,** such as Powerline's
  icons, which only some terminal fonts have. Inter draws shapes of its own for
  some of them, so U+E0A0 is `÷` today.

A warning says how many labels are affected, and what might show them:

```text
2 labels have characters that no built-in font has: U+20BB7, U+13080.
An SVG uses your own fonts, which may have them: --out chart.svg
```

- **It counts the labels in the picture,** so it's found while drawing, as the
  warning about shortened names is. It's drawn under the chart, printed, and
  listed by [the new `--explain`](../2026-12-30-explain-and-describe/README.md),
  which lays the chart out too. `--describe` is made before that, so it leaves
  the warning out. With `--out` as well, the warning goes to stderr.
- **SVG files and web pages don't get it,** as the reader's fonts may have the
  character. So whatever lays out a chart has to know which kind of file it's
  for. A Markdown file shows a PNG, so it's treated as one.

## SVG files and web pages

They keep their text as text, drawn in the reader's fonts, so they don't get any
larger. What changes is the room left for each label. Today every character
Inter lacks is given the width of a box, so in Chrome, Chinese is 1.5 times as
wide as its room, and Hindi takes 0.4 of it. With the new fonts' widths, 14 of
the 16 labels tried that these fonts cover are within 15% of their room. The
other two were Tamil, at 0.77, and one with Amharic and Khmer, at 1.19.

**Right-to-left names are marked as such,** with Unicode's invisible direction
marks. Otherwise the reader's program puts their last punctuation on the wrong
side.

**This makes a planned fix work for more labels.** The
[backlog](../../backlog.md) plans to set each label's `textLength`, which makes
the reader's program fit the text to its room. A [known
problem](../../bugs.md#rare-or-minor) is that text with characters Inter lacks
has to go without, as `render` doesn't know its width. With this RFC, only a
label with a character that *no* built-in font has does. In Chrome, `textLength`
made the other labels tried fit, with Arabic still joined, but stretched a
Tibetan one to 2.4 times its width.

We only tried Chrome and librsvg, which some Linux programs use to show SVGs.
librsvg ignores `textLength`, so there a label can still be wider than its room,
depending on the reader's fonts.

Web pages stay as the [RFC for them](../2026-12-28-html-charts/README.md) has
them: Inter's Latin letters are in the page, and other characters use the
reader's fonts.

## Licenses

| Fonts | License | What it asks |
|---|---|---|
| Noto, and Inter today | OFL 1.1 | The copyright and license go with the font |
| Droid Sans Fallback | Apache 2.0 | The same, with its NOTICE file, and a note that we changed it |
| Twemoji's pictures | CC-BY 4.0 | Credit, a link to the license, and a note that they were changed |

- **`render --licenses` prints them all,** with the notices and what we changed,
  so they're in every copy of the program, however it's installed.
  [bat](https://github.com/sharkdp/bat) has `--acknowledgements` for this.
- **The README credits Twemoji,** which
  [says](https://github.com/jdecked/twemoji#attribution-requirements) that a
  mention in a project's README is enough.
- **A PNG with a Twemoji in it has a credit in its metadata.** The chart
  contains Twemoji's pictures, and CC-BY asks for credit wherever they're
  shared. Twemoji's guidance only speaks of projects, so we can't say whether a
  chart needs one, or whether metadata, which some websites remove, is enough.
  It's little work to add, so we'd add it anyway. SVG files and web pages don't
  contain the pictures. Noto's license makes an exception for documents, so its
  emoji wouldn't raise this.
- **`Cargo.toml` and `flake.nix` list all the licenses,** not only MIT.

`render`'s own code stays MIT.

## Costs

| | Today | Proposed |
|---|---:|---:|
| Program | 6.3 MB | 14.0 MB |
| Download, gzipped | 2.8 MB | 6.4 MB |
| Bar chart, 4 Latin names | 11.2 ms | 11.1 ms |
| Bar chart, 5 names in Chinese, Japanese and Korean | 12.6 ms | 13.1 ms |
| Bar chart, 6 names with emoji | 14.6 ms | 16.7 ms |
| Bar chart, 18 names in 13 scripts, and emoji | 20.4 ms | 24.1 ms |
| Timeline, 2,000 spans named after cities in any script | 44.7 ms | 39.3 ms |
| Peak memory for the chart with 18 names | 12.9 MB | 16.7 MB |

- **The repository should grow by about 3.5 MB,** the fonts' size when gzipped,
  and by about 0.9 MB each time Twemoji is rebuilt.
- **Someone has to rebuild Twemoji** when it gets new emoji, about once a year.
  The other fonts can stay as they are for years.
- **About 500 lines of code in the prototype,** most of them for splitting
  labels and picking fonts. The warning and the licenses will add some.

## Alternatives

- **The computer's fonts.** The program would stay small, and rare characters
  would show where a font has them. But macOS's Chinese font can't be drawn, a
  minimal Linux has no fonts, finding a font takes 10 to 110 ms on a Mac, we'd
  have to keep a list of good fonts for each system, and the same table would
  look different on each computer.
- **Built-in fonts, then the computer's for what's still missing.** This would
  only help with rare characters such as `𠮷`, and brings back the last three
  problems. It can be added later if people need it.
- **Downloading fonts when they're first needed.** This fails offline and in
  many sandboxes, and a command that draws a chart shouldn't use the network
  without being asked.
- **Leaving out Chinese, Japanese and Korean.** They're nearly half of the added
  size. Without them, the program would be 10.4 MB, or 4.7 MB to download. But
  of the city names that Inter can't draw, 74% have Chinese characters.
- **A smaller build without the fonts,** as MuPDF offers. Nobody has asked for
  one, and the same table would then have two pictures.
- **Every script that Noto has.** Tibetan, Mongolian, Tifinagh and Yi would
  cover most of the city names that still have boxes, but there's no clear place
  to stop, and each makes every download larger. We can add one when someone
  needs it.
- **Emoji in one color.** It saves 0.3 MB of the download, and loses what the
  colors say.
- **Color emoji from Noto's pictures,** most of which are under Apache 2.0,
  built into a simpler font as we do for Twemoji. That would avoid CC-BY. It
  wasn't tried, and they use gradients, which the simpler format doesn't have.
- **Unifont for everything.** It has nearly every character in 1.4 MB, but as
  coarse bitmaps, and its makers
  [say](https://unifoundry.com/unifont/index.html) that Arabic and the Indian
  scripts don't render well in it.

## Limits

- **Some Japanese names show a Chinese form of a character,** as in `直` and `骨`.
  Droid Sans Fallback has one shape for each. Separate fonts for Japanese and
  Chinese would add megabytes, and `render` can't tell which language a name is
  in.
- **Some characters are still boxes,** with a warning: the Chinese characters
  Unicode added later, such as `𠮷`, letters styled for math, such as `𝕏`, and
  scripts such as Tibetan, Mongolian and ancient ones. That's 3.6% of the city
  names, nearly all of them in Tibetan, Mongolian, Tifinagh or Yi beside another
  script.
- **Black emoji are hard to see on a dark background,** such as 🖤 and ⚫. Their
  color is what they mean, so they keep it.
- **A label joined from several values,** such as `שלום · build`, takes its
  direction from the first letter in it.
- **Nobody who reads Arabic, Burmese, Khmer or the Indian scripts has checked
  the pictures.** The shaping library is a port of HarfBuzz, which Chrome and
  Firefox use, so mistakes are more likely in our splitting than in the letters.
- **A warning's long text without spaces, as in Japanese or Thai, is cut with
  `…`** where Latin text would go on to a second line, as lines break only at
  spaces.

## The pull request

It's one pull request, since half of it would still leave boxes:

- the fonts, with a script in `tools/` that makes them, and the licenses;
- picking fonts, and splitting, measuring and drawing labels;
- boxes with codes, and the warning;
- cutting between characters;
- the direction marks in SVG files;
- tests: pictures in several scripts, and on a dark background; that every
  character in every font is reached, and every emoji in Unicode's test file is
  drawn; and that what's measured is what resvg draws.

The prototype, a
[patch](../../research/2027-01-02-missing-characters/spikes/built-in-fonts.patch)
in the research folder, does the second, fourth and fifth, and draws the boxes.
`render`'s tests pass with it, with every picture unchanged, and 500,000 random
tables with names in many scripts broke none of the drawing rules.

If the backlog's change to SVG files comes first, this one also narrows its
exception, from characters Inter lacks to ones no built-in font has.
