# Questions about six charts

You can't see the charts. Each has a description below, made by a program, and questions about the data behind it.

- Answer from the description alone. Don't look for the data or the charts, and don't run code: work any sums out yourself.
- If the description supports only an estimate, give your best one.
- If it gives you nothing to go on, answer "can't tell".
- The brackets after each question say what kind of answer to give.

## users

```
Line chart of active_users by date, Sep 1 to Nov 29, 2026, with 4 lines by platform.
desktop: averages 5,336 in September, 5,322 in October and 5,316 in November. Lowest 3,804 on Nov 7, highest 6,454 on Nov 10. 1 gap.
mobile: averages 8,459 in September, 9,115 in October and 10,028 in November. Lowest 7,015 on Oct 7, highest 11,543 on Nov 28. 1 gap.
tablet: averages 1,254 in September, 1,294 in October and 1,359 in November. Lowest 977 on Oct 7, highest 1,654 on Nov 28. 2 gaps.
web: averages 12,149 in September, 12,679 in October and 13,091 in November. Lowest 9,299 on Sep 5, highest 15,044 on Nov 24. 1 gap.
```

- **users-1.** On what date did web have the most active users? [a date as YYYY-MM-DD]
- **users-2.** What was the lowest number of active users on desktop on any day? [a number]
- **users-3.** About how many active users did mobile have on October 15? [a number]
- **users-4.** About how many active users did web have on November 14, a Saturday? [a number]
- **users-5.** What was mobile's average in October? [a number]
- **users-6.** By about what percentage did web's average change from September to November? [a percentage, with a minus sign for a fall]
- **users-7.** On about how many days did web have more than 14,000 active users? [a number]
- **users-8.** What was tablet's highest number of active users on any day in October? [a number]
- **users-9.** What was desktop's average over the whole period? [a number]
- **users-10.** Over the whole period, did desktop's active users go up, go down, or stay about the same? [up, down, about the same]
- **users-11.** Over the whole period, did web's active users go up, go down, or stay about the same? [up, down, about the same]
- **users-12.** Which platform has the second most active users on average? [web, mobile, desktop, tablet]
- **users-13.** Which platform's active users grew by the largest percentage over the period? [web, mobile, desktop, tablet]
- **users-14.** Was there any day when mobile had more active users than web? [yes, no]

## bridge

```
Line chart of fremont_bridge, fremont_bridge_nb and fremont_bridge_sb by date, Mar 1 00:00 to Apr 30 23:00, 2025.
Averages are for each calendar week, in order, the first starting on Mar 1 and the rest on Mondays, the last on Apr 28.
fremont_bridge: averages 76.48, 94.56, 81.72, 81.32, 108, 127, 108, 138, 153 and 140. Lowest 0 at Mar 1 03:00, highest 763 at Mar 25 17:00. 1 gap.
fremont_bridge_nb: averages 42.15, 61.32, 53.32, 53.71, 69.05, 80.9, 69.17, 89.55, 96.94 and 93.44. Lowest 0 at Mar 1 03:00, highest 539 at Mar 25 17:00. 1 gap.
fremont_bridge_sb: averages 34.33, 33.25, 28.4, 27.61, 38.79, 45.74, 38.58, 48.42, 56.14 and 46.4. Lowest 0 at Mar 1 03:00, highest 304 at Apr 5 12:00. 1 gap.
```

- **bridge-1.** What was the highest hourly count for fremont_bridge? [a number]
- **bridge-2.** On what date was the highest hourly count for fremont_bridge_sb? [a date as YYYY-MM-DD]
- **bridge-3.** About what was the count for fremont_bridge in the hour from 17:00 on April 15? [a number]
- **bridge-4.** What was the average hourly count for fremont_bridge in April? [a number]
- **bridge-5.** By about what percentage did fremont_bridge's average hourly count change from March to April? [a percentage, with a minus sign for a fall]
- **bridge-6.** Which calendar week had the highest average for fremont_bridge? Give the date of its Monday. [a date as YYYY-MM-DD]
- **bridge-7.** What was the average hourly count for fremont_bridge over the whole period? [a number]
- **bridge-8.** Over the whole period, did counts on fremont_bridge go up, go down, or stay about the same? [up, down, about the same]
- **bridge-9.** Which has more crossings on average, fremont_bridge_nb or fremont_bridge_sb? [fremont_bridge_nb, fremont_bridge_sb]
- **bridge-10.** On average, how many times fremont_bridge_sb's count is fremont_bridge_nb's? [a number]

