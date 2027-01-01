import { execFileSync } from 'node:child_process';
const R = 'target/debug/render';
export const O = {};
const FULL = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];
const WORD = { ms: 'millisecond', s: 'second', min: 'minute', h: 'hour', d: 'day' };
const u = (n, w) => (O.words ? `${n} ${WORD[w]}${n === '1' || n === 1 ? '' : 's'}` : `${n} ${w}`);
const MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const MANY = 10,
  ALL = 100,
  DEEP = 3;
let FEW = 0;
const parts = (ms, zone) =>
  Object.fromEntries(
    new Intl.DateTimeFormat('en-GB', {
      timeZone: zone?.name ?? 'UTC',
      year: 'numeric',
      month: 'numeric',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      hourCycle: 'h23',
    })
      .formatToParts(ms)
      .map((p) => [p.type, p.value]),
  );
const day = (p, y) => `${(O.words ? FULL : MON)[p.month - 1]} ${+p.day}${y ? ', ' + p.year : ''}`;
function clock(zone, all) {
  const ps = all.map((ms) => parts(ms, zone));
  const dates = ps.every((p) => p.hour === '00' && p.minute === '00' && p.second === '00');
  const secs = Math.max(...all) - Math.min(...all) < 36e5;
  const oneDay = new Set(ps.map((p) => day(p, true))).size === 1;
  const oneYear = new Set(ps.map((p) => p.year)).size === 1;
  const t = (p) => `${p.hour}:${p.minute}${secs ? ':' + p.second : ''}`;
  const at = (ms) => {
    const p = parts(ms, zone);
    return dates ? day(p, !oneYear) : oneDay ? t(p) : `${day(p, !oneYear)} ${t(p)}`;
  };
  return {
    at,
    on: dates ? 'on' : 'at',
    range: (a, b) => {
      const [p, q] = [parts(a, zone), parts(b, zone)];
      if (dates) return `${day(p, p.year !== q.year)} to ${day(q, true)}`;
      if (day(p, true) === day(q, true)) return `${day(p, true)}, ${t(p)} to ${t(q)}`;
      return p.year === q.year
        ? `${day(p)} ${t(p)} to ${day(q)} ${t(q)}, ${q.year}`
        : `${day(p, true)} ${t(p)} to ${day(q, true)} ${t(q)}`;
    },
  };
}
const num = (v) =>
  Number(Number.isInteger(v) ? v : v.toPrecision(4)).toLocaleString('en-US', { maximumFractionDigits: 6 });
function dur(ms) {
  if (ms < 1000) return u(num(+ms.toPrecision(3)), 'ms');
  const us = [
    ['d', 864e5],
    ['h', 36e5],
    ['min', 6e4],
    ['s', 1e3],
  ];
  let i = us.findIndex(([, n]) => ms >= n),
    out = [];
  if (us[i][0] === 's') return u(num(+(ms / 1e3).toPrecision(3)), 's');
  let r = Math.round(ms / us[i + 1][1]) * us[i + 1][1];
  for (const [n, s] of us.slice(i, i + 2)) {
    const k = Math.floor(r / s);
    r -= k * s;
    if (k) out.push(u(k, n));
  }
  return out.join(' ');
}
const MS = { ns: 1e-6, us: 1e-3, µs: 1e-3, ms: 1, s: 1e3, min: 6e4, h: 36e5, day: 864e5 };
const val = (y) => (v) =>
  y.kind === 'duration'
    ? v
      ? dur(v * MS[y.unit ?? 'ms'])
      : '0'
    : y.kind === 'percent' || y.unit === '%'
      ? num(v) + '%'
      : y.unit
        ? `${num(v)} ${y.unit}`
        : num(v);
const tz = (z) => (z?.name && z.name !== 'UTC' ? `, ${z.name} time` : z?.name ? ', UTC' : '');
const plural = (n, w) => `${num(n)} ${w}${n === 1 ? '' : 's'}`;
const list = (xs) => (xs.length < 2 ? xs.join('') : xs.slice(0, -1).join(', ') + ' and ' + xs.at(-1));

