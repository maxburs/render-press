# Drawing emoji, Japanese, Arabic and other characters Inter lacks

2027-01-02. `render` draws any character its built-in font, Inter, doesn't have
as an empty box. This asks where those characters could come from instead: the
computer's fonts, fonts built into `render`, or fonts it downloads. It backs the
[RFC](../../rfc/2027-01-02-missing-characters/README.md).

| Before | After, with the prototype |
|---|---|
| ![Bar chart whose labels are rows of identical boxes](./pictures/before.png) | ![The same chart with every label readable](./pictures/after.png) |

## Findings

1. **Building the fonts in works, and adds 7.6 MB.** With color emoji, symbols,
   20 small scripts, and Chinese, Japanese and Korean, the program grows from
   6.3 to 14.0 MB, or from 2.8 to 6.4 MB gzipped.
2. **Charts that only need Inter take as long as today.** A table with 13
   scripts and emoji takes 4 ms longer.
3. **The computer's fonts let us down where they're needed most.** macOS's own
   Chinese font has only outlines that resvg can't draw, and a minimal Debian
   has no fonts at all.
4. **With built-in fonts, two different computers drew the same charts.** A Mac
   and a Debian machine with no fonts wrote the same five PNGs, byte for byte.
5. **Emoji need color, and the font has to be chosen with care.** In one color,
   🟢 and 🔴 differ only by hatching. resvg draws some of Noto's color emoji as
   black squares. It draws Twemoji's properly, but ✔ and ✖ have to be changed to
   show on a dark background.
6. **resvg's own fallback isn't good enough,** so `render` has to split each
   label into pieces that are each in one font. That also keeps measuring and
   drawing in step.
7. **Saved SVG files can be fixed too.** Once `render` can measure these
   characters, it can set each label's `textLength`, which made every label fit
   in Chrome. A label with a character that no built-in font has must go without
   it, or it's stretched to the width of its boxes.
8. **Names of places often need this.** Inter lacks a character in 46% of the
   city names in OpenStreetMap. With the prototype's fonts, 3.6% still have a
   box.

## How common these characters are