## pipelines

```
Line chart of median_s by day, Oct 2 to Nov 30, 2026, with 4 lines by pipeline.
Averages are for each calendar week, in order, the first starting on Oct 2 and the rest on Mondays, the last on Nov 30.
nightly: averages 44 min 19 s, 42 min 54 s, 43 min 43 s, 32 min 34 s, 41 min 23 s, 33 min 56 s, 41 min 32 s, 34 min 52 s, 36 min 10 s and 38 min 2 s. Lowest 7 min 54 s on Nov 3, highest 53 min 33 s on Nov 11.
build: averages 6 min 10 s, 6 min 1 s, 5 min 49 s, 5 min 49 s, 5 min 48 s, 6 min 2 s, 5 min 52 s, 5 min 42 s, 6 min 19 s and 5 min 43 s. Lowest 4 min 14 s on Nov 21, highest 7 min 37 s on Nov 28. 4 gaps.
test: averages 15 min 10 s, 13 min 23 s, 13 min 44 s, 14 min 7 s, 13 min 53 s, 19 min 13 s, 13 min 53 s, 13 min 41 s, 12 min 56 s and 11 min 28 s. Lowest 10 min 30 s on Nov 28, highest 30 min 18 s on Nov 2. 4 gaps.
deploy: averages 4 min 27 s, 3 min 53 s, 4 min, 3 min 54 s, 3 min 50 s, 3 min 44 s, 3 min 55 s, 3 min 51 s, 3 min 50 s and 4 min 30 s. Lowest 3 min 5 s on Nov 28, highest 4 min 30 s on Nov 30. 5 gaps.
```

- **pipelines-1.** On what date was nightly's median longest? [a date as YYYY-MM-DD]
- **pipelines-2.** What was test's longest daily median? [a length as h:mm:ss]
- **pipelines-3.** About how long was deploy's median on October 20? [a length as h:mm:ss]
- **pipelines-4.** About how long was nightly's median on November 20? [a length as h:mm:ss]
- **pipelines-5.** What was the average of build's daily medians in October? [a length as h:mm:ss]
- **pipelines-6.** What was the average of nightly's daily medians in the week from Monday, November 2? [a length as h:mm:ss]
- **pipelines-7.** What was the average of test's daily medians over the whole period? [a length as h:mm:ss]
- **pipelines-8.** Over the whole period, did build's median go up, go down, or stay about the same? [up, down, about the same]
- **pipelines-9.** Over the whole period, did nightly's median go up, go down, or stay about the same? [up, down, about the same]
- **pipelines-10.** Which pipeline is the second slowest on average? [nightly, build, test, deploy]
- **pipelines-11.** Which pipeline's average changed by the largest percentage over the period, up or down? [nightly, build, test, deploy]

## runs

