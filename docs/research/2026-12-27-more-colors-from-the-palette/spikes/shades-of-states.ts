// Can one state's color be split into two or three shades that are easy to
// tell apart and still read as that state? Counts over every theme for red
// (bad), green (good) and gray (off), prints the shades for files' fixed
// colors, and draws some themes.
//
//   node shades-of-states.ts [out.png "Nord" "Dracula" ...]

import { chromium } from "playwright-core";
import { stateShades } from "./approaches.ts";
import { type Rgb, contrast, distanceFor, hex, rgb } from "./color.ts";
import { type Theme, collection, known } from "./themes.ts";
import { LINE_HUES, blend, closest, pick } from "./today.ts";

const q = (xs: number[], p: number) => [...xs].sort((a, b) => a - b)[Math.floor(p * (xs.length - 1))] ?? NaN;
interface Look { name: string; background: Rgb; foreground: Rgb; dark: boolean; red: Rgb; green: Rgb; off: Rgb; unknown: Rgb; hues: Rgb[] }
const look = (t: Theme): Look => ({
  ...t,
  red: pick(t, 1),
  green: pick(t, 2),
  off: blend(t.background, t.foreground, 0.4),
  unknown: blend(t.background, t.foreground, 0.2),
  hues: LINE_HUES.filter((h) => h !== 1 && h !== 2).map((h) => pick(t, h)),
});
const tableau = ["#4e79a7", "#f28e2b", "#76b7b2", "#d4a91b", "#b07aa1", "#ff9da7", "#9c755f"].map(rgb);
const file = (name: string, bg: string, fg: string, off: string, unknown: string, dark: boolean): Look => ({
  name, dark, background: rgb(bg), foreground: rgb(fg), red: rgb("#e15759"), green: rgb("#59a14f"), off: rgb(off), unknown: rgb(unknown), hues: tableau,
});
const files = [
  file("--theme dark", "#1e1e1e", "#d0d0d0", "#6e6e6e", "#484848", true),
  file("--theme light", "#ffffff", "#333333", "#b4b4b4", "#dcdcdc", false),
];

/** Shades of a state, keeping clear of the other states, and of the hues for
 * states without a meaning when the chart has some. */
const shades = (l: Look, state: "red" | "green" | "off", count: number, hues: boolean) => {
  const rest = (["red", "green", "off", "unknown"] as const).filter((s) => s !== state).map((s) => l[s]);
  return stateShades(l[state], l.background, [...rest, ...(state === "off" ? [l.foreground] : []), ...(hues ? l.hues : [])], count);
};

const all = collection().map(look);
for (const state of ["red", "green", "off"] as const)
  for (const count of [2, 3])
    for (const hues of [false, true]) {
      const made = all.map((l) => ({ l, s: shades(l, state, count, hues) }));
      const ok = made.filter((m) => m.s.length === count);
      const share = (dark: boolean) => Math.round((100 * ok.filter((m) => m.l.dark === dark).length) / all.filter((l) => l.dark === dark).length);
      console.log(`${state.padEnd(6)} ${count} shades, ${hues ? "clear of the other hues too" : "clear of the other states  "}: dark ${share(true)}%, light ${share(false)}%; closest as seen, deutan p5 ${q(ok.map((m) => closest(m.s, (a, b) => distanceFor(a, b, "deutan"))), 0.05).toFixed(3)}`);
    }
const both = all.map((l) => ({ l, r: shades(l, "red", 2, false), g: shades(l, "green", 2, false) })).filter((m) => m.r.length + m.g.length === 4);
const cross = (rs: Rgb[], gs: Rgb[]) => Math.min(...rs.flatMap((r) => gs.map((g) => distanceFor(r, g, "deutan"))));
console.log(`red against green, deutan p50: one each ${q(both.map((m) => distanceFor(m.l.red, m.l.green, "deutan")), 0.5).toFixed(3)}, two each ${q(both.map((m) => cross(m.r, m.g)), 0.5).toFixed(3)}`);
console.log(`off is under 3:1 in ${all.filter((l) => contrast(l.off, l.background) < 3).length} of ${all.length}`);
for (const l of files)
  for (const state of ["red", "green", "off"] as const)
    console.log(l.name, state, "clear of states:", shades(l, state, 3, false).map(hex).join(" "), "| of hues too:", shades(l, state, 3, true).map(hex).join(" "));

const [out, ...names] = process.argv.slice(2);
if (out) {
  const themes = [...known, ...collection()];
  const looks = [...files, ...names.map((n) => look(themes.find((t) => t.name === n)!))];
  const label = { red: ["failed", "timed out", "crashed"], green: ["passed", "fixed", "retried"], off: ["skipped", "cancelled", "stopped"] };
  const panel = (l: Look) => {
    let x = 0;
    const bars = (["green", "red", "off"] as const).map((state) =>
      shades(l, state, 3, false).map((c, i) => {
        const at = x;
        x += 54;
        const h = [70, 46, 58][i]!;
        return `<rect x="${at}" y="${80 - h}" width="50" height="${h}" fill="${hex(c)}"/><text x="${at + 25}" y="94" fill="${hex(l.foreground)}" text-anchor="middle" font-size="10">${label[state][i]}</text>`;
      }).join("") + ((x += 14), ""),
    ).join("");
    return `<section style="background:${hex(l.background)};color:${hex(l.foreground)}"><h2>${l.name}</h2><svg width="540" height="100">${bars}</svg></section>`;
  };
  const browser = await chromium.launch({ channel: "chrome" });
  const page = await browser.newPage({ deviceScaleFactor: 1.5, viewport: { width: 1130, height: 400 } });
  await page.setContent(`<style>body{margin:0;font:12px Helvetica;display:grid;grid-template-columns:1fr 1fr}section{padding:8px 12px}h2{font-size:13px;margin:0 0 4px}</style>${looks.map(panel).join("")}`);
  await page.screenshot({ path: out, fullPage: true });
  await browser.close();
}
