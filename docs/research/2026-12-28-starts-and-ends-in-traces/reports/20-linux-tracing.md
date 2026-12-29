# Linux tracing

## Sources

| Source | Mark | Start column and value | Code | Unit location/unit | End: mode, column, value | Other columns |
|---|---|---|---|---|---|---|
| [ftrace function](https://www.kernel.org/doc/html/latest/trace/ftrace.html#output-format) | seen | `TIMESTAMP=17284.993652` | M | docs: seconds.microseconds | next: `TIMESTAMP=17284.993653` | `TASK-PID`, `CPU#`, `FUNCTION` |
| [ftrace latency](https://www.kernel.org/doc/html/latest/trace/ftrace.html#latency-trace-format) | seen | `time=0us!` | O | values: us | pair: `time=259us+`; `latency: 259 us` | `started at`, `ended at`, `CPU#` |
| [ftrace graph](https://www.kernel.org/doc/html/latest/trace/ftrace.html#function-graph-tracer) | seen | `TIME=360.774528` | M | docs: seconds.microseconds; `DURATION` values: us | pair: `}`; length `DURATION=0.594 us` | `CPU`, `FUNCTION CALLS` |
| [trace-cmd](https://man7.org/linux/man-pages/man1/trace-cmd-report.1.html) | seen | timestamp `162573.215752` | M | docs: seconds; default µs, `-t` ns | pair: `sched_waking`/`sched_switch`; `Latency: 85.751 usecs` | event, CPU, PID; [graph](https://man7.org/linux/man-pages/man1/trace-cmd-record.1.html) |
| [perf script](https://man7.org/linux/man-pages/man1/perf-script.1.html) | seen | `time=28690.636582` | M | docs: seconds, default 6 decimals; `--ns` 9 | next: `time=28690.636600` | `comm`, `tid`, `pid`, `cpu`, `event` |
| [perf sched latency](https://man7.org/linux/man-pages/man1/perf-sched.1.html) | seen | `Max delay start=254752.314960 s` | M | values: s; `Max delay ms` values: ms | end: `Max delay end=254752.316029 s` | `Task`, `Runtime ms`, `Count`, `Avg delay ms`, `Max delay ms` |
| [perf sched timehist](https://man7.org/linux/man-pages/man1/perf-sched.1.html) | seen | `time=79371.874569` | M | docs: msec.usec; column headings: msec | next; lengths `wait time=0.014`, `run time=1.148` | `cpu`, `task name [tid/pid]`, `sch delay` |
| [bpftrace sslsnoop](https://raw.githubusercontent.com/bpftrace/bpftrace/master/tools/sslsnoop.bt) | seen | `TIME(us)=1623016` | O | name: us | length `LAT(us)=71` (printed at return) | `TID`, `COMM`, `RET`, `FUNC`; internal `@start_ssl`/`@start_crypto` |
| [bpftrace execsnoop](https://raw.githubusercontent.com/bpftrace/bpftrace/master/tools/execsnoop.bt) | seen | `TIME=08:57:52.430193` | D | values: HH:MM:SS.ffffff | next; no end seen | `PID`, `PPID`, `ARGS` |
| [systemd-analyze critical-chain/plot](https://www.freedesktop.org/software/systemd/man/latest/systemd-analyze.html) | seen | `@35.968s` (critical-chain) | O | values: s/ms | length `+548ms`; plot: `activated`/`deactivated` (none seen) | plot `name`, `activating`, `activated`, `time`, `deactivating`, `deactivated` |
| [dmesg](https://babeltrace.org/docs/v2.0/man7/babeltrace2-source.text.dmesg.7/) | seen | `[87166.510937]` / JSON `time` | M | values: seconds.microseconds; `--iso` datetime | next; no end seen | JSON `pri`, `fac`, `msg`, `caller`; [options](https://man7.org/linux/man-pages/man1/dmesg.1.html) |
| [blkparse](https://man7.org/linux/man-pages/man1/blkparse.1.html) | seen | `%5T.%9t=0.000000000` | O | formatting: seconds.nanoseconds | pair: `Q`→`C` (via `D`); no completion value seen; `-t`: `u` (µs) | device, CPU, sequence, PID, action, sector; [source](https://git.kernel.org/pub/scm/linux/kernel/git/axboe/blktrace.git/plain/blkparse.c) |
| [LTTng/Babeltrace fixture](https://raw.githubusercontent.com/efficios/babeltrace/master/tests/plugins/src.ctf.fs/succeed/trace-lttng-tracefile-rotation-ctf1-mip1.expect) | seen | `23,366,427,120,830 cycles` | M | metadata: Hz=1,000,000,000; origin Unix epoch | pair: `sched_wakeup` → `sched_switch`, `23,366,427,165,449 cycles` | `tid`, `prio`, `target_cpu`, `prev_tid`, `next_tid`; `1,571,261,797,582,447,094 ns from origin` |
| [strace -tt/-T](https://www.baeldung.com/linux/strace-command) | seen | `06:07:10.899089` (unnamed prefix) | D | values: wall clock, µs | length `<0.000274>` (seconds; separate invocation) | syscall, arguments, return value |
| [strace -ttt](https://man7.org/linux/man-pages/man1/strace.1.html) | described | unnamed prefix; none seen | U | docs: epoch seconds | pair: `<unfinished ...>` / `<... select resumed>` | `[pid 28772]`, syscall |
| [strace -r](https://man7.org/linux/man-pages/man1/strace.1.html) | described | unnamed prefix; none seen | X | docs: successive-call delta, monotonic | length, not a moment | `-T` adds duration |

## Numbers with a unit in the name

`TIME(us)`/`LAT(us)` are bpftrace elapsed/length in µs; `TIME(us)` is rebased to tracer startup, unlike boot-relative `nsecs`. `Max delay start`/`Max delay end` lack a name unit (values carry `s`); `Runtime ms`, `Max delay ms`, `Avg delay ms` are lengths. perf `time` has no name unit. systemd `InactiveExitTimestampMonotonic`, `ActiveEnterTimestampMonotonic` and corresponding fields lack unit suffixes; [D-Bus](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.systemd1.html) documents µs, not Unix. `activating`/`activated` are offsets, `time` a length. No `start_ms`-style field seen.

## Lengths of spans and runs

ftrace graph: 0.260–3,594,274 µs; its displayed `TIME` excerpt spans 8 µs, whole run none seen. trace-cmd: 29.023–1,032,049.277 µs wake latency; command `sleep 5` nominal 5 s. perf: max-delay examples 0.007–1.069 ms; `sleep 1` nominal 1 s. bpftrace: shown spans 3–361,150 µs, no whole-run duration seen. systemd: 3 ms–32.875 s in blame; boot 69.608 s (container 296 ms). LTTng shown wake-to-switch: 44,619 ns. strace: 274 µs shown; whole run none seen. blkparse/dmesg: no span/run length seen.

## Unfinished or missing

ftrace function-graph prints function name after `}` when start was lost. strace prints `<unfinished ...>` and `<... select resumed>`; missing end is not a numeric sentinel. systemd D-Bus fields are `0` when transitions haven’t occurred; plot clamps unobserved future transitions to boot finish. dmesg and blkparse: no missing sentinel seen.

## What the rules get wrong

1. `time`, `TIMESTAMP`, `TIME` lack name units; rule 1 rejects ftrace `17284.993652` and perf `79371.874569`. bpftrace `08:57:52.430193` is wall time, not an offset.
2. LTTng `1,571,261,797,582,447,094 ns from origin` is Unix despite no `unix`/`epoch` in its name; `23,366,427,120,830 cycles` is arbitrary. ftrace can select `counter`/TSC (X), or `tai` (Unix-like but distinct).
3. strace can combine `-tt -T`: `06:07:10.899089` and `<0.000274>` are date-free time plus a length; no explicit end.
4. perf’s paired `Max delay start=254752.314960 s` / `Max delay end=254752.316029 s` lack name units; `time`/`wait time`/`run time` won’t auto-pick. systemd `activating`/`activated` aren’t listed start/end words; `time` is a length. bpftrace `TIME(us)` is return time, not start.
5. ftrace `17284.993652`, perf `28690.636582`, dmesg `[87166.510937]` yield huge labels. blkparse rebases to `0.000000000`; trace-cmd `--align-ts` and perf `--reltime` optionally do likewise.

## Surprises

- ftrace’s default `local` clock can disagree across CPUs; `global` synchronizes, `uptime` is boot-relative, `counter` is an atomic count, and `x86-tsc` is cycles.
- trace-cmd `--date` maps to wall time; LTTng metadata carries a clock offset. bpftrace `strftime` prints wall `TIME`, raw `nsecs` is boot-monotonic, `elapsed` is rebased.
- blkparse raw kernel `time` is monotonic (`ktime_get()`); parser subtracts earliest event. `-w` spans: ns; `u`: µs. dmesg `--ctime`/`--iso` can be inaccurate across suspend/resume.