```
Line chart of duration_s by started_at, Oct 1 20:00 to Nov 30 11:32, 2026, America/Los_Angeles time, with 10 lines by pipeline, branch, result and trigger.
Averages are for each calendar week, in order, the first starting on Oct 1 and the rest on Mondays, the last on Nov 30.
nightly · main · succeeded · schedule: averages 44 min 19 s, 44 min 58 s, 46 min 2 s, 45 min 37 s, 47 min 17 s, 48 min 50 s, 45 min 17 s, 42 min 49 s, 39 min 16 s and none. Lowest 33 min 26 s at Nov 24 19:00, highest 53 min 33 s at Nov 10 19:00.
build · feature/export · succeeded · pull_request: averages 5 min 35 s, 5 min 52 s, 6 min 2 s, 5 min 54 s, 6 min, 6 min 3 s, 6 min 8 s, 6 min 11 s, 5 min 52 s and 5 min 21 s. Lowest 4 min 38 s at Oct 2 16:50, highest 7 min 30 s at Nov 2 11:21.
test · feature/export · succeeded · pull_request: averages 14 min 28 s, 14 min 17 s, 13 min 34 s, 13 min 8 s, 13 min 38 s, 14 min 22 s, 13 min 57 s, 13 min 17 s, 13 min 59 s and 12 min 44 s. Lowest 8 min 57 s at Oct 21 08:40, highest 17 min 17 s at Nov 26 13:10.
test · fix/retry-timeouts · succeeded · pull_request: averages 15 min 23 s, 14 min 31 s, 14 min 10 s, 14 min 40 s, 13 min 32 s, 10 min 11 s, 13 min 27 s, 14 min 10 s, 13 min 41 s and none. Lowest 9 min 46 s at Nov 6 12:06, highest 17 min 31 s at Nov 24 08:28.
test · feature/search · succeeded · pull_request: averages 14 min 46 s, 13 min 11 s, 13 min 27 s, 14 min 38 s, 14 min 1 s, 14 min 14 s, 14 min 49 s, 15 min 50 s, 13 min 24 s and 13 min 49 s. Lowest 10 min 51 s at Oct 26 15:47, highest 18 min 3 s at Oct 30 08:14.
test · main · succeeded · push: averages 14 min 6 s, 14 min 17 s, 14 min 8 s, 14 min 18 s, 13 min 57 s, 14 min 29 s, 14 min 4 s, 13 min 39 s, 13 min 35 s and 12 min 11 s. Lowest 9 min 1 s at Oct 12 11:19, highest 18 min 30 s at Nov 12 13:58.
build · main · succeeded · push: averages 6 min 20 s, 6 min 16 s, 5 min 47 s, 5 min 47 s, 5 min 58 s, 6 min 6 s, 5 min 56 s, 5 min 59 s, 6 min 16 s and 6 min 5 s. Lowest 4 min 11 s at Nov 10 11:33, highest 7 min 54 s at Oct 2 13:48.
deploy · main · succeeded · push: averages 4 min 17 s, 3 min 54 s, 3 min 57 s, 3 min 59 s, 3 min 56 s, 3 min 49 s, 3 min 54 s, 3 min 57 s, 3 min 53 s and 4 min 30 s. Lowest 2 min 39 s at Nov 26 08:29, highest 5 min 4 s at Oct 15 11:57.
nightly · main · failed · schedule: averages 32 min 56 s, none, 28 min 5 s, 23 min 41 s, 22 min 32 s, 19 min 58 s, none, 20 min 31 s, 24 min 21 s and none. Lowest 7 min 54 s at Nov 2 19:00, highest 39 min 14 s at Nov 5 19:00.
test · main · failed · push: averages none, 8 min 12 s, 10 min 17 s, 9 min 37 s, 10 min 13 s, 30 min 26 s, 4 min 12 s, 13 min 23 s, 8 min 4 s and none. Lowest 4 min 12 s at Nov 13 11:45, highest 30 min 39 s at Nov 2 10:30.
Warning: left out 23 lines: build · feature/search · succeeded · pull_request, build · fix/retry-timeouts · succeeded · pull_request, nightly · main · succeeded · manual, test · docs/readme · succeeded · pull_request, test · feature/search · failed · pull_request, ….
```

- **runs-1.** What was the longest run of nightly · main · succeeded · schedule? [a length as h:mm:ss]
- **runs-2.** On what date was the shortest run of deploy · main · succeeded · push? [a date as YYYY-MM-DD]
- **runs-3.** About how long did nightly · main · succeeded · schedule take on October 20? [a length as h:mm:ss]
- **runs-4.** What was the average of nightly · main · succeeded · schedule in October? [a length as h:mm:ss]
- **runs-5.** What was the average of test · main · succeeded · push over the whole period? [a length as h:mm:ss]
- **runs-6.** Over the whole period, did build · main · succeeded · push get longer (up), get shorter (down), or stay about the same? [up, down, about the same]
- **runs-7.** Which of the ten lines has the shortest runs on average? Give its full name. [a name]
- **runs-8.** Which of the ten lines has the third longest runs on average? Give its full name. [a name]
- **runs-9.** On average, how many times as long as nightly · main · failed · schedule did nightly · main · succeeded · schedule take? [a number]

## home

