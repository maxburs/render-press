# Sonification and speech

## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Sakhardande et al. (2019), Comparing Parallel-Tone, Parallel-Speech, Serial-Tone and Serial-Speech Auditory Graphs | [Paper](https://inria.hal.science/hal-02544557v1/file/486811_1_En_16_Chapter.pdf) | Study | Bar | seen |
| Ramloll et al. (2001), Using Non-speech Sounds to Improve Access to 2D Tabular Numerical Information | [Paper](https://eprints.gla.ac.uk/3223/1/using_non_speech1.pdf) | Study | Other: tables; pitch maps rows/columns | seen |
| Brown et al. (2003), Design Guidelines for Audio Presentation of Graphs and Tables | [Paper](https://eprints.gla.ac.uk/3196/1/Brown_Guidelines_final.pdf) | Guideline | Line; tables | seen |
| Metatla et al. (2016), Sonification of reference markers for auditory graphs | [Paper](https://peerj.com/articles/cs-51/) | Study | Other: vertical axis | seen |
| Highcharts, Speech | [Documentation](https://www.highcharts.com/docs/sonification/speech) | Tool | Line example; generic speech tracks | seen |
| Highcharts, Getting Started / Notifications | [Getting started](https://www.highcharts.com/docs/sonification/getting-started); [Notifications](https://www.highcharts.com/docs/sonification/notifications) | Tool | Line examples | seen |
| Trautner et al. (2023), Line Harp | [Paper](https://arxiv.org/pdf/2307.16589) | Tool; cases | Line; dense | seen |

## What descriptions say

- **Bar:** Sakhardande spoke title/unit and x labels; y was speech or tones. Order: title, then label/value pairs. Example: “Rainfall in mm, Mumbai 2168, Delhi 790, Chennai 1541, Bangalore 905.” Tones substituted beeps. Tasks sought the highest, two most similar and lowest three, not generated summaries.
- **Line:** Brown reports finding intersections, global extrema and recognizing shape; pitch conveyed y and time x. No spoken example. Line Harp emphasizes trend/direction and clusters through sound, not speech.
- **Tables:** Ramloll’s spoken overview preceded optional cell access: “table contains information about number of reported cases in London, columns represent type of crime and rows represent years.” Pitch users could switch to speech for exact values. Tasks sought extrema, increasing/decreasing trends and threshold crossings.
- **Timeline/flame:** none of the seen sources covered them.

## Long series and many items

Sakhardande compared 6 versus 15 bars, choosing 15 to exceed short-term memory; 6 could be answered after one traversal, 15 required backtracking. No averages, slope, weekly bins, first/last summaries or 100-item policy were tested. Brown says cell-by-cell speech overloads memory and provides no overview. Ramloll allowed sonified row/column overviews and exact speech on demand. Line Harp generalized at faster movement and detailed at slower movement; importance prioritized lines, not numerical summaries.

## Length and layout

Ramloll found repeating row/column labels distracting; labels were available on demand and speech interrupted immediately on navigation. Brown recommends one voice and no pitch/voice changes to chunk spoken matrices. Sakhardande’s users preferred serial over parallel speech; parallel playback was faster but demanded attention to both ears. No source prescribes line breaks or maximum description length. Highcharts supports conditional speech when a value is reached, rather than reading all points.

## Numbers, dates and lengths of time

Sakhardande used three significant digits: 25.263 became 25.3; 25,263 became 25,300. Units were spoken in the title. No source tested dates, durations, thousands-separator pronunciation or four-digit limits. Metatla spoke integers on a −15 to 15 scale; Brown reports 50–70 ms between tones, not speech timing.

## Evidence from readers

- **Sakhardande:** 20 sighted, 20 visually impaired; strictly blind unspecified. Within-subjects, four modes, 6/15 bars, three tasks. Tone 43.53 s vs speech 49.81 s (p=.007); speech error rank 0.59 vs tone 1.63 (p<.0005). SUS: speech 83.63 vs tone 61.25; serial 77.51 vs parallel 67.37 (both p<.0005); 18 sighted and all 20 impaired rated usability. 15 bars: 58.71 s vs 34.63 s for 6; error rank 1.62 vs 0.59 (both p<.0005).
- **Ramloll:** 16 (7 women, 9 men); all impaired, none used residual vision; blind subgroup unspecified. Speech-only vs speech+pitch on 26×10 tables. Speech 133 s/question vs 44 s with pitch (p<.01); 4.6 vs 5.3 correct (p=.0219); lower overall workload (p<.01). Six questions per dataset covered extrema and increasing/decreasing trends.
- **Metatla:** 60 sighted, 0 blind; pitch-only, one reference, multiple references vs speech/visual controls. Mean errors: pitch 2.77, one reference 1.96, multiple references 1.77; speech 0.96/0.67/0.74 by group, all better than corresponding tones (p<.001). Speech was also faster.
- **Brown:** reports blind-user experiments without counts; faster intersections in parallel, no significant extrema-task difference between parallel/serial; no spoken summary comparison.

## Against the draft

- **P1:** moderate support for title/unit and table orientation, not chart/line count.
- **P2/P3:** Ramloll asked users to identify increasing/decreasing trends; it does not test spoken trend words or averages. Brown supports not reading every cell; no evidence for five bins or omitting first/last.
- **P4:** strong support for extrema as tasks; Brown lists global maxima/minima. No study tests extrema in fixed prose with locations.
- **P5/P6:** moderate support for small/large distinction, not 10 or 100; 15 already burdens memory.
- **P7:** moderate support for serial presentation; no evidence for name-colon lines.
- **P10:** weak: three significant digits, not four; no date/duration evidence.
- **P12:** moderate counterweight: users were asked to find intersections, similar values and compare points; this supports making comparisons possible, not necessarily writing comparisons.

## Anything surprising

- Opposite results reflect different tasks: Ramloll’s large tables improved with pitch added to speech; Sakhardande’s small bar graphs were faster but less accurate with tone alone.
- Ramloll combined exact speech with pitch overviews; Sakhardande spoke x labels even when y was tones. No seen study compared generated spoken summaries directly with sound.
