// Recolors two charts `render` drew, for each theme and approach, to judge the
// colors in place. The charts must have ten series, drawn with --theme dark.
//
//   node charts.ts out.png lines.svg bars.svg "Nord" "Dracula" ...

import { readFileSync } from "node:fs";
import { chromium } from "playwright-core";
import * as A from "./approaches.ts";
import { type Rgb, hex } from "./color.ts";
import { type Theme, collection, known } from "./themes.ts";
import { TABLEAU, blend, six, tableau } from "./today.ts";

const [out, linesFile, barsFile, ...names] = process.argv.slice(2);
if (!out || !linesFile || !barsFile || names.length === 0) throw new Error("usage: charts.ts out.png lines.svg bars.svg theme...");
const svgs = [linesFile, barsFile].map((f) => readFileSync(f, "utf8"));
const themes = [...known, ...collection()];

const recolor = (svg: string, t: Theme, colors: Rgb[]) => {
  const swaps = new Map<string, Rgb>(TABLEAU.map((c, i) => [hex(c).toUpperCase(), colors[i]!]));
  swaps.set("#D0D0D0", t.foreground);
  swaps.set("#808080", blend(t.background, t.foreground, 0.5));
  swaps.set("#3A3A3A", blend(t.background, t.foreground, 0.15));
  return svg.replace(/#[0-9A-F]{6}/g, (c) => (swaps.has(c) ? hex(swaps.get(c)!) : c)).replace(/<svg [^>]*?viewBox/, '<svg width="560" viewBox');
};
const columns: [string, (t: Theme) => Rgb[]][] = [
  ["Today: Tableau 10", tableau],
  ["Glasbey-like", (t) => {
    const base = A.distinct(six(t));
    return [...base, ...A.optimizer(t, base, 10 - base.length)];
  }],
  ["Hybrid", (t) => {
    const base = A.distinct(six(t));
    return [...base, ...A.hybrid(t, base, 10 - base.length)];
  }],
];
const cells = names.flatMap((name) => {
  const t = themes.find((x) => x.name === name);
  if (!t) throw new Error(`no theme ${name}`);
  return columns.map(([label, f]) => {
    const colors = f(t);
    const short = colors.length < 10;
    const body = short ? `<p>Only ${colors.length} colors, so it would fall back</p>` : svgs.map((s) => recolor(s, t, colors)).join("");
    return `<section style="background:${hex(t.background)};color:${hex(t.foreground)}"><h2>${name} <small>${label}</small></h2>${body}</section>`;
  });
});
const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage({ deviceScaleFactor: 1.5, viewport: { width: 1740, height: 800 } });
await page.setContent(`<style>body{margin:0;font:13px Helvetica;display:grid;grid-template-columns:repeat(3,580px)}section{padding:8px 10px}
h2{font-size:15px;margin:0 0 4px}small{font-weight:400;font-size:13px}svg{display:block}</style>${cells.join("")}`);
await page.screenshot({ path: out, fullPage: true });
await browser.close();
