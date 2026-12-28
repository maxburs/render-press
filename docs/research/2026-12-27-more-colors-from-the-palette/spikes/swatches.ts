// Draws each approach's first fourteen colors on a few well-known themes, as filled
// swatches and as lines, to judge by eye.
//
//   node swatches.ts /tmp/swatches.png "Nord" "Dracula" ...

import { chromium } from "playwright-core";
import { type Rgb, hex } from "./color.ts";
import * as A from "./approaches.ts";
import { collection, known } from "./themes.ts";
import { six, tableau } from "./today.ts";

const [out = "/tmp/swatches.png", ...names] = process.argv.slice(2);
const themes = [...known, ...collection()];
const rows: [string, A.Approach | "today"][] = [
  ["today", "today"],
  ["bright", A.brights],
  ["shades", A.shades],
  ["gaps", A.gaps],
  ["any sRGB", A.unbounded],
  ["glasbey-like", A.optimizer],
  ["matched", A.match],
  ["hybrid", A.hybrid],
];
const strip = (colors: Rgb[]) =>
  colors
    .map(
      (c, i) =>
        `<rect x="${i * 34 + (i > 5 ? 8 : 0)}" y="2" width="32" height="16" fill="${hex(c)}"/>
         <path d="M${i * 34 + (i > 5 ? 8 : 0)} 34 l8 -10 l8 8 l8 -6 l8 4" fill="none" stroke-width="1.5" stroke="${hex(c)}"/>`,
    )
    .join("");
const panels = names.map((name) => {
  const t = themes.find((x) => x.name === name);
  if (!t) throw new Error(`no theme ${name}`);
  const base = A.distinct(six(t));
  const body = rows
    .map(([label, f]) => {
      const colors = f === "today" ? tableau(t) : [...base, ...f(t, base, 14 - base.length)];
      return `<div class="row"><span>${label}</span><svg width="490" height="38">${strip(colors)}</svg></div>`;
    })
    .join("");
  return `<section style="background:${hex(t.background)};color:${hex(t.foreground)}"><h2>${name}</h2>${body}</section>`;
});
const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage({ deviceScaleFactor: 2, viewport: { width: 1860, height: 800 } });
await page.setContent(`<style>body{margin:0;font:12px Inter,Helvetica;display:grid;grid-template-columns:repeat(3,1fr);width:1860px}
section{padding:10px 14px}h2{font-size:14px;margin:0 0 6px}.row{display:flex;align-items:center;gap:8px}.row span{width:100px;flex:none}</style>${panels.join("")}`);
await page.screenshot({ path: out, fullPage: true });
await browser.close();