**City names.** [OpenStreetMap](https://www.openstreetmap.org/copyright) had
11,823 points tagged as a city with a name on 2027-01-02. Inter lacks a
character in 5,406 of them (46%). With the prototype's fonts, 420 (3.6%) still
have a box. Going only by the characters each font lists, it's 418, and 412 of
those have Tibetan, Mongolian, Tifinagh or Yi in them, nearly always next to a
name in another script. Names are often in several scripts, and then count once
for each:

| Script | City names with letters that Inter lacks |
|---|---:|
| Chinese characters | 3,999 |
| Arabic | 1,091 |
| Mongolian | 146 |
| Tibetan | 142 |
| Korean | 122 |
| Tifinagh | 107 |
| Bengali | 67 |
| Myanmar | 62 |
| Each of 12 others | 36 or fewer |

**Workflow names.** We also looked at the GitHub Actions workflows of 400 of the
most-starred repositories. 356 had some, with 7,561 names in all. 145 names, in
18 repositories (5%), have an emoji, and 7, in 5 repositories (1.4%), are in
Chinese. The prototype draws all of them without a box. Job names weren't looked
at. Popular repositories are mostly in English, so this says little about tables
in other languages.

## The computer's fonts

The [lookup spike](./spikes/lookup/src/main.rs) timed three ways to ask which
font has a character, and checked whether skrifa, which resvg draws with, can
draw what came back. The Mac was busy, so its times are probably high.

| | macOS 27.2, 826 faces | Debian 13, no fonts | Debian 13, with Noto CJK and emoji |
|---|---|---|---|
| Ask the system: CoreText or `fc-match` | 6–9 ms to start, 2–8 ms for the first Chinese text, then under 0.3 ms | `fc-match` isn't installed | About 4.5 ms for each text |
| fontique 0.14 | 113 ms to start | 0.2 ms, finds nothing | 5–7 ms to start, then under 0.5 ms |
| fontdb 0.24: read every font's header | 12 and 62 ms in two runs, then 10–38 ms for each text | 0.2 ms, finds nothing | 1–2 ms, then under 0.7 ms |

- **macOS gives fonts we can't draw.** For Chinese, CoreText answers with
  PingFang, whose outlines are in Apple's own `hvgl` table. skrifa doesn't read
  it. Apple's fallback list for each language also leaves out where most of its
  fonts are, as with `.AppleJapaneseFont-Regular`. Other fonts on a Mac, such as
  Hiragino Sans, can be drawn, but only if we find them ourselves.
- **Finding them ourselves means keeping a list** of preferred fonts for each
  system. fontdb gives no order. On Debian, the first font it gave for `東京` was
  a serif one. With our list, and the font with the most characters where the
  list had none, Armenian on the Mac came out in an odd decorative font.
- **A minimal Debian has nothing to find:** no `/usr/share/fonts`, no
  fontconfig. Containers and CI machines are often like this, and so are servers
  reached over SSH.
- **Apple's emoji are bitmaps,** so drawing them needs resvg's `raster-images`
  feature, which also brings in decoders for GIF, WebP and JPEG.

## Fonts we could build in

Sizes are in bytes, without hinting. "Gzipped" is close to what each adds to a
download.

| Font | Whole | Gzipped | License |
|---|---:|---:|---|
| *Emoji* | | | |
| **Twemoji 17, color (COLR version 0), built from its SVGs** | 1,809,408 | 881,331 | CC-BY 4.0 |
| Twemoji Mozilla 0.7.0, color, emoji up to 2021 | 1,172,200 | 663,074 | CC-BY 4.0 |
| Noto Color Emoji (COLR version 1) | 5,052,064 | 2,855,566 | OFL 1.1 |
| Noto Emoji, one color | 854,776 | 561,172 | OFL 1.1 |
| *Chinese, Japanese and Korean* | | | |
| **Droid Sans Fallback** | 3,556,232 | 1,681,685 | Apache 2.0 |
| Droid Sans Fallback Full, with 6,582 rarer characters | 5,074,780 | 2,366,043 | Apache 2.0 |
| WenQuanYi Micro Hei | 5,177,387 | 2,318,220 | Apache 2.0, says the font |
| Noto Sans CJK, every weight, as Debian ships it | 19.5 MB | not measured | OFL 1.1 |
| *Everything else* | | | |
| **Noto Sans for 20 scripts, one font each** | 1,904,568 | 792,029 | OFL 1.1 |
| **Noto Sans Symbols** | 143,844 | 70,897 | OFL 1.1 |
| **Noto Sans Symbols 2, only U+2000 to U+2BFF** | 89,236 | 67,790 | OFL 1.1 |
| Unifont, as bitmaps of every Unicode character | 3,945,632 | 1,384,916 | OFL 1.1 or GPL |

The prototype uses the fonts in bold.

### Which scripts

Unicode's [CLDR](https://cldr.unicode.org/index/cldr-spec/coverage-levels) says
how fully each language is supported. In version 49, the languages at its
"modern" level, its highest, are written in 27 scripts, counting simplified and
traditional Chinese as two. Inter has Latin, Greek and Cyrillic, and Droid Sans
Fallback has both kinds of Chinese, Japanese and Korean. The other 20 each need
a font. So, counting Chinese once, the prototype adds 23 scripts. The 20 are
Arabic, Armenian, Bengali, Cherokee, Devanagari, Ethiopic, Georgian, Gujarati,
Gurmukhi, Hebrew, Kannada, Khmer, Lao, Malayalam, Myanmar, Oriya, Sinhala,
Tamil, Telugu and Thai. Their fonts are 14 to 317 KB each.

Scripts left out include Tibetan, Mongolian, Yi, N'Ko, Tifinagh, Canadian
syllabics, and ancient ones.

Common symbols needed a font of their own. Noto Sans Symbols lacks `✘`, `❯`,
`☐`, `⏵` and the braille dots that spinners are made of. Noto Sans Symbols 2 has
them, so we took the part of it with arrows, shapes and marks: 949 characters,
787 of which no other font here has.

### Chinese, Japanese and Korean in 3.6 MB

Droid Sans Fallback was Android's font for these before Noto, and MuPDF still
builds it in. It has:

- all 11,172 Korean syllables;
- 20,902 of the 20,992 characters in Unicode's main Han block;
- all of China's GB 2312 standard, all of Japan's JIS X 0208 with Inter's help
  (Inter has the one it lacks, `−`), and all but 3 characters of Taiwan's Big5;
- South Korea's KS X 1001, apart from `⁴` and 247 characters that are second
  copies of ones it does have.

It lacks the Han characters Unicode added later, such as `𠮷`, which some
Japanese names use. It also has one shape for each character, where Chinese and
Japanese sometimes differ. In `直` and `骨`, a Japanese reader would notice. At a
chart's size, the rest is hard to tell from Apple's font. Here it's on the left,
with Hiragino Sans on the right:

![The same Japanese and Chinese labels in two fonts](./pictures/chinese-japanese-korean.png)

### Emoji

![The same four labels in four emoji fonts](./pictures/emoji-styles.png)

Clockwise from the top left: Noto in one color, Noto in color, Apple's, and
Twemoji.

- **One color loses the meaning** of the emoji that matter most in a chart: 🟢, 🔴
  and 🟡 become circles with different hatching.
- **resvg draws Noto's color font wrongly.** 📦 is a black square, and ⚠️ has a
  grey one behind it. The likely cause is that usvg 0.51 [treats the blend modes
  it doesn't know as normal
  ones](https://github.com/linebender/resvg/blob/main/crates/usvg/src/text/colr.rs).
  We didn't confirm it.
- **Twemoji's are flat shapes,** which the simpler version 0 of the same format
  can hold, and resvg draws them properly. All 5,216 forms of emoji in Unicode
  17's [test file](https://www.unicode.org/Public/17.0.0/emoji/emoji-test.txt)
  are drawn without a box, including flags, families, skin tones and keycaps.
- **✔ and ✖ have to take the label's color.** Twemoji draws them, and 18 symbols
  like them, in one near-black, `#31373D`. On a dark terminal's `#1e1e1e` that's
  a contrast of 1.38:1, so they nearly disappear. We turned those 20 into plain
  glyphs, which take the text's color. 🖤 and ⚫ stay black, as that's what they
  mean. Here's the font before and after:

  ![Check marks and crosses that nearly disappear on a dark background, and then in the text's color](./pictures/symbols-on-dark.png)

- **Twemoji has blank glyphs for 0 to 9, `#` and `*`,** which start keycaps such
  as 1️⃣. A digit followed by an emoji mark, but with no keycap, has to be drawn
  in Inter, or it vanishes.
- **No one publishes an up-to-date Twemoji font in that format.** Mozilla's last
  release was in October 2022, and lacks the emoji added since. Twemoji's
  pictures are still updated, in
  [jdecked/twemoji](https://github.com/jdecked/twemoji). We built a font from
  the 4,009 SVGs in version 17.0.3 with
  [nanoemoji](https://github.com/googlefonts/nanoemoji) 0.16, which took 14
  minutes on the busy Mac.
- **It's a little behind Unicode.** Version 17 came out in November 2025, two
  months after Unicode 17. Unicode 18 added 9 emoji in September 2026, such as a
  lighthouse, and Twemoji [doesn't have them
  yet](https://github.com/jdecked/twemoji/issues).

### Kept whole or compressed

Downloads are compressed anyway, so compressing the fonts inside the program
only saves disk space. It would cost time in each chart that uses them: for
Droid Sans Fallback, 13.6 ms with deflate or 3.7 ms with zstd, in Node. Kept
whole, parts of a font that aren't used are never read from disk.

## The prototype

[built-in-fonts.patch](./spikes/built-in-fonts.patch) applies to commit
`557c1f9`. The fonts aren't in it. [Making the fonts](#making-the-fonts) says
how to get them.

**How it draws a label.** It splits the label by direction, then into what a
reader sees as one character (a grapheme cluster, such as a flag, or a letter
and its accents), and picks the first font that has it: Inter, the font for the
script of its first character, Twemoji, Droid Sans Fallback, then the two symbol
fonts. There are three exceptions:

- `⬜`, and anything with the emoji mark (U+FE0F), tries Inter last.
- Anything with the plain-text mark (U+FE0E) tries Twemoji last.
- Anything that starts with an ASCII character skips Twemoji, unless it has the
  keycap mark (U+20E3).

A font has a cluster if it lists every visible character in it, or if shaping
the cluster leaves no glyph missing. Neighbors in the same font are shaped
together, so Arabic joins and Devanagari stacks. Each piece becomes its own
`<text>` in the SVG that resvg draws, at the place `render` measured. Labels
that only need Inter write the same SVG as today.

**Why not resvg's own fallback.** usvg draws the whole text again in the other
font, Latin letters included, and gives up if the number of glyphs changes. Its
widths also wouldn't match the ones `render` lays charts out with.

**When no font has a character,** it draws a small box with the character's code
in it, as Firefox does. So `𠮷` and `𓀀` still look different.

**What the first version got wrong.** Trying harder names found these, and the
patch has the fixes:

| Name | What went wrong | Now |
|---|---|---|
| `서울`, as macOS writes it in file names | Boxes. It's stored as separate letters, which the font only has joined. `사울` gave the same picture | The cluster is shaped, to see if the font can join it |
| `Sḵwx̱wú7mesh` | A box for all of `x̱`, as Inter lacks its line. Today only the line is a box | The same as today |
| `שלום!` | `!` on the right, its wrong side | A label's direction is that of its first letter |
| `ⶀ`, `ꩠ` and other rarer letters | Boxes, though a font had them: the list of each script's characters was written by hand | A test checks that every character in every font is reached |
| U+E0A0, an icon in some terminal fonts | `÷`, today too, since Inter uses such codes for shapes of its own | A box, as these codes have no agreed meaning |
| A name with a paragraph separator, U+2029 | The rest of the name is dropped, today too | It's drawn as a space |

### What it costs

Medians on an Apple M1 Max with macOS 27.2, from 100 runs of each bar chart and
40 of each timeline. The Debian 13 machine is a virtual one on the same Mac,
with no fonts installed, and had 60 and 40 runs.

| | Today | Prototype | Prototype, Debian |
|---|---:|---:|---:|
| Bar chart, 4 Latin names | 11.2 ms | 11.1 ms | 7.4 ms |
| Bar chart, 5 names in Chinese, Japanese and Korean | 12.6 ms | 13.1 ms | 10.0 ms |
| Bar chart, 6 names with emoji | 14.6 ms | 16.7 ms | 13.4 ms |
| Bar chart, 18 names in 13 scripts, and emoji | 20.4 ms | 24.1 ms | 20.8 ms |
| Timeline, 2,000 spans named after cities in Latin letters | 34.5 ms | 34.6 ms | |
| Timeline, 2,000 spans named after cities in any script | 44.7 ms | 39.3 ms | 35.0 ms |

We didn't look into why the last one got faster.

Peak memory for the chart with 18 names went from 12.9 to 16.7 MB.

| | Today | Prototype |
|---|---:|---:|
| Program | 6,333,376 | 13,966,048 |
| Gzipped | 2,846,678 | 6,427,156 |
| With xz | 2,017,364 | 4,765,280 |

The fonts are 7,503,288 bytes of the 7,632,672 added. The other 129 KB comes
with the code, which needs one new crate,
[unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation). The
crate's source, compressed for publishing, would be about 3.9 MB.

### What was checked

- **`render`'s own tests pass, and every picture in them is unchanged.** The
  test that compares measured widths with what resvg draws now also covers
  labels in several fonts.
- **500,000 random tables,** 100,000 for each kind of chart, with labels in many
  scripts, emoji and characters no font has. None overlapped, left the image or
  took over 2 seconds, the limit in `tests/random_tables.rs`.
- **The five charts we compared are the same on the Mac and on Debian,** byte
  for byte: four of the bar charts above, and the timeline in any script.
- **The tallest scripts fit** in the tightest charts:

  | Before | After |
  |---|---|
  | ![Flame chart whose bars have boxes for names](./pictures/flame-before.png) | ![The same bars with Japanese, Burmese, Arabic, Thai and Hindi names](./pictures/flame-after.png) |

- **Labels are cut between characters,** not inside one. Today, `…` can split a
  flag, a family emoji, or a letter from its accent.
- **Not checked:** x86-64 machines. Nor has anyone who reads Arabic, Burmese,
  Khmer or the Indian scripts looked at these pictures.

## Saved SVG files

SVG files keep their text, and the fonts of whoever opens them draw it. So what
matters is whether `render` leaves the right room. This compares the widths it
works out with the ones Chrome drew on a Mac, at 12 pixels
([compare.ts](./spikes/svg-widths/compare.ts)):

| Label | Chrome's width, as a share of today's | As a share of the prototype's |
|---|---:|---:|
| 東京都 (大阪府) | 1.43 | 1.01 |
| 北京市 上海 | 1.51 | 1.02 |
| 서울특별시 | 1.32 | 0.87 |
| مرحبا بالعالم (نص) | 0.65 | 0.91 |
| שלום! | 0.88 | 1.01 |
| हिन्दी क्षेत्र | 0.39 | 1.00 |
| தமிழ்நாடு | 0.68 | 0.77 |
| ภาษาไทย ที่นี่ | 0.63 | 1.09 |
| አማርኛ ខ្មែរ | 0.75 | 1.19 |
| ✅ build ❌ test | 1.14 | 1.00 |
| 🚀 launch | 1.10 | 1.00 |
| Flags and families | 0.79 | 1.07 |
| বাংলাদেশ | 0.72 | 0.97 |
| Georgian and Armenian | 0.96 | 0.96 |
| שלום abc 123 | 0.93 | 0.99 |
| Plain Latin | 0.96 | 0.96 |
| *With characters no built-in font has* | | |
| 拉萨市 ལྷ་ས་གྲོང་ཁྱེར། | 0.59 | 0.42 |
| Meknès ⴰⵎⴽⵏⴰⵙ | 0.89 | 0.75 |
| 𠮷野家 | 1.56 | 1.06 |

Over 1 means the text is wider than the room left for it. On the right, each
label has `textLength` set to the width in red. The ones we have every character
for fit, with Arabic still joined. The Tibetan one is stretched to 2.4 times its
width, so such labels are better left alone:

![19 labels in many scripts, without and with textLength](./pictures/svg-in-chrome.png)

**Right-to-left names need marking.** An SVG's text runs left to right, so a
reader's program puts the `!` of `שלום!` on the wrong side. The prototype puts
Unicode's direction marks (U+2068 and U+2069) around such labels. Chrome,
librsvg and our PNG then agree.

librsvg, which some Linux programs use to show SVGs, ignores `textLength`. It
drew the chart we tried well without it. Firefox, Safari and Inkscape weren't
tried.

## What others do

| | What it does |
|---|---|
| [MuPDF](https://github.com/ArtifexSoftware/mupdf/blob/master/include/mupdf/fitz/config.h) | Builds in Droid Sans Fallback for Chinese, Japanese and Korean, Noto for other scripts, and an emoji font. Build options named `TOFU` leave them out |
| [Typst](https://github.com/typst/typst-assets/blob/main/src/lib.rs) | Builds in 17 fonts for Latin and math, about 9 MB, and looks up the rest on the computer |
| [WezTerm](https://wezterm.org/config/fonts.html) | Builds in Noto Color Emoji, tries the computer's fonts for the rest, and draws a "last resort" glyph if there's none |
| [Firefox](https://github.com/mozilla-firefox/firefox/blob/main/browser/fonts/moz.build) | Ships a Twemoji font on Windows and Linux. Shows a box with the code for a character no font has |
| [Grafana's image renderer](https://github.com/grafana/grafana-image-renderer/pull/75) | Added Unifont to its Docker image, after [Chinese came out as boxes](https://github.com/grafana/grafana-image-renderer/issues/78) |
| [Puppeteer](https://github.com/puppeteer/puppeteer/blob/main/docker/Dockerfile) | Installs fonts for Chinese, Japanese, Thai, Khmer and Arabic in its Docker image |
| [vl-convert](https://github.com/vega/vl-convert/blob/main/docs/source/_topics/output-and-appearance/fonts.md) | Builds in one Latin font, looks up the computer's, and can download Google's if asked |
| [matplotlib](https://matplotlib.org/3.6.3/users/explain/fonts.html) | Warns and draws a box, unless the user lists fonts to fall back on. Color emoji [aren't supported](https://github.com/matplotlib/matplotlib/issues/31206) |

Tools that rely on the computer's fonts have people install some in containers.
The closest to `render`, MuPDF, draws documents on any computer, and builds the
same kinds of font in.

## Licenses

- **OFL 1.1** (Noto) and **Apache 2.0** (Droid) allow a font to be built into an
  MIT program if its copyright and license go with it. The OFL accepts them in
  the font file's own fields. Apache also asks for the font's NOTICE file, if it
  has one, and for changed files to say that they were changed.
- **CC-BY 4.0** (Twemoji) asks for credit, a link to the license, and a note
  that the pictures were changed. Twemoji
  [says](https://github.com/jdecked/twemoji#attribution-requirements) it "will
  accept a mention in a project README".
- **A chart with a Twemoji in it contains one of its pictures,** so, as we read
  it, CC-BY covers that copy too. Twemoji's guidance doesn't mention images made
  with it. The OFL says that documents made with a font aren't covered by its
  license, so Noto's emoji wouldn't raise this.

## Making the fonts

| Font | Source | Steps |
|---|---|---|
| Noto Sans scripts and Symbols | nixpkgs `noto-fonts` 2026.12.01 | fontTools: fix the weight at 400 and the width at 100, then drop hinting |
| Noto Sans Symbols 2 | The same | fontTools: keep U+2000 to U+2BFF, and drop hinting |
| Droid Sans Fallback | MuPDF's `resources/fonts/droid` | fontTools: drop hinting |
| Twemoji | `assets/svg` in jdecked/twemoji 17.0.3 | `nanoemoji --color_format glyf_colr_0`, then set `unitsPerEm` to 1200, which makes each emoji 1.06 em wide. Join the layers of the 20 symbols ✔✖➕➖➗➰〰🟰💲🔙🔚🔛🔜🔝✴™©®♠♣ into one outline each, and take away their colors |

The fonts go in `assets/fonts/fallback/`, named as in the patch's `fallback.rs`.
usvg draws a layer that asks for the text's color in black, which is why the 20
symbols can't keep their layers.

Under Nix, nanoemoji starts Python processes that don't see its libraries, so
`PYTHONPATH` has to list all of them.

## Repeating the measurements

Apply the patch to `557c1f9`, add the fonts, and run `cargo build --release`.

- **City names:** ask [Overpass](https://overpass-turbo.eu/) for
  `[out:csv(name;false)];node[place=city][name];out;`, which gives one name on
  each line. `RENDER_LABELS=names.txt cargo test --lib prints_boxed --
  --nocapture` counts the names that still need a box.
- **Workflow names:** the `name` of each workflow that GitHub's API lists at
  `repos/{owner}/{repo}/actions/workflows`, counted in the same way.
- **Timings:** `hyperfine -N -w 10 -r 100 "render barchart names.csv --out
  b.png"`, with the tables in [spikes/timing](./spikes/timing/). For the
  timelines, `-w 5 -r 40` and a table of 2,000 rows whose `lane` and `name` are
  city names, each lasting 400 seconds and starting 37 seconds after the last.
- **Random tables:** `PROPTEST_CASES=100000 cargo test --test random_tables
  barchart`, and so on for each kind of chart.
- **Widths in Chrome:** `RENDER_WIDTHS=labels.txt cargo test --lib prints_widths
  -- --nocapture` prints `WIDTH` lines. Put them in a file, and give that to
  `compare.ts`, with a path for its picture.

Versions: resvg and usvg 0.51, harfrust as in `Cargo.lock`, unicode-segmentation
1.14, Nushell 0.117, Node 24, Google Chrome 159, CLDR 49.