const round = (m, pts) =>
  O.three
    ? +m.toPrecision(3)
    : pts.every((p) => Number.isInteger(p[1])) && Math.abs(m) >= 100
      ? Math.round(m)
      : +m.toPrecision(4);
function series(name, pts, v, x, on, ordered, gaps) {
  if (pts.length <= FEW) return `${name}: ${pts.map(([a, b]) => `${v(b)} ${on} ${x(a)}`).join(', ')}.`;
  const lo = pts.reduce((m, p) => (p[1] < m[1] ? p : m)),
    hi = pts.reduce((m, p) => (p[1] > m[1] ? p : m));
  if (lo[1] === hi[1]) return `${name}: ${v(lo[1])} throughout.`;
  const at = (p) => (typeof p[0] === 'object' ? p[0].position : p[0]),
    a = at(pts[0]),
    b = at(pts.at(-1));
  const cuts = CUTS.edges,
    names = CUTS.names;
  const inside = cuts
    .slice(0, -1)
    .map((e, i) => pts.filter((p) => at(p) >= e && at(p) < cuts[i + 1]).map((p) => p[1]));
  const avg = (f) => round(f.reduce((x, y) => x + y, 0) / f.length, pts);
  const means = inside.map((f, i) => (f.length ? v(avg(f)) : 'none') + (names ? ' ' + names[i] : ''));
  const ends = inside.filter((f) => f.length).map(avg),
    c = Math.round((ends.at(-1) / ends[0] - 1) * 100);
  const change =
    O.change && ends[0] > 0
      ? c
        ? `, ${c > 0 ? 'up' : 'down'} ${Math.abs(c)}% from first to last`
        : ', the same at the start and the end'
      : '';
  return (
    `${name}: ` +
    (ordered
      ? `${O.order ? `average ${v(round(pts.reduce((t, q) => t + q[1], 0) / pts.length, pts))}; in parts ` : 'averages '}${list(means)}${change}. Lowest ${v(lo[1])} ${on} ${x(lo[0])}, highest ${v(hi[1])} ${on} ${x(hi[0])}.`
      : `lowest ${v(lo[1])} ${on} ${x(lo[0])}, highest ${v(hi[1])} ${on} ${x(hi[0])}.`) +
    (gaps ? ` ${plural(gaps, 'gap')}.` : '')
  );
}
export let CUTS = {};
const DAY = 864e5,
  MONTH = 30.44 * DAY;
