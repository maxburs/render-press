// Compares the approaches over every theme: at 7, 8 and 10 colors, how close
// legend neighbors are, and how many colors each can make. Takes a minute.
//
//   node measure.ts

import * as A from "./approaches.ts";
import { type Rgb, type Vision, ciede2000, distanceFor, oklch } from "./color.ts";
import { collection } from "./themes.ts";
import { MIN_DISTANCE, closest, pick, six, tableau } from "./today.ts";

const all = collection();
const q = (xs: number[], p: number) => [...xs].sort((a, b) => a - b)[Math.floor(p * (xs.length - 1))] ?? NaN;
const f = (x: number, digits = 3) => x.toFixed(digits).replace(/^0/, "");
const pct = (n: number) => `${Math.round((100 * n) / all.length)}%`.padStart(4);

const list: [string, A.Approach][] = [
  ["bright", A.brights],
  ["shades", A.shades],
  ["gaps", A.gaps],
  ["glasbey-like", A.optimizer],
  ["any sRGB", A.unbounded],
  ["in between", A.between],
  ["matched", A.match],
  ["hybrid", A.hybrid],
];

/** How close the nearest pair with an added color in it comes. */
const added = (colors: Rgb[], from: number, d: (a: Rgb, b: Rgb) => number) => {
  let best = Infinity;
  for (let i = from; i < colors.length; i++)
    for (let j = 0; j < i; j++) best = Math.min(best, d(colors[i]!, colors[j]!));
  return best;
};

for (const [title, start] of [
  ["Keeping today's rule: any clash among the six is a fallback", (s: Rgb[]) => (closest(s) >= MIN_DISTANCE ? s : [])],
  ["Leaving out a hue that clashes with an earlier one", A.distinct],
] as const) {
  console.log(`\n# ${title}`);
  for (const count of [7, 8, 10]) {
    console.log(
      `\n${count} colors     give up | added's nearest p5 p50, CIEDE2000 p5 p50 | all themes with it ≥.06 ≥.08 | deutan p50, protan p50 | moved from theme's L p50 p90 | nearest is red or green, within 25° and .12`,
    );
    for (const [name, approach] of list) {
      const sets = all.flatMap((t) => {
        const base = start(six(t)).slice(0, count);
        if (base.length < 3) return [];
        const colors = [...base, ...approach(t, base, count - base.length)];
        return colors.length === count ? [{ t, base, colors }] : [];
      });
      const near = (vision: Vision) => sets.map((s) => added(s.colors, s.base.length, (a, b) => distanceFor(a, b, vision)));
      const n = near("normal");
      const de = sets.map((s) => added(s.colors, s.base.length, ciede2000));
      const moved: number[] = [];
      let mistaken = 0;
      for (const s of sets) {
        const tune = A.tuned(s.base);
        const signs = [pick(s.t, 1), pick(s.t, 2)];
        const fresh = s.colors.slice(s.base.length);
        for (const c of fresh) moved.push(Math.abs(oklch(c)[0] - tune(oklch(c)[2])[0]));
        if (fresh.some((c) => signs.some((r) => distanceFor(c, r, "normal") < 0.12 && A.hueApart(oklch(c)[2], oklch(r)[2]) < 25)))
          mistaken++;
      }
      console.log(
        name.padEnd(18),
        String(all.length - sets.length).padStart(4), pct(all.length - sets.length),
        "|", f(q(n, 0.05)), f(q(n, 0.5)), " ", f(q(de, 0.05), 1), f(q(de, 0.5), 1),
        "|", pct(n.filter((x) => x >= 0.06).length), pct(n.filter((x) => x >= 0.08).length),
        "|", f(q(near("deutan"), 0.5)), f(q(near("protan"), 0.5)),
        "|", f(q(moved, 0.5), 2), f(q(moved, 0.9), 2),
        "|", pct(mistaken),
      );
    }
    const t10 = all.map((t) => tableau(t).slice(0, count));
    const n = t10.map((c) => added(c, 6, (a, b) => distanceFor(a, b, "normal")));
    console.log("tableau".padEnd(18), "   0   0% |", f(q(n, 0.05)), f(q(n, 0.5)), " ", f(q(t10.map((c) => added(c, 6, ciede2000)), 0.05), 1), f(q(t10.map((c) => added(c, 6, ciede2000)), 0.5), 1),
      "|", pct(n.filter((x) => x >= 0.06).length), pct(n.filter((x) => x >= 0.08).length),
      "|", f(q(t10.map((c) => added(c, 6, (a, b) => distanceFor(a, b, "deutan"))), 0.5)), f(q(t10.map((c) => added(c, 6, (a, b) => distanceFor(a, b, "protan"))), 0.5)));
  }
}

