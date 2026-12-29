# Units in command-line system tools

## Sources

`seen` = fetched capture/fixture or implementation; `docs` = official documentation/example/schema. Unit locations are numbered as in the brief.

| Dataset/API/format | Units | Exact columns and quoted samples | Evidence |
|---|---|---|---|
| [Linux `ps axu`](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/ps-axu.out); [jc](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/jc/parsers/ps.py) | 2,4,5 | `%CPU` `0.0`; `%MEM` `0.1`; `RSS` `6676` (KiB); `TIME` `0:03`; jc `cpu_percent` `0.0`, `mem_percent` `0.1`, `rss` `6676` | seen |
| [Linux `top -b`](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/top-b-n1-gib.out); [jc JSON](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/top-b-n1-gib.json) | 1,2,3,4 | `VIRT` `125.1m`; `RES` `6.5m`; `GiB Mem` `3.7`; `%CPU` `0.0`; `TIME+` `0:01.47`; jc `mem_unit` `GiB`, `virtual_mem_unit` `m` | seen |
| [GNU `df -h`](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/df-h.out); [jc JSON](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/df-h.json); [manual](https://man7.org/linux/man-pages/man1/df.1.html) | 1,2,4 | `Size` `1.9G`, `Used` `12M`, `Use%` `1%`; jc `size` `2040109465`, `use_percent` `1` | seen |
| [GNU `du -h`](https://man7.org/linux/man-pages/man1/du.1.html); [jc parser](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/jc/parsers/du.py); [plain capture](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/du.out) | 1,4,5 | `-h`: `1K`, `234M`, `2G` (documented); headerless plain capture `134164`, `43188`; jc `size` `134164` | seen/docs |
| [`free -h`](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/generic/free--h-procps-4.out); [jc JSON](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/generic/free--h-procps-4.json); [parser](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/jc/parsers/free.py) | 1,2,4 | `total` `7.7Gi`, `shared` `8.2Mi`, `used` `0B`; jc `total` `8074035`, `total_bytes` `8267812044` | seen |
| [Linux `vmstat`](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/vmstat.out); [manual](https://man7.org/linux/man-pages/man8/vmstat.8.html) | 2,4,5 | `r` `2`, `free` `2794468`, `bi` `1`, `id` `99`; disk mode `ms`, `s`; jc `reading_ms`, `io_seconds` | seen |
| [`sar`](https://man7.org/linux/man-pages/man1/sar.1.html); [sysstat FAQ](https://raw.githubusercontent.com/sysstat/sysstat/master/FAQ.md) | 1,2,4 | `%user` `0.24`, `%system` `89.64`; `degC`, `%temp`, `kbhugfree`, `MBfsfree`, `await` (milliseconds); `--human`: `1.0k`, `1.2M` | docs |
| [`iostat`](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/iostat.out); [manual](https://man7.org/linux/man-pages/man1/iostat.1.html); [FAQ](https://raw.githubusercontent.com/sysstat/sysstat/master/FAQ.md) | 1,2,4 | `%user` `0.14`, `kB_read/s` `5.28`, `kB_wrtn/s` `1.10`; `--human`: `1.0k`, `1.2M` | seen |
| [`docker stats`](https://docs.docker.com/reference/cli/docker/container/stats/) | 1,2 | `CPU %` `0.28%`; `MEM USAGE / LIMIT` `5.629MiB / 1.952GiB`; `NET I/O` `916B / 0B`; `PIDs` `9` | docs |
| [`kubectl top` pod/node](https://raw.githubusercontent.com/kubernetes/kubectl/master/pkg/metricsutil/metrics_printer_test.go); [printer](https://raw.githubusercontent.com/kubernetes/kubectl/master/pkg/metricsutil/metrics_printer.go) | 1,2 | `CPU(cores)` `400m`, `1000m`; `MEMORY(bytes)` `2048Mi`, `1024Mi`; node `CPU(%)` `10%` | seen |
| [Kubernetes Metrics API](https://kubernetes.io/docs/tasks/debug/debug-cluster/resource-metrics-pipeline/) | 1,4 | `usage.cpu` `487558164n`, `9559630n`; `usage.memory` `732212Ki`, `22244Ki`; `window` `30s` | docs |
| [`systemctl`](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/systemctl.out); [jc JSON](https://raw.githubusercontent.com/kellyjonbrazil/jc/master/tests/fixtures/centos-7.7/systemctl.json) | 5 | `UNIT`/jc `unit`: `dev-cdrom.device`, `dev-centos-root.device`; `ACTIVE` `active`; `SUB` `plugged` | seen |
| [`journalctl -o json`](https://www.freedesktop.org/software/systemd/man/latest/journalctl.html); [JSON spec](https://systemd.io/JOURNAL_EXPORT_FORMATS/); [fields](https://www.freedesktop.org/software/systemd/man/latest/systemd.journal-fields.html) | 4,5 | `UNIT`/`USER_UNIT`: service names; `_SYSTEMD_UNIT`: `session-35898.scope`; `__REALTIME_TIMESTAMP` `1342540861416409` (string, µs); `PRIORITY` `4` | docs |
| [Nushell `ls`](https://www.nushell.sh/book/working_with_tables.html); [implementation](https://raw.githubusercontent.com/nushell/nushell/main/crates/nu-command/src/filesystem/ls.rs) | 1,4 | `size` `4.6 kB`, `330 B`, `17 B` (display); typed filesize in shell | docs |
| [Nushell `ps`](https://www.nushell.sh/commands/docs/ps.html); [implementation](https://raw.githubusercontent.com/nushell/nushell/main/crates/nu-command/src/system/ps.rs) | 2,4 | `cpu` percent of one core (float); `cpu_time` duration; `mem`, `virtual`, `private`, `read`, `written` filesize; no sample row published | docs |
| [Nushell `sys temp`](https://raw.githubusercontent.com/nushell/nushell/main/crates/nu-command/src/system/sys/temp.rs); [sysinfo](https://docs.rs/sysinfo/latest/sysinfo/struct.Component.html) | 4,5 | `unit` is component label; `temp`, `high`, `critical` floats; `NaN` when unavailable; library's Linux label template `"{name} temp{id}"`, Celsius | seen/docs |
| [Nushell `sys mem`](https://raw.githubusercontent.com/nushell/nushell/main/crates/nu-command/src/system/sys/mem.rs), [`sys net`](https://raw.githubusercontent.com/nushell/nushell/main/crates/nu-command/src/system/sys/net.rs), [`sys disks`](https://raw.githubusercontent.com/nushell/nushell/main/crates/nu-command/src/system/sys/disks.rs) | 4 | `total`, `free`, `used`, `available`, `swap total/free/used`, `sent`, `recv` are filesize; no sample values published | seen/docs |
| [Nushell `sys cpu`](https://raw.githubusercontent.com/nushell/nushell/main/crates/nu-command/src/system/sys/cpu.rs); [Nushell `du`](https://www.nushell.sh/commands/docs/du.html) | 2,4 | `freq` integer (MHz in sysinfo); `cpu_usage` float (percent); `load_average` formatted `"{:.2}, {:.2}, {:.2}"`; `du` `apparent` compared to `1MB` | seen/docs |
| [Nushell serialization](https://www.nushell.sh/book/loading_data.html#json); [CSV](https://www.nushell.sh/book/data_formats.html#csv-and-tsv) | 1,4 | CSV `took` `1min 30sec`, `size` `1.0 kB`; JSON `wait` `2000000000` (ns), `size` `1000` (bytes) | docs |

## Unit columns

`jc --top` is the only genuine separate-column pattern found: `mem_unit`, `swap_unit` (`GiB` in the capture), and process `virtual_mem_unit`, `resident_mem_unit`, `shared_mem_unit`, `swap_unit`, `code_unit`, `data_unit`, `used_unit` (schema; `m` or `k` when unsuffixed, KiB). These names do not exactly match the proposal. `jc --free` instead adds `*_bytes`, not a unit column. No exact standalone `unit`/`units`/`uom` measurement column was found. GNU `df`'s `Use%` and Kubernetes `CPU(%)` are numeric columns, not unit columns.

## False positives

- `systemctl` `UNIT`/jc `unit`: service/device names, e.g. `dev-cdrom.device`; journal `UNIT`, `USER_UNIT`, `_SYSTEMD_UNIT`: service names (`session-35898.scope`); Nushell `sys temp` `unit`: component label, not °C. Exact names would still misfire if values include a known unit token (e.g. hypothetical component label `C`), but these observed service names do not.
- `top`/`ps` `S`/`STAT`: `S`, `R`, `Ss`, `S<` are process states; `top` `PR`: `rt` is real-time priority. `iostat` `type`: `cpu`/`device`. `docker` `PIDs` are counts. `k`/`m` in genuine suffixes are size units, but `m` can also mean Kubernetes millicores; do not treat case or token alone as universal.

## Temperatures

`sar -m TEMP`: `degC` is Celsius; `%temp` is relative to thresholds, not Celsius. Nushell `sys temp`: `temp`, `high` (max), `critical` floats in Celsius per sysinfo; column names/values themselves do not identify °C, and `unit` is not a temperature unit. No explicit temperature difference field or `°F`/`°K` found in this slice.

## Surprising

- `df -h` GNU `M` means binary MiB, but `MB` (explicit GNU size format) means decimal; `free -h` procps 3.3.15+ uses `Gi`/`Mi` (not `GiB`/`MiB`), older `G` can be binary. `iostat`/`sar` retain legacy `kB`/`MB` names that actually mean KiB/MiB, explicitly to avoid breaking consumers.
- Kubernetes displays CPU in millicores (`m`) and memory in `Mi`, but API stores `n` (nanocores) and `Ki`; `window` is a duration, not a unit column. Docker I/O fields hold two quantities in one cell, separated by `/`.
- Nushell JSON strips typed filesize/duration to bare bytes/ns; `jc --du` explicitly does not support `du -h` unless `--raw`. Plain `vmstat`/`ps` metrics also need command/OS knowledge; a table-only reader cannot infer all units.
