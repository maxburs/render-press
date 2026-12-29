# Networking: where units live

## Sources

`seen` = fetched actual output/schema/fixture; `docs` = documentation/specification (including published examples). Numbers below are literal source values, not assumptions. No frequency estimate: these are formats, not a representative dataset census.

| Source | Where | Exact names / sample values | Evidence |
|---|---|---|---|
| [SNMP SMIv2](https://www.rfc-editor.org/rfc/rfc2578.txt), [RMON](https://www.rfc-editor.org/rfc/rfc2819.txt) | 4 | `UNITS`: `etherStatsOctets` `"Octets"`, `etherStatsPkts` `"Packets"` | docs |
| [SNMP Entity Sensor MIB](https://www.rfc-editor.org/rfc/rfc3433.txt) | 3,4 | `entPhySensorUnitsDisplay` (free text; no examples); `entPhySensorType` `celsius(8)`, `watts(6)`; `entPhySensorScale` `units(9)`, `milli(8)`; `entPhySensorPrecision` `1` | docs |
| [SNMP IF-MIB](https://www.rfc-editor.org/rfc/rfc2863.txt), [Net-SNMP snmpwalk](https://www.net-snmp.org/wiki/index.php/TUT:snmpwalk) | 2,4,5 | `ifInOctets`/`ifOutOctets` (octets); `ifHighSpeed` (million bits/s); `sysUpTime.0` `Timeticks: (586998396) 67 days, 22:33:03.96` | docs |
| [Ookla CLI manual](https://install.speedtest.net/app/cli/ookla-speedtest-1.3.0-macosx-universal.tgz) (`speedtest.md`) | 1,4,5 | Human `Idle Latency` `5.04 ms`, `Download` `968.73 Mbps`, `Packet Loss` `0.0%`; machine speeds `38404104` bytes/s | docs |
| [Ookla native CSV header](https://github.com/clodobox/speedtest-analysis/blob/main/speedtest.log); [JSON field consumer](https://github.com/FrankysWeb/Ookla-Speedtest/blob/main/Speedtest.ps1), [packetLoss](https://github.com/ccmpbll/ookla-speedtest-mqtt/blob/main/README.md) | 2,4,5 | CSV: `idle latency`, `idle jitter`, `packet loss`, `download`, `upload`, `download bytes`, `upload bytes`; header only; JSON `download.bandwidth`, `download.bytes`, `download.elapsed`, `upload.bandwidth`, `ping.latency`, `packetLoss` | seen |
| [Python speedtest-cli](https://github.com/sivel/speedtest-cli/blob/master/speedtest.py), [manual](https://github.com/sivel/speedtest-cli/blob/master/README.rst) | 2,4,5 | `Server ID,Sponsor,Server Name,Timestamp,Distance,Ping,Download,Upload,Share,IP Address`; `--json`/`--csv` speeds are `bit/s` (distinct from Ookla) | seen/docs |
| [iperf3 JSON formatter](https://github.com/esnet/iperf/blob/master/src/iperf_api.c), [manual](https://manpages.debian.org/bookworm/iperf3/iperf3.1.en.html) | 2,4,5 | `seconds`, `bytes`, `bits_per_second`, `jitter_ms`, `lost_percent`, `start`, `end`; `lost_percent` computes `100.0 * lost_packets / total_packets`; `-J` emits JSON | seen/docs |
| [SmokePing FPing](https://github.com/oetiker/SmokePing/blob/master/lib/Smokeping/probes/FPing.pm), [RRD/graphs](https://github.com/oetiker/SmokePing/blob/master/lib/Smokeping.pm), [probe base](https://github.com/oetiker/SmokePing/blob/master/lib/Smokeping/probes/base.pm) | 2,4 | `median`, `loss`, `ping1`…; `max_rtt` example `0.800`; `ProbeUnit` `"Seconds"`; graph `%.2lf %%`, `ms sd` | seen/docs |
| [pfSense gateways](https://github.com/pfsense/pfsense/blob/master/src/etc/inc/gwlb.inc), [dashboard](https://docs.netgate.com/pfsense/en/latest/monitoring/status/gateways.html) | 1,2,4 | UI `RTT`, `RTTsd`, `Loss`; raw `delay` `"0ms"`, `"0.0ms"`; `stddev` `"0ms"`; `loss` `"0.0%"`, `"100.0%"` | seen/docs |
| [pfSense thermal docs](https://docs.netgate.com/pfsense/en/latest/monitoring/status/hardware.html) | 1,2 | `dev.cpu.0.temperature: 46.0C`, `dev.cpu.1.temperature: 47.0C`; `hw.acpi.thermal.tz0.temperature: 22.5C` | docs |
| [OpenWrt netifd](https://github.com/openwrt/netifd/blob/master/system-linux.c), [LuCI network](https://github.com/openwrt/luci/blob/master/modules/luci-base/htdocs/luci-static/resources/network.js) | 2,4 | `rx_bytes`, `tx_bytes`, `rx_packets`, `tx_packets`; link `speed` in `Mbps`; wireless `signal`, `noise`, `txpower` in `dBm` | seen/docs |
| [UniFi health fixture](https://github.com/unpoller/unifi/blob/master/endpoints_data/stat-health.json), [device fixture](https://github.com/unpoller/unifi/blob/master/endpoints_data/stat-device-udm.json) | 2,5 | `latency` `9`, `latency_average` `9`, `34`; `availability` `100.0`; `tx_bytes-r` `34263`; `rx_bytes-r` `19465`; `speed` `1000`, `max_speed` `10000` | seen |
| [ping](https://github.com/iputils/iputils/blob/master/ping/ping_output.c), [JSON formatter](https://github.com/iputils/iputils/blob/master/ping/ping_json.c) | 1,2,4 | Text `time=%s ms`, `rtt min/avg/max/mdev = %s/%s/%s/%s ms`, `%g%% packet loss`; JSON `time`, `loss`, `rtt.min/avg/max/mdev` (RTT strings, no unit suffix) | seen |
| [mtr manual](https://manpages.debian.org/bookworm/mtr-tiny/mtr.8.en.html), [formatter](https://github.com/traviscross/mtr/blob/master/ui/report.c) | 1,2,4 | Report/JSON `Loss%`, `Last`, `Best`, `Avg`, `Wrst`, `StDev`; raw sample `p 0 339`, `p 1 530`; CSV field names match JSON; RTT in ms | docs/seen |
| [NetFlow v9](https://www.rfc-editor.org/rfc/rfc3954.txt) | 2,4 | `IN_BYTES` `1`, `IN_PKTS` `2` are field IDs, not values; `FIRST_SWITCHED`/`LAST_SWITCHED` milliseconds; `SAMPLING_INTERVAL` example `100` = one in 100 | docs |
| [nfdump legacy examples](https://nfdump.sourceforge.net/), [manual](https://github.com/phaag/nfdump/blob/1.7.x/man/nfdump.1) | 1,2,4 | `Duration` `0.001`, `63.545`; `Packets` `1`, `62`; `Bytes` `404`, `3512`; `bps` `442`, `415`; `Bpp` `56`; `2.2 M` scaled bytes | docs |
| [sflowtool](https://github.com/sflow/sflowtool/blob/master/README.md) | 2,4,5 | `sampledPacketSize` `1014`, `66`; `statsSamplingInterval` `20`, `30`; `ifInOctets` `18176791`; `ifOutOctets` `40077590`; `ifSpeed` `0`; `sampling_rate` `80` | docs |

## Unit columns

Only SNMP’s `entPhySensorUnitsDisplay` is an explicit display-unit column; RFC 3433 says free text and gives no examples. `entPhySensorType` is a unit enum (`celsius(8)`, `watts(6)`, `percentRH(9)`, `rpm(10)`); `entPhySensorScale` and `entPhySensorPrecision` are separate exponent/decimal columns, not unit strings. `hrStorageAllocationUnits` is not a column of unit strings: it is an integer number of bytes per allocation (`UNITS "Bytes"`), [RFC 2790](https://www.rfc-editor.org/rfc/rfc2790.txt).

## False positives

UniFi `status` values `ok`/`error` are not units; `speedtest_status` `Success` is not a speed; `speed`/`max_speed` are numeric measurements, not unit strings. mtr `Jttr`/`Javg`/`Jmax`/`Jint` are measurements (ms), not unit columns; mtr `psize` is packet size in bytes and may use `"rand(%d-%d)"`. NetFlow `SAMPLING_INTERVAL` is a ratio (one in N), not time; nfdump `Flows` is a count. SNMP `entPhySensorType` also includes `truthvalue(12)`, not a physical unit.

## Temperatures

pfSense explicitly prints Celsius as trailing `C` (`46.0C`, `22.5C`); ACPI docs say unlabelled writes are Kelvin, and show `72.5F` only as prose equivalence. SNMP uses enum `celsius(8)`, no `°`, `temp_c` or `tempF` found here. No explicit temperature-difference marker found; pfSense `RTTsd` is latency deviation, not temperature.

## Surprises

- Ookla machine speeds are **bytes/s**, data **bytes**, durations **ms**, loss **percent**; `--unit` does not change machine output. iperf3 and nfdump are **bits/s**; `speedtest-cli` Python is also **bits/s**. Ookla CSV `download`/`upload` do not say which; look up the format.
- mtr CSV is comma-separated in current source but semicolon-separated in the old Debian manual example; `Loss%` becomes `Loss` in XML. SmokePing RRD stores raw loss count, not percent, and RTT in seconds; charts render ms and percentage separately.
