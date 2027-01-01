// Scores answers/<sheet>-<run>.json. `node score.mjs` for tables, `node score.mjs all` for every question.
import { readFileSync, existsSync } from 'node:fs';
import { QUESTIONS } from './questions.mjs';
import { SHEET } from './sheets.mjs';
const ORDER = [
    'draft',
    'change',
    'calendar',
    'compare',
    'order',
    'all',
    'weeks',
    'dated',
    'final',
    'rounded',
    'months',
    'steps',
  ],
  sheetOf = Object.fromEntries(Object.entries(SHEET).map(([s, a]) => [a, s]));
const norm = (s) =>
  s
    .toLowerCase()
    .replace(/[^a-z0-9_]+/g, ' ')
    .trim();
const secs = (s) => {
  const p = s
    .match(/\d+(?::\d+)+/)?.[0]
    .split(':')
    .map(Number);
  return p ? p.reduce((t, x) => t * 60 + x, 0) : NaN;
};
const num = (s) =>
  parseFloat(
    s
      .replace(/,/g, '')
      .replace('−', '-')
      .match(/-?\d+(\.\d+)?/)?.[0],
  );
export function mark(a, s) {
  if (s == null) return '-';
  s = String(s).trim();
  if (/can.?t tell/i.test(s)) return '?';
  if (a.type === 'date') return s.includes(a.truth) ? '✓' : '✗';
  if (a.type === 'choice')
    return norm(s) === norm(a.truth) || (!a.of.length && norm(s).includes(norm(a.truth))) ? '✓' : '✗';
  const v = a.type === 'length' ? secs(s) : num(s);
  return Math.abs(v - a.truth) <= (a.type === 'points' ? a.off : (Math.abs(a.truth) * a.off) / 100) + 1e-9
    ? '✓'
    : '✗';
}
const answers = Object.fromEntries(
  ORDER.map((a) => [
    a,
    [1, 2, 3].map((r) => {
      const u = new URL(`answers/${sheetOf[a]}-${r}.json`, import.meta.url);
      return existsSync(u) ? JSON.parse(readFileSync(u, 'utf8')) : {};
    }),
  ]),
);
const rows = Object.entries(QUESTIONS).flatMap(([c, qs]) =>
  qs.map(([kind, q, a], i) => ({
    id: `${c}-${i + 1}`,
    c,
    kind,
    q,
    a,
    m: Object.fromEntries(ORDER.map((x) => [x, answers[x].map((r) => mark(a, r[`${c}-${i + 1}`]))])),
  })),
);
const table = (by, rs = rows) => {
  const g = Object.groupBy(rs, (r) => r[by]);
  console.log(`\n${by.padEnd(14)} n  ${ORDER.map((o) => o.padEnd(11)).join('')}(right/wrong/can't tell, %)`);
  for (const [k, v] of [...Object.entries(g), ['all', rs]])
    console.log(
      k.padEnd(14),
      String(v.length).padEnd(2),
      ORDER.map((o) => {
        const m = v.flatMap((r) => r.m[o]).filter((x) => x !== '-'),
          p = (x) => Math.round((m.filter((y) => y === x).length / m.length) * 100);
        return `${p('✓')}/${p('✗')}/${p('?')}`.padEnd(11);
      }).join(''),
    );
};
table('c');
table('kind');
console.log(`\n${''.padEnd(13)}${ORDER.map((o) => o.padEnd(9)).join('')}`);
for (const r of rows) {
  if (process.argv[2] !== 'all' && new Set(ORDER.flatMap((o) => r.m[o])).size === 1) continue;
  console.log(
    r.id.padEnd(13) + ORDER.map((o) => r.m[o].join('').padEnd(9)).join(''),
    `${r.q.slice(0, 80)} => ${typeof r.a.truth === 'number' ? +r.a.truth.toFixed(1) : r.a.truth}`,
  );
  if (process.argv[2] === 'all')
    for (const o of ORDER) console.log('   ', o.padEnd(9), answers[o].map((x) => x[r.id]).join(' | '));
}