const start = (t: (typeof all)[number]) => A.distinct(six(t));
console.log("\n# Next to each other in the legend, at 10 colors: closest pair p5 p50, normal | deutan | protan");
const neighbors = (colors: Rgb[], vision: Vision) =>
  Math.min(...colors.slice(1).map((c, i) => distanceFor(c, colors[i]!, vision)));
const ten: [string, (t: (typeof all)[number]) => Rgb[]][] = [
  ...list.map(([name, approach]) => [name, (t: (typeof all)[number]) => [...start(t), ...approach(t, start(t), 10 - start(t).length)]] as [string, (t: (typeof all)[number]) => Rgb[]]),
  ["tableau", tableau],
];
for (const [name, make] of ten) {
  const sets = all.map(make).filter((c) => c.length === 10);
  console.log(name.padEnd(18), (["normal", "deutan", "protan"] as const).map((v) => { const n = sets.map((c) => neighbors(c, v)); return `${f(q(n, 0.05))} ${f(q(n, 0.5))}`; }).join(" | "));
}

console.log("\n# Colors in all before each runs out, asked for 24: share of themes that reach 10, 12, 14, 16, 20, 24 | closest pair p50 at 12, 16");
for (const [name, approach] of list) {
  const sets = all.map((t) => [...start(t), ...approach(t, start(t), 24 - start(t).length)]);
  const at = (n: number) => { const some = sets.filter((c) => c.length >= n); return some.length ? f(q(some.map((c) => closest(c.slice(0, n))), 0.5)) : "–"; };
  console.log(name.padEnd(18), [10, 12, 14, 16, 20, 24].map((n) => pct(sets.filter((c) => c.length >= n).length)).join(" "), "|", at(12), at(16));
}

const whole = (add: A.Approach, count: number) => (t: (typeof all)[number]) => {
  const base = start(t).slice(0, count);
  return [...base, ...add(t, base, count - base.length)];
};
const contenders: [string, A.Approach][] = [
  ["hybrid", A.hybrid],
  ["matched", A.match],
  ["glasbey-like", A.optimizer],
];
console.log(`\n# Themes that fall back, by colors needed: today | ${contenders.map(([name]) => name).join(" | ")}`);
for (let n = 2; n <= 10; n++) {
  const today = all.filter((t) => n > 6 || closest(six(t).slice(0, n)) < MIN_DISTANCE).length;
  const counts = contenders.map(([, add]) => all.filter((t) => start(t).length < 3 || whole(add, n)(t).length < n).length);
  console.log(String(n).padStart(2), [today, ...counts].map((c) => `${c} ${pct(c)}`).join(" | "));
}

console.log("\n# Closest pair in the whole chart, the theme's own colors included, p5 p50: normal | deutan | protan | tritan");
const sets: [string, (t: (typeof all)[number]) => Rgb[], number][] = [["the theme's own hues", start, 3]];
for (const n of [7, 8, 10]) {
  for (const [name, add] of contenders) sets.push([`${name}, ${n}`, whole(add, n), n]);
  sets.push([`tableau, ${n}`, (t) => tableau(t).slice(0, n), n]);
}
for (const [name, make, n] of sets) {
  const charts = all.map(make).filter((c) => c.length >= n);
  console.log(name.padEnd(22), (["normal", "deutan", "protan", "tritan"] as const).map((v) => { const d = charts.map((c) => closest(c, (a, b) => distanceFor(a, b, v))); return `${f(q(d, 0.05))} ${f(q(d, 0.5))}`; }).join(" | "));
}

console.log("\n# Where the hybrid leaves matched: themes, by the number of the first color that differs, up to 10 | same ten | fall back | added's nearest at 10, p5 p50");
const ten10 = (add: A.Approach) => all.map((t) => (start(t).length < 3 ? [] : whole(add, 10)(t)));
const plain = ten10(A.match);
for (const least of [0.06, 0.07, 0.08, 0.1]) {
  const made = ten10(A.hybridAt(least));
  const leaves = made.map((c, i) => c.findIndex((x, j) => String(x) !== String(plain[i]![j])) + 1);
  const full = all.flatMap((t, i) => (made[i]!.length === 10 ? [added(made[i]!, start(t).length, (a, b) => distanceFor(a, b, "normal"))] : []));
  console.log(least, [4, 5, 6, 7, 8, 9, 10].map((n) => `${n}: ${leaves.filter((l) => l === n).length}`).join(", "), "|", made.filter((c, i) => c.length === 10 && leaves[i] === 0).length, "|", all.length - full.length, "|", f(q(full, 0.05)), f(q(full, 0.5)));
}
