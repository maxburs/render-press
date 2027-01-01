# Testing versions of the description

The test behind the [findings](../README.md#the-test): agents answered questions
about six charts from a description alone, and the answers were scored against
the raw tables.

| | |
|---|---|
| [versions.mjs](versions.mjs) | Writes a chart's description from `render`'s plan, with a switch for each difference |
| [arms.mjs](arms.mjs) | The six charts and the twelve versions. `node arms.mjs show users` prints one chart in all of them |
| [questions.mjs](questions.mjs) | The 65 questions, their answers worked out from the fixtures, and how far off an answer may be |
| [sheets.mjs](sheets.mjs) | `node sheets.mjs write` writes what each agent read |
| [sheets/](sheets/) | One sheet for each version: the six descriptions and the questions |
| [answers/](answers/) | What each of the three agents answered from each sheet |
| [score.mjs](score.mjs) | Scores them. `node score.mjs all` prints every answer |

Run them from the repo's root, after `cargo build`:

```
nix develop -c node docs/research/2027-01-01-describing-charts/spikes/score.mjs
```

**The sheets have neutral names,** so that an agent couldn't tell what its
version was for:

| Sheet | Version | Sheet | Version | Sheet | Version |
|---|---|---|---|---|---|
| `ash` | `draft` | `elm` | `compare` | `gum` | `weeks` |
| `bay` | `change` | `oak` | `order` | `box` | `dated` |
| `yew` | `calendar` | `fir` | `all` | `nut` | `final` |
| `ivy` | `rounded` | `fig` | `months` | `sky` | `steps` |

**How far off an answer may be:** 1–2% for a lowest or highest, 2–5% for an
average, 10% for the value at a point, and 2–3 points for a percentage. Two
harder questions allowed 8% and 15%. "Can't tell" was always allowed, and is
counted separately.

**The prompt,** for a general-purpose agent with MAI Code 2.1:

> Read `<folder>/sheets/<sheet>.md` and answer every question in it, following
> its rules. Write your answers as one JSON object, from question ID to answer as
> a string, such as {"users-1": "…"}, to `<folder>/answers/<sheet>-<run>.json`.
> Open no other file, run no commands, and don't rename the chat. Then reply only
> "done".

Used with `render` at commit 5becfba and Node 24.22.3, on 2027-01-01.
