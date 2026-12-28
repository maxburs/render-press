// How today's six colors and Tableau 10 do on every theme: how close the
// nearest pair is, also for color-blind viewers, how many themes fall back,
// and how the bright colors differ from the normal ones.
//
//   node baseline.ts

import { type Rgb, type Vision, contrast, distance, distanceFor, oklch, ciede2000, hex } from "./color.ts";
import { collection, known } from "./themes.ts";
import { closest, six, tableau, LINE_HUES, NAMES, TABLEAU, MIN_DISTANCE } from "./today.ts";
const all = collection();
console.log(all.length, "unique;", all.filter((t) => t.dark).length, "dark");
const q = (xs: number[], p: number) => [...xs].sort((a, b) => a - b)[Math.floor(p * (xs.length - 1))]!;
const show = (n: string, xs: number[]) => console.log(n.padEnd(26), [0, .01, .05, .1, .25, .5, .75].map((p) => q(xs, p).toFixed(3)).join("  "));
const visions: Vision[] = ["normal", "protan", "deutan", "tritan"];
for (const v of visions) {
  show(`six ${v}`, all.map((t) => closest(six(t), (a, b) => distanceFor(a, b, v))));
  for (const n of [6, 10]) show(`tableau${n} ${v}`, all.map((t) => closest(tableau(t).slice(0, n), (a, b) => distanceFor(a, b, v))));
}
console.log("tableau unadjusted", visions.map((v) => closest(TABLEAU, (a, b) => distanceFor(a, b, v)).toFixed(3)), visions.map((v) => closest(TABLEAU.slice(0,6), (a, b) => distanceFor(a, b, v)).toFixed(3)));
for (const n of [1, 2, 3, 4, 5, 6]) console.log(n, "colors: fall back", all.filter((t) => closest(six(t).slice(0, n)) < MIN_DISTANCE).length);
const pairs = new Map<string, number>();
for (const t of all) { const s = six(t); for (let i = 0; i < 6; i++) for (let j = i + 1; j < 6; j++) if (distance(s[i]!, s[j]!) < MIN_DISTANCE) { const k = `${NAMES[i]}/${NAMES[j]}`; pairs.set(k, (pairs.get(k) ?? 0) + 1); } }
console.log([...pairs].sort((a, b) => b[1] - a[1]));
const chroma = all.map((t) => q(six(t).map((c) => oklch(c)[1]), 0.5));
show("median chroma", chroma);
console.log("gray (max chroma<0.04)", all.filter((t) => Math.max(...six(t).map((c) => oklch(c)[1])) < 0.04).map((t) => t.name));
console.log("bright = normal (all six)", all.filter((t) => LINE_HUES.every((h) => distance(t.ansi[h]!, t.ansi[h + 8]!) < 0.02)).length);
for (const h of LINE_HUES) {
  const d = all.map((t) => { const [a, b] = [oklch(t.ansi[h]!), oklch(t.ansi[h + 8]!)]; return b[0] - a[0]; });
  const hue = all.map((t) => { const [a, b] = [oklch(t.ansi[h]!), oklch(t.ansi[h + 8]!)]; const x = Math.abs(a[2] - b[2]); return Math.min(x, 360 - x); });
  console.log(NAMES[LINE_HUES.indexOf(h)], "bright L diff q25,50,75", [.25, .5, .75].map((p) => q(d, p).toFixed(3)), "darker:", d.filter((x) => x < -0.01).length, "same(<.05 dist)", all.filter((t) => distance(t.ansi[h]!, t.ansi[h + 8]!) < 0.05).length, "hue moves >30", hue.filter((x) => x > 30).length);
}
for (const t of [...known, ...all.filter((t) => /^(Dracula|Nord|iTerm2 Solarized Dark|iTerm2 Solarized Light|Gruvbox Dark|Catppuccin Mocha|Catppuccin Latte|TokyoNight|GitHub Light Default|One Half Light|Rose Pine Dawn|Monokai Classic|Zenburn|Everforest.*)$/.test(t.name))]) console.log(t.name.padEnd(28), hex(t.background), six(t).map((c) => { const [l, ch, h] = oklch(c); return `${hex(c)}(${l.toFixed(2)} ${ch.toFixed(2)} ${h.toFixed(0)})`; }).join(" "), closest(six(t)).toFixed(3));