```
Timeline, Jan 4 16:00 to Jan 11 11:11, 2026, America/Los_Angeles time, with 7 lanes by entity_id, showing state.
binary_sensor.battery_1: off from Jan 4 16:00 to Jan 9 06:34; unavailable from Jan 9 06:34 to Jan 9 07:21; off from Jan 9 07:21, still going.
binary_sensor.problem_1: unavailable 86 times, 5 d 17 h in all; on 86 times, 1 d 2 h in all. Longest: unavailable, 3 d 14 h, from Jan 4 16:00. Last: on, from Jan 11 11:11, still going.
light.light_1: off 21 times, 4 d 8 h in all; on 20 times, 2 d 11 h in all; unavailable once, 5 min 40 s. Longest: off, 8 h, from Jan 5 15:00. Last: on, from Jan 11 09:00, still going.
light.light_2: unavailable from Jan 4 16:00, still going.
switch.switch_1: off 8 times, 6 d 19 h in all; unavailable 7 times, 33 min 7 s in all. Longest: off, 3 d 2 h, from Jan 6 15:35. Last: off, from Jan 10 23:06, still going.
switch.switch_2: off 6 times, 6 d 19 h in all; unavailable 5 times, 39 min 33 s in all. Longest: off, 3 d 2 h, from Jan 6 15:35. Last: off, from Jan 10 08:45, still going.
switch.switch_3: off from Jan 4 16:00 to Jan 4 18:48; unavailable from Jan 4 18:48 to Jan 4 18:49; off from Jan 4 18:49 to Jan 5 16:19; unavailable from Jan 5 16:19 to Jan 5 16:21; off from Jan 5 16:21 to Jan 6 15:34; unavailable from Jan 6 15:34 to Jan 6 15:35; off from Jan 6 15:35 to Jan 9 17:17; unavailable from Jan 9 17:17 to Jan 9 17:18; off from Jan 9 17:18, still going.
```

- **home-1.** For about what percentage of the time was light_1 on? [a percentage, with a minus sign for a fall]
- **home-2.** How many separate times was light_1 on? [a number]
- **home-3.** How long was light_1's longest unbroken stretch of being off? [a length as h:mm:ss]
- **home-4.** What state was light_1 in at the end of the period? [on, off, unavailable]
- **home-5.** What state was problem_1 in at the end of the period? [on, off, unavailable]
- **home-6.** What state was light_1 in at 20:00 on January 8? [on, off, unavailable]
- **home-7.** On what date did battery_1 become unavailable? [a date as YYYY-MM-DD]
- **home-8.** On average, how long did problem_1 stay on each time it came on? [a length as h:mm:ss]
- **home-9.** Which device was unavailable for the longest in total? [battery_1, problem_1, light_1, light_2, switch_1, switch_2, switch_3]
- **home-10.** Which of switch_1, switch_2 and switch_3 was unavailable for the longest in total? [switch_1, switch_2, switch_3]
- **home-11.** Which was on for a larger share of the time, light_1 or problem_1? [light_1, problem_1]

## release

```
Flame chart of 33 spans on 4 levels, Nov 16, 2026, 01:00:00 to 01:24:35, America/Los_Angeles time.
release #482: 24 min 35 s, failed.
Build: 12 min 41 s, from 01:00:15, succeeded. Longest inside: Windows, 11 min 31 s; in that, build, 5 min 30 s.
Test: 7 min 3 s, from 01:13:06, succeeded. Longest inside: Integration, 6 min 55 s; in that, integration tests, 6 min.
Deploy: 4 min 11 s, from 01:20:19, failed. Longest inside: Staging, 4 min 5 s; in that, deploy, 2 min 30 s.
failed: release #482, Deploy, Staging, smoke tests.
succeeded: 29 spans.
Warning: left out 3 spans with no started_at: Docs, build, publish.
```

- **release-1.** Which step that failed is the most deeply nested? [a name]
- **release-2.** How long did the whole release take? [a length as h:mm:ss]
- **release-3.** Which of the stages Build, Test and Deploy took longest? [Build, Test, Deploy]
- **release-4.** About what percentage of the release's time did Build take? [a percentage, with a minus sign for a fall]
- **release-5.** Did the stages Build, Test and Deploy run one after another, or did they overlap? [one after another, overlap]
- **release-6.** How long did the smoke tests step take? [a length as h:mm:ss]
- **release-7.** Which job inside Build took longest? [a name]
- **release-8.** Of the steps with nothing inside them, which took longest? [a name]
- **release-9.** How many spans failed? [a number]
- **release-10.** How long after the release started did the Deploy stage start? [a length as h:mm:ss]