// The steps of render's time axis.
const STEPS = [
  ...[1, 2, 5, 10, 15, 30].map((n) => [n * 1e3, 'second']),
  ...[1, 2, 5, 10, 15, 30].map((n) => [n * 6e4, 'minute']),
  ...[1, 2, 3, 6, 12].map((n) => [n * 36e5, 'hour']),
  ...[1, 2].map((n) => [n * DAY, 'day']),
  [7 * DAY, 'week'],
  ...[1, 2, 3, 6, 12, 24, 60, 120].map((n) => [n * MONTH, 'month']),
];
function cut(a, b, zone) {
  const equal = [0, 1, 2, 3, 4].map((i) => a + ((b - a) / 5) * i);
  if (O.cut === 'weeks' && O.dates) {
    const w = b - a >= 35 * DAY ? 7 : b - a >= 5 * DAY ? 1 : 0,
      off = (ms) => {
        const p = parts(ms, zone);
        return (
          Date.UTC(+p.year, p.month - 1, +p.day, +p.hour, +p.minute, +p.second) - Math.floor(ms / 1000) * 1000
        );
      };
    if (w) {
      const p = parts(a, zone),
        first = Date.UTC(+p.year, p.month - 1, +p.day),
        starts = equal.map((e) => first + Math.round((e - a) / DAY / w) * w * DAY);
      return (CUTS = {
        edges: starts.map((s, i) => (i ? s - off(s) : a)).concat(b + 1),
        starts: list(starts.map((s) => day(parts(s, { name: 'UTC' })))),
      });
    }
  }
  if (O.cut === 'weeks') {
    const w = b - a >= 35 * DAY ? 7 * DAY : b - a >= 5 * DAY ? DAY : 0;
    if (w)
      return (CUTS = {
        edges: equal.map((e) => a + Math.round((e - a) / w) * w).concat(b + 1),
        how:
          w === DAY
            ? 'five parts of that time, in order, cut at whole days'
            : 'five parts of that time, in order, cut at whole weeks',
      });
  }
  if (O.cut === 'steps') {
    const local = (ms) => {
      const p = parts(ms, zone);
      return Date.UTC(+p.year, p.month - 1, +p.day, +p.hour, +p.minute, +p.second);
    };
    const near = (n) => Math.abs(Math.log(Math.max(0.5, (b - a) / n) / 4));
    const [n, unit] = STEPS.reduce((m, s) => (near(s[0]) < near(m[0]) ? s : m));
    const floor = (t) => {
      const d = new Date(t);
      if (unit === 'month') {
        const k = d.getUTCFullYear() * 12 + d.getUTCMonth(),
          size = Math.round(n / MONTH);
        return Date.UTC(Math.floor((k - (k % size)) / 12), (k - (k % size)) % 12, 1);
      }
      // 1970-01-05 was a Monday.
      return unit === 'week' ? Math.floor((t - 4 * DAY) / n) * n + 4 * DAY : Math.floor(t / n) * n;
    };
    const keys = [];
    for (let t = a; ; t = Math.min(b, t + n / 8)) {
      const k = floor(local(t));
      if (keys.at(-1) !== k) keys.push(k);
      if (t === b) break;
    }
    const at = clock({ name: 'UTC' }, [local(a), local(b)]).at;
    const midnight = n >= DAY;
    return (CUTS = {
      edges: keys.map((k, i) => (i ? k + (a - local(a)) + (local(a) - a - (local(k) - k)) : a)).concat(b + 1),
      names: Math.round(n / MONTH) === 1 ? keys.map((k) => 'in ' + FULL[new Date(k).getUTCMonth()]) : null,
      starts: list(
        keys
          .map((k, i) => (i ? k : local(a)))
          .map((k) => (midnight ? day(parts(k, { name: 'UTC' })) : at(k))),
      ),
      step: n,
    });
  }
  if (O.cut === 'calendar') {
    const start = (ms, step) => {
      const p = parts(ms, zone),
        d = Date.UTC(+p.year, p.month - 1, step === 'month' ? 1 : +p.day);
      return step === 'week' ? d - ((new Date(d).getUTCDay() + 6) % 7) * DAY : d;
    };
    for (const step of ['month', 'week']) {
      const keys = [];
      for (let t = a; t <= b; t += DAY / 4) {
        const k = start(t, step);
        if (keys.at(-1)?.[0] !== k) keys.push([k, t]);
      }
      if (keys.length >= 3) {
        const offs = (ms) => {
          const p = parts(ms, zone);
          return (
            Date.UTC(+p.year, p.month - 1, +p.day, +p.hour, +p.minute, +p.second) -
            Math.floor(ms / 1000) * 1000
          );
        };
        return (CUTS = {
          edges: keys.map(([k], i) => (i ? k - offs(k) : a)).concat(b + 1),
          names: step === 'month' ? keys.map(([k]) => 'in ' + FULL[new Date(k).getUTCMonth()]) : null,
          how:
            step === 'month'
              ? null
              : `each calendar week, in order, the first starting on ${day(parts(a, zone))} and the rest on Mondays, the last on ${day(parts(keys.at(-1)[0], { name: 'UTC' }))}`,
        });
      }
    }
  }
  return (CUTS = { edges: equal.concat(b + 1), how: null });
}
const explain = (out, from, time) => {
  if ((O.cut === 'calendar' || (O.cut === 'steps' && CUTS.names)) && O.order) {
    if (out.slice(from).some((l) => /: average/.test(l)))
      out.splice(
        from,
        0,
        'Lines go from the highest average to the lowest.' + (CUTS.how ? ` Parts are ${CUTS.how}.` : ''),
      );
    return;
  }
  if (CUTS.names) return;
  if (CUTS.starts) {
    if (out.slice(from).some((l) => /: average/.test(l)))
      out.splice(
        from,
        0,
        O.order
          ? `Lines go from the highest average to the lowest. The ${O.cut === 'steps' ? '' : 'five '}parts of that time start ${O.cut === 'steps' && CUTS.step < DAY ? 'at' : 'on'} ${CUTS.starts}.`
          : `Averages are for five parts of that time, starting on ${CUTS.starts}.`,
      );
    return;
  }
  if (CUTS.how) {
    if (out.slice(from).some((l) => l.includes(': averages ')))
      out.splice(from, 0, `Averages${O.compare ? ' below' : ''} are for ${CUTS.how}.`);
    return;
  }
  if (out.slice(from).some((l) => /: average/.test(l)))
    out.splice(
      from,
      0,
      O.order
        ? `Lines go from the highest average to the lowest. Parts are five equal parts of that ${time ? 'time' : 'range'}, in order.`
        : `Averages${O.compare ? ' below' : ''} are for five equal parts of that ${time ? 'time' : 'range'}, in order.`,
    );
};
export function describe(p) {
  const out = [];
  const sizes = p.lines
    ? p.lines.map((l) => l.segments.flat().length + l.dots.length)
    : p.groups
      ? p.groups[0].values.map((_, i) => p.groups.filter((g) => g.values[i] != null).length)
      : p.lanes
        ? p.lanes.map((l) => l.rows.flat().length)
        : [];
  FEW = sizes.filter((n) => n <= MANY).reduce((a, b) => a + b, 0) <= ALL ? MANY : 1;
  if (p.chart === 'linechart') {
    const all = p.lines.map((l) =>
      l.segments
        .flat()
        .concat(l.dots)
        .sort((a, b) => a[0] - b[0]),
    );
    const xs = all.flat().map((q) => q[0]);
    const [a, b] = [Math.min(...xs), Math.max(...xs)];
    const time = p.x.kind === 'datetime';
    const c = time ? clock(p.x.zone, xs) : { at: num, on: 'at', range: (a, b) => `${num(a)} to ${num(b)}` };
    const names = new Set(p.lines.map((l) => l.series));
    out.push(
      `Line chart of ${list(p.y.map((y) => y.column))}${p.x.column ? ` by ${p.x.column}` : ''}, ${c.range(a, b)}${tz(p.x.zone)}${p.by.length ? `, with ${plural(names.size, 'line')} by ${list(p.by)}` : ''}.`,
    );
    cut(a, b, p.x.zone);
    const nameOf = (l) =>
      [l.series, p.y.length > 1 ? p.y[l.measure].column : null].filter(Boolean).join(', ') ||
      p.y[l.measure].column;
    if (O.compare && p.lines.length > 1)
      for (const panel of p.panels) {
        const rows = p.lines
          .map((l, i) => [l, all[i].reduce((t, q) => t + q[1], 0) / all[i].length, all[i]])
          .filter(([l]) => panel.includes(l.measure))
          .sort((a, b) => b[1] - a[1]);
        if (rows.length > 1)
          out.push(
            `Averages over the whole time, highest first: ${list(rows.map(([l, m, pts]) => `${nameOf(l)} ${val(p.y[l.measure])(round(m, pts))}`))}.`,
          );
      }
    const from = out.length;
    const mean = (i) => all[i].reduce((t, q) => t + q[1], 0) / all[i].length,
      sorted = p.lines.map((l, i) => i);
    if (O.order) sorted.sort((i, j) => mean(j) - mean(i));
    for (const panel of p.panels)
      for (const m of panel)
        sorted.forEach((i) => {
          const l = p.lines[i];
          if (l.measure === m)
            out.push(
              series(
                [l.series, p.y.length > 1 ? p.y[m].column : null].filter(Boolean).join(', ') || p.y[m].column,
                all[i],
                val(p.y[m]),
                c.at,
                c.on,
                true,
                l.segments.length + l.dots.length - 1,
              ),
            );
        });
    explain(out, from, time);
  } else if (p.chart === 'barchart' || p.chart === 'columnchart') {
    const time = p.x_kind === 'datetime',
      n = p.groups.length;
    const c = time
      ? clock(
          p.zone,
          p.groups.map((g) => g.position),
        )
      : null;
    const x = (g) => (time ? c.at(g.position) : g.label);
    const ordered = time || p.x_kind === 'number';
    if (ordered) cut(p.groups[0].position, p.groups.at(-1).position, p.zone);
    out.push(
      `${p.chart === 'barchart' ? 'Bar' : 'Column'} chart of ${list(p.y.map((y) => y.column))} by ${p.x}${time ? `, ${c.range(p.groups[0].position, p.groups.at(-1).position)}${tz(p.zone)}` : `, ${n} categories`}${p.by.length ? `, with ${p.series.length} series by ${list(p.by)}` : ''}.`,
    );
    const S = Math.max(1, p.series.length);
    const from = out.length;
    for (const panel of p.panels)
      for (const m of panel)
        for (let s = 0; s < S; s++) {
          const pts = p.groups
            .map((g) => [g, g.values[p.series.length ? layout(p, s, m) : m]])
            .filter((q) => q[1] != null);
          const name = [p.series[s]?.label, p.y.length > 1 || !p.series.length ? p.y[m].column : null]
            .filter(Boolean)
            .join(', ');
          if (pts.length) out.push(series(name, pts, val(p.y[m]), x, time ? c.on : 'for', ordered));
        }
    explain(out, from, time);
  } else if (p.chart === 'timeline') {
    const spans = p.lanes.map((l) => l.rows.flat().sort((a, b) => a.start - b.start));
    const c = clock(
      p.zone,
      spans.flat().flatMap((s) => [s.start, s.end ?? p.domain[1]]),
    );
    out.push(
      `Timeline, ${c.range(...p.domain)}${tz(p.zone)}, with ${plural(p.lanes.length, 'lane')}${p.by.length ? ` by ${list(p.by)}` : ''}${p.color ? `, showing ${p.color}` : ''}.`,
    );
    p.lanes.forEach((l, i) => {
      const len = (s) => (s.end ?? p.domain[1]) - s.start,
        key = (s) => p.keys[s.key]?.value;
      const ss = spans[i];
      if (ss.length <= FEW) {
        out.push(
          `${l.name}: ${ss.map((s) => `${key(s) ?? 'busy'} from ${c.at(s.start)}${s.open ? ', still going' : ' to ' + c.at(s.end)}`).join('; ')}.`,
        );
        return;
      }
      const by = new Map();
      for (const s of ss) {
        const k = key(s) ?? 'span';
        const e = by.get(k) ?? [0, 0];
        by.set(k, [e[0] + 1, e[1] + len(s)]);
      }
      const ranked = [...by].sort((a, b) => b[1][1] - a[1][1]),
        states = ranked.slice(0, MANY),
        rest = ranked.slice(MANY);
      const top = ss.reduce((m, s) => (len(s) > len(m) ? s : m));
      const all = [...by].reduce((t, r) => t + r[1][1], 0),
        share = (t) => {
          if (!O.share) return '';
          const q = (t / all) * 100;
          return ` ${q < 1 ? 'under 1' : q > 99 && q < 100 ? 'over 99' : Math.round(q)}% of the time,`;
        };
      const last = ss.at(-1),
        ended = O.last
          ? ` Last: ${key(last) ?? 'a span'}, from ${c.at(last.start)}${last.open ? ', still going' : ' to ' + c.at(last.end)}.`
          : '';
      out.push(
        `${l.name}: ` +
          states
            .map(([k, [n, t]]) =>
              k === 'span'
                ? `${num(n)} spans, ${dur(t)} in all`
                : `${k}${share(t)} ${n === 1 ? 'once' : num(n) + ' times'}, ${dur(t)}${n === 1 ? '' : ' in all'}`,
            )
            .join('; ') +
          (rest.length
            ? `; ${num(rest.length)} more states, ${dur(rest.reduce((t, r) => t + r[1][1], 0))} in all`
            : '') +
          `. Longest: ${key(top) ? key(top) + ', ' : ''}${dur(len(top))}, from ${c.at(top.start)}.${ended}`,
      );
    });
  } else {
    const c = clock(
      p.zone,
      p.spans.flatMap((s) => [s.start, s.end ?? p.domain[1]]),
    );
    const len = (s) => (s.end ?? p.domain[1]) - s.start,
      key = (s) => p.keys[s.key]?.value;
    const depth = nest(p);
    const roots = p.spans.filter((s) => depth.get(s).level === 0);
    out.push(
      `Flame chart of ${plural(p.spans.length, 'span')} on ${Math.max(...[...depth.values()].map((d) => d.level)) + 1} levels, ${c.range(...p.domain)}${tz(p.zone)}.`,
    );
    for (const r of roots.slice(0, MANY)) {
      out.push(`${r.name}: ${dur(len(r))}${key(r) ? ', ' + key(r) : ''}.`);
      const kids = depth.get(r).kids;
      if (roots.length === 1)
        for (const k of [...kids]
          .sort((a, b) => len(b) - len(a))
          .slice(0, MANY)
          .sort((a, b) => a.start - b.start)) {
          const path = [];
          let n = k;
          while (depth.get(n).kids.length && path.length < DEEP) {
            n = depth.get(n).kids.reduce((m, s) => (len(s) > len(m) ? s : m));
            path.push(`${n.name}, ${dur(len(n))}`);
          }
          out.push(
            `${k.name}: ${dur(len(k))}, from ${c.at(k.start)}${key(k) ? ', ' + key(k) : ''}.${path.length ? ` Longest inside: ${path.join('; in that, ')}.` : ''}`,
          );
        }
    }
    const before = out.length;
    if (p.keys.length) {
      const n = new Map();
      for (const s of p.spans) if (key(s)) n.set(key(s), (n.get(key(s)) ?? 0) + 1);
      for (const [k, v] of n)
        out.push(
          v <= MANY
            ? `${k}: ${p.spans
                .filter((s) => key(s) === k)
                .map((s) => s.name)
                .join(', ')}.`
            : `${k}: ${v} spans.`,
        );
    }
    if (O.states) {
      const st = out.splice(before);
      out.splice(roots.length === 1 ? 2 : 1, 0, ...st);
    }
  }
  return out;
}
const layout = (p, s, m) => m * 1 + s * p.y.length;
function nest(p) {
  const info = new Map(p.spans.map((s) => [s, { kids: [], level: 0 }]));
  const level = (s) => (s.parent == null ? 0 : 1 + level(p.spans[s.parent]));
  for (const s of p.spans) {
    info.get(s).level = level(s);
    if (s.parent != null) info.get(p.spans[s.parent]).kids.push(s);
  }
  return info;
}
export function text(args, opts) {
  for (const k of Object.keys(O)) delete O[k];
  Object.assign(O, opts);
  const made = JSON.parse(execFileSync(R, [args[0], '--plan', ...args.slice(1)], { maxBuffer: 1e9 }));
  return [...describe(JSON.parse(made.plan)), ...made.warnings.map((w) => `Warning: ${w}.`)];
}
