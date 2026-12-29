# Networks

## Sources

| Source | Mark | Start column and value | Code | Unit location/unit | End: kind, column, value | Other times in row |
|---|---|---|---|---|---|---|
| [tshark output in Zeek manual](https://docs.zeek.org/en/current/reference/logs/conn.html) | seen | `frame.time_relative=17.461008000` | O | values: `seconds`; [field docs](https://www.wireshark.org/docs/dfref/f/frame.html) | next packet; `frame.time_delta=0.000309000` is previous gap, not end | `frame.time_epoch=1591367999.512593000`; `frame.time=Jun 5, 2020 14:39:59.512593000 UTC` |
| [Wireshark Conversations](https://www.wireshark.org/docs/wsug_html_chunked/ChStatConversations.html) | described | `Rel Start`: none seen | O | docs: seconds | length: `Duration`, none seen | `Abs Start`: time-of-day |
| [Wireshark time formats](https://www.wireshark.org/docs/wsug_html_chunked/ChWorkTimeFormatsSection.html) | described | `Time` display: `01:02:03.123456` (documented example) | D | values: clock, seconds precision | next packet; none seen | same format offers `123.123456` relative and `1234567890.123456` epoch |
| [Zeek conn.log](https://docs.zeek.org/en/current/reference/logs/conn.html) | seen | `ts=1591367999.305988` | U | docs: Unix seconds | length: `duration=0.06685185432434082` | `history=Dd`; no end column |
| [NetFlow v9](https://www.rfc-editor.org/rfc/rfc3954.txt) | described | `FIRST_SWITCHED`: none seen | M | docs: milliseconds since boot | end: `LAST_SWITCHED`, none seen | header `sysUpTime`, `UNIX Secs` |
| [IPFIX absolute fields](https://www.iana.org/assignments/ipfix/ipfix-information-elements.csv) | described | `flowStartMilliseconds`: none seen | U | name: milliseconds; [Unix epoch](https://www.rfc-editor.org/rfc/rfc7011.txt) | end: `flowEndMilliseconds`, none seen | `flowStartSeconds`/`flowEndSeconds`; `flowDurationMilliseconds` |
| [IPFIX micro/nanosecond fields](https://www.rfc-editor.org/rfc/rfc7011.txt) | described | `flowStartMicroseconds`: none seen | X | name: unit; docs: NTP epoch 1900 | end: `flowEndMicroseconds`, none seen | `flowStartNanoseconds`/`flowEndNanoseconds` |
| [IPFIX boot-relative fields](https://www.iana.org/assignments/ipfix/ipfix-information-elements.csv) | described | `flowStartSysUpTime`: none seen | M | docs: milliseconds since device restart | end: `flowEndSysUpTime`, none seen | `systemInitTimeMilliseconds` (absolute) |
| [IPFIX export-relative fields](https://www.rfc-editor.org/rfc/rfc7011.txt) | described | `flowStartDeltaMicroseconds`: none seen | X | name: microseconds; negative offset from message Export Time | end: `flowEndDeltaMicroseconds`, none seen | message `Export Time` (Unix seconds) |
| [GoFlow2 JSON](https://github.com/netsampler/goflow2#readme) | seen | `time_flow_start_ns=1681583295157626000` | U | name: nanoseconds; [schema](https://github.com/netsampler/goflow2/blob/main/pb/flow.proto) | end: `time_flow_end_ns=1681583295157626000` | `time_received_ns=1681583295157626000`; `type=SFLOW_5` |
| [curl -w](https://josephscott.org/blog/2011/10/timing-details-with-curl/) | seen | `time_starttransfer=0.092` (first response byte) | O | docs: seconds | length: `time_total=0.164` | `time_namelookup=0.001`; `time_connect=0.037`; `time_pretransfer=0.037`; `time_appconnect=0.000` |
| [HAProxy logs](https://www.haproxy.org/download/1.8/doc/configuration.txt) | seen | `request_date=06/Feb/2009:12:14:14.655` | T | values: date/time; timer units in docs: ms | length: `Ta=109` (HTTP); `Tt=5007` (TCP example) | `TR=10`, `Tw=0`, `Tc=30`, `Tr=69` |
| [Envoy access log](https://www.envoyproxy.io/docs/envoy/latest/configuration/observability/access_log/usage) | seen | `%START_TIME%=[2016-04-15T20:17:00.310Z]` | T | values: datetime; `%DURATION%` docs: ms | length: `%DURATION%=226` (default format); JSON example `duration=123` | [operator docs](https://www.envoyproxy.io/docs/envoy/latest/configuration/advanced/substitution_formatter): `%REQUEST_DURATION%`, `%RESPONSE_DURATION%` |
| [NGINX ingress fixture](https://github.com/elastic/beats/blob/main/filebeat/module/nginx/ingress_controller/test/test.log) | seen | `$time_local=07/Feb/2020:11:48:51 +0000` | T | values: date/time; [parsed durations](https://github.com/elastic/beats/blob/main/filebeat/module/nginx/ingress_controller/test/test.log-expected.json) docs: seconds | length: `$request_time=0.001`; upstream `0.000` | parsed `nginx.ingress_controller.http.request.time=0.001`; `nginx.ingress_controller.upstream.response.time=0.0` |
| [Suricata EVE flow](https://docs.suricata.io/en/latest/output/eve/eve-json-format.html) | seen | `flow.start=2023-09-18T06:13:33.324862+0000` | T | values: datetime; `age` docs: seconds | end: `flow.end=2023-09-18T06:14:13.752399+0000`; `age=40` | `timestamp=2023-09-18T06:13:21.216460+0000` (earlier than start); `state=closed` |

## Numbers with a unit in the name

GoFlow2 `time_flow_start_ns`/`time_flow_end_ns` are Unix nanoseconds. IPFIX `flowStartSeconds`/`flowEndSeconds` and `flowStartMilliseconds`/`flowEndMilliseconds` are Unix; `flowStartMicroseconds`/`flowEndMicroseconds` and nanosecond equivalents are NTP-epoch. `flowStartSysUpTime`/`flowEndSysUpTime` are boot-relative milliseconds (arbitrary); `flowStartDeltaMicroseconds`/`flowEndDeltaMicroseconds` are negative offsets from message export time, encoded unsigned; `flowDurationMilliseconds`/`flowDurationMicroseconds` are lengths. `systemInitTimeMilliseconds` is Unix. No raw IPFIX values seen.

## Lengths of spans and runs

Zeek examples: `0.06685185432434082`, `0.25411510467529297`, `6.437546968460083` s; capture total none seen. HAProxy examples: `+30`, `109`, `6723`, `6870`, `8490`, `50001` ms (not dataset extrema). curl: `0.164` s total. Envoy: `226` ms; separate JSON: `123` ms. Suricata: `40` s; separate Netflow example `age=0`. [Zeek HTTP pcap](https://github.com/zeek/zeek/blob/master/testing/btest/Traces/http/docker-http-upgrade.pcap): 200 packets; gaps `1`–`5,621,643` µs; run `31.224587` s (read directly).

## Unfinished or missing

Zeek `duration` is optional: default JSON omits it; ASCII unset is `-` ([writer](https://github.com/zeek/zeek/blob/master/scripts/base/frameworks/logging/writers/ascii.zeek)). HAProxy `-1`: phase never happened; `+30`: `Ta` stopped at logging and will be larger. Envoy unset: `-` in text, `null` in standalone JSON; configured omission possible. NGINX ingress: `-` for unavailable upstream fields, `0.000` for measured zero. IPFIX/NetFlow missing values: none seen.

## What the rules get wrong

- **1/2/4:** GoFlow2 `time_flow_start_ns=1681583295157626000` and `time_flow_end_ns` are Unix, but would be picked as offsets; chart: near `1.68e18`, not 2023. `time_received_ns` also looks like an offset by rule 2.
- **1/4:** `frame.time_relative=17.461008000` has no unit in its name; `Rel Start` also lacks a unit, is not a recognized start word, and has no end column; both need flags. `frame.time_epoch` likewise lacks a unit despite `epoch`.
- **1/2/5:** `flowStartSysUpTime`/`flowEndSysUpTime` lack explicit units and are boot-relative; chart: meaningless large labels unless converted using `systemInitTimeMilliseconds`. IPFIX micro/nano names contain units but not `unix`/`epoch`; rule 2 calls them offsets despite the NTP epoch. Delta fields require message Export Time and sign reversal.
- **1/4:** curl `time_starttransfer=0.092` is an offset to first byte, not a start; `time_total=0.164` is a length. HAProxy `request_date` is not named like a start and `Ta`/`Tt` lack units; automatic phase plotting fails. `-1` is not a negative duration.
- **3/6:** Suricata `flow.start`/`flow.end` are datetime pairs; separate `timestamp=…06:13:21…` is event time, not an alternative start/end. Empty ends as unfinished: none seen.

## Surprises

- Wireshark references reset relative time for subsequent packets; `Rel Start` tracks the first captured packet, not necessarily a flow’s first. `Abs Start` is time of day.
- Zeek `duration` excludes trailing nonproductive TCP packets after a direction closes (e.g. final ACK); `ts` is first packet, not log-write time.
- Suricata `flow.start`/`flow.end` are nested JSON keys. No `C` clock-form offsets seen.
