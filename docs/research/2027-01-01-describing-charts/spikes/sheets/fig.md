# Questions about six charts

You can't see the charts. Each has a description below, made by a program, and questions about the data behind it.

- Answer from the description alone. Don't look for the data or the charts, and don't run code: work any sums out yourself.
- If the description supports only an estimate, give your best one.
- If it gives you nothing to go on, answer "can't tell".
- The brackets after each question say what kind of answer to give.

## users

```
Line chart of active_users by date, September 1 to November 29, 2026, with 4 lines by platform.
Lines go from the highest average to the lowest.
web: average 12,600; in parts 12,100 in September, 12,700 in October and 13,100 in November. Lowest 9,299 on September 5, highest 15,044 on November 24. 1 gap.
mobile: average 9,190; in parts 8,460 in September, 9,120 in October and 10,000 in November. Lowest 7,015 on October 7, highest 11,543 on November 28. 1 gap.
desktop: average 5,320; in parts 5,340 in September, 5,320 in October and 5,320 in November. Lowest 3,804 on November 7, highest 6,454 on November 10. 1 gap.
tablet: average 1,300; in parts 1,250 in September, 1,290 in October and 1,360 in November. Lowest 977 on October 7, highest 1,654 on November 28. 2 gaps.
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
Line chart of fremont_bridge, fremont_bridge_nb and fremont_bridge_sb by date, March 1 00:00 to April 30 23:00, 2025.
Lines go from the highest average to the lowest. Parts are each calendar week, in order, the first starting on March 1 and the rest on Mondays, the last on April 28.
fremont_bridge: average 112; in parts 76.5, 94.6, 81.7, 81.3, 108, 127, 108, 138, 153 and 140. Lowest 0 at March 1 03:00, highest 763 at March 25 17:00. 1 gap.
fremont_bridge_nb: average 71.8; in parts 42.1, 61.3, 53.3, 53.7, 69, 80.9, 69.2, 89.5, 96.9 and 93.4. Lowest 0 at March 1 03:00, highest 539 at March 25 17:00. 1 gap.
fremont_bridge_sb: average 39.8; in parts 34.3, 33.2, 28.4, 27.6, 38.8, 45.7, 38.6, 48.4, 56.1 and 46.4. Lowest 0 at March 1 03:00, highest 304 at April 5 12:00. 1 gap.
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
Line chart of median_s by day, October 2 to November 30, 2026, with 4 lines by pipeline.
Lines go from the highest average to the lowest. Parts are each calendar week, in order, the first starting on October 2 and the rest on Mondays, the last on November 30.
nightly: average 38 minutes 42 seconds; in parts 44 minutes 18 seconds, 42 minutes 54 seconds, 43 minutes 42 seconds, 32 minutes 36 seconds, 41 minutes 24 seconds, 33 minutes 54 seconds, 41 minutes 30 seconds, 34 minutes 54 seconds, 36 minutes 12 seconds and 38 minutes. Lowest 7 minutes 54 seconds on November 3, highest 53 minutes 33 seconds on November 11.
test: average 14 minutes 24 seconds; in parts 15 minutes 12 seconds, 13 minutes 24 seconds, 13 minutes 42 seconds, 14 minutes 6 seconds, 13 minutes 54 seconds, 19 minutes 12 seconds, 13 minutes 54 seconds, 13 minutes 42 seconds, 12 minutes 54 seconds and 11 minutes 30 seconds. Lowest 10 minutes 30 seconds on November 28, highest 30 minutes 18 seconds on November 2. 4 gaps.
build: average 5 minutes 56 seconds; in parts 6 minutes 10 seconds, 6 minutes 1 second, 5 minutes 49 seconds, 5 minutes 49 seconds, 5 minutes 49 seconds, 6 minutes 2 seconds, 5 minutes 52 seconds, 5 minutes 42 seconds, 6 minutes 19 seconds and 5 minutes 43 seconds. Lowest 4 minutes 14 seconds on November 21, highest 7 minutes 37 seconds on November 28. 4 gaps.
deploy: average 3 minutes 53 seconds; in parts 4 minutes 27 seconds, 3 minutes 53 seconds, 3 minutes 59 seconds, 3 minutes 54 seconds, 3 minutes 50 seconds, 3 minutes 44 seconds, 3 minutes 55 seconds, 3 minutes 52 seconds, 3 minutes 50 seconds and 4 minutes 30 seconds. Lowest 3 minutes 5 seconds on November 28, highest 4 minutes 30 seconds on November 30. 5 gaps.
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
Line chart of duration_s by started_at, October 1 20:00 to November 30 11:32, 2026, America/Los_Angeles time, with 10 lines by pipeline, branch, result and trigger.
Lines go from the highest average to the lowest. Parts are each calendar week, in order, the first starting on October 1 and the rest on Mondays, the last on November 30.
nightly · main · succeeded · schedule: average 44 minutes 42 seconds; in parts 44 minutes 18 seconds, 45 minutes, 46 minutes, 45 minutes 36 seconds, 47 minutes 18 seconds, 48 minutes 48 seconds, 45 minutes 18 seconds, 42 minutes 48 seconds, 39 minutes 18 seconds and none. Lowest 33 minutes 26 seconds at November 24 19:00, highest 53 minutes 33 seconds at November 10 19:00.
nightly · main · failed · schedule: average 23 minutes 6 seconds; in parts 32 minutes 54 seconds, none, 28 minutes 6 seconds, 23 minutes 42 seconds, 22 minutes 30 seconds, 20 minutes, none, 20 minutes 30 seconds, 24 minutes 24 seconds and none. Lowest 7 minutes 54 seconds at November 2 19:00, highest 39 minutes 14 seconds at November 5 19:00.
test · main · failed · push: average 18 minutes 36 seconds; in parts none, 8 minutes 12 seconds, 10 minutes 18 seconds, 9 minutes 37 seconds, 10 minutes 12 seconds, 30 minutes 24 seconds, 4 minutes 12 seconds, 13 minutes 24 seconds, 8 minutes 4 seconds and none. Lowest 4 minutes 12 seconds at November 13 11:45, highest 30 minutes 39 seconds at November 2 10:30.
test · main · succeeded · push: average 14 minutes; in parts 14 minutes 6 seconds, 14 minutes 18 seconds, 14 minutes 6 seconds, 14 minutes 18 seconds, 14 minutes, 14 minutes 30 seconds, 14 minutes 6 seconds, 13 minutes 42 seconds, 13 minutes 36 seconds and 12 minutes 12 seconds. Lowest 9 minutes 1 second at October 12 11:19, highest 18 minutes 30 seconds at November 12 13:58.
test · feature/search · succeeded · pull_request: average 13 minutes 54 seconds; in parts 14 minutes 48 seconds, 13 minutes 12 seconds, 13 minutes 24 seconds, 14 minutes 36 seconds, 14 minutes, 14 minutes 12 seconds, 14 minutes 48 seconds, 15 minutes 48 seconds, 13 minutes 24 seconds and 13 minutes 48 seconds. Lowest 10 minutes 51 seconds at October 26 15:47, highest 18 minutes 3 seconds at October 30 08:14.
test · fix/retry-timeouts · succeeded · pull_request: average 13 minutes 54 seconds; in parts 15 minutes 24 seconds, 14 minutes 30 seconds, 14 minutes 12 seconds, 14 minutes 42 seconds, 13 minutes 30 seconds, 10 minutes 12 seconds, 13 minutes 24 seconds, 14 minutes 12 seconds, 13 minutes 42 seconds and none. Lowest 9 minutes 46 seconds at November 6 12:06, highest 17 minutes 31 seconds at November 24 08:28.
test · feature/export · succeeded · pull_request: average 13 minutes 48 seconds; in parts 14 minutes 30 seconds, 14 minutes 18 seconds, 13 minutes 36 seconds, 13 minutes 6 seconds, 13 minutes 36 seconds, 14 minutes 24 seconds, 14 minutes, 13 minutes 18 seconds, 14 minutes and 12 minutes 42 seconds. Lowest 8 minutes 57 seconds at October 21 08:40, highest 17 minutes 17 seconds at November 26 13:10.
build · main · succeeded · push: average 6 minutes; in parts 6 minutes 20 seconds, 6 minutes 16 seconds, 5 minutes 47 seconds, 5 minutes 47 seconds, 5 minutes 58 seconds, 6 minutes 6 seconds, 5 minutes 55 seconds, 5 minutes 59 seconds, 6 minutes 16 seconds and 6 minutes 5 seconds. Lowest 4 minutes 11 seconds at November 10 11:33, highest 7 minutes 54 seconds at October 2 13:48.
build · feature/export · succeeded · pull_request: average 5 minutes 58 seconds; in parts 5 minutes 35 seconds, 5 minutes 52 seconds, 6 minutes 2 seconds, 5 minutes 55 seconds, 6 minutes, 6 minutes 3 seconds, 6 minutes 8 seconds, 6 minutes 10 seconds, 5 minutes 52 seconds and 5 minutes 21 seconds. Lowest 4 minutes 38 seconds at October 2 16:50, highest 7 minutes 30 seconds at November 2 11:21.
deploy · main · succeeded · push: average 3 minutes 56 seconds; in parts 4 minutes 17 seconds, 3 minutes 53 seconds, 3 minutes 57 seconds, 3 minutes 59 seconds, 3 minutes 56 seconds, 3 minutes 49 seconds, 3 minutes 55 seconds, 3 minutes 58 seconds, 3 minutes 53 seconds and 4 minutes 30 seconds. Lowest 2 minutes 39 seconds at November 26 08:29, highest 5 minutes 4 seconds at October 15 11:57.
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
Timeline, January 4 16:00 to January 11 11:11, 2026, America/Los_Angeles time, with 7 lanes by entity_id, showing state.
binary_sensor.battery_1: off from January 4 16:00 to January 9 06:34; unavailable from January 9 06:34 to January 9 07:21; off from January 9 07:21, still going.
binary_sensor.problem_1: unavailable 86 times, 5 days 17 hours in all; on 86 times, 1 day 2 hours in all. Longest: unavailable, 3 days 14 hours, from January 4 16:00. Last: on, from January 11 11:11, still going.
light.light_1: off 21 times, 4 days 8 hours in all; on 20 times, 2 days 11 hours in all; unavailable once, 5 minutes 40 seconds. Longest: off, 8 hours, from January 5 15:00. Last: on, from January 11 09:00, still going.
light.light_2: unavailable from January 4 16:00, still going.
switch.switch_1: off 8 times, 6 days 19 hours in all; unavailable 7 times, 33 minutes 7 seconds in all. Longest: off, 3 days 2 hours, from January 6 15:35. Last: off, from January 10 23:06, still going.
switch.switch_2: off 6 times, 6 days 19 hours in all; unavailable 5 times, 39 minutes 33 seconds in all. Longest: off, 3 days 2 hours, from January 6 15:35. Last: off, from January 10 08:45, still going.
switch.switch_3: off from January 4 16:00 to January 4 18:48; unavailable from January 4 18:48 to January 4 18:49; off from January 4 18:49 to January 5 16:19; unavailable from January 5 16:19 to January 5 16:21; off from January 5 16:21 to January 6 15:34; unavailable from January 6 15:34 to January 6 15:35; off from January 6 15:35 to January 9 17:17; unavailable from January 9 17:17 to January 9 17:18; off from January 9 17:18, still going.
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
Flame chart of 33 spans on 4 levels, November 16, 2026, 01:00:00 to 01:24:35, America/Los_Angeles time.
release #482: 24 minutes 35 seconds, failed.
failed: release #482, Deploy, Staging, smoke tests.
succeeded: 29 spans.
Build: 12 minutes 41 seconds, from 01:00:15, succeeded. Longest inside: Windows, 11 minutes 31 seconds; in that, build, 5 minutes 30 seconds.
Test: 7 minutes 3 seconds, from 01:13:06, succeeded. Longest inside: Integration, 6 minutes 55 seconds; in that, integration tests, 6 minutes.
Deploy: 4 minutes 11 seconds, from 01:20:19, failed. Longest inside: Staging, 4 minutes 5 seconds; in that, deploy, 2 minutes 30 seconds.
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
