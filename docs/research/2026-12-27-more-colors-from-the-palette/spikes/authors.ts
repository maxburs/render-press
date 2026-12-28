// How close each approach's added colors come to the orange that base16 theme
// authors chose themselves, in slot 09, which a terminal's 16 colors leave out.
//
//   SCHEMES=/tmp/palette-research/src/tinted/base16 node authors.ts

import { readFileSync, readdirSync } from "node:fs";
import * as A from "./approaches.ts";
import { type Rgb, contrast, distance, oklch, rgb } from "./color.ts";
import type { Theme } from "./themes.ts";
import { MIN_DISTANCE, closest, six, tableau } from "./today.ts";

const dir = process.env["SCHEMES"] ?? "/tmp/palette-research/src/tinted/base16";
const q = (xs: number[], p: number) => [...xs].sort((a, b) => a - b)[Math.floor(p * (xs.length - 1))]!;
const seen = new Set<string>();
const cases: { t: Theme; orange: Rgb }[] = [];
for (const file of readdirSync(dir).filter((f) => f.endsWith(".yaml"))) {
  const text = readFileSync(`${dir}/${file}`, "utf8");
  const at = (slot: string) => rgb(/#[0-9a-fA-F]{6}/.exec(new RegExp(`base${slot}: .*`).exec(text)?.[0] ?? "")?.[0] ?? "#000000");
  const [bg, fg, red, orange, yellow, green, cyan, blue, magenta] = ["00", "05", "08", "09", "0A", "0B", "0C", "0D", "0E"].map(at) as Rgb[];
  const normal = [bg!, red!, green!, yellow!, blue!, magenta!, cyan!, fg!];
  const key = [...normal, orange].join();
  if (seen.has(key)) continue;
  seen.add(key);
  const t: Theme = { name: file, background: bg!, foreground: fg!, ansi: [...normal, ...normal], dark: contrast([255, 255, 255], bg!) > contrast([0, 0, 0], bg!) };
  const base = six(t);
  const hue = oklch(orange!)[2];
  const real = hue > 35 && hue < 85 && Math.min(...base.map((c) => distance(c, orange!))) >= MIN_DISTANCE;
  if (closest(base) >= MIN_DISTANCE && real) cases.push({ t, orange: orange! });
}
console.log(`${seen.size} schemes, ${cases.length} with six usable hues and an orange unlike any of them`);
console.log("distance from the author's orange to the nearest added color: p25 p50 p75");
const rows: [string, (t: Theme, b: Rgb[]) => Rgb[]][] = [
  ["tableau's ten", (t) => tableau(t)],
  ["shades", (t, b) => A.shades(t, b, 4)],
  ["gaps", (t, b) => A.gaps(t, b, 4)],
  ["glasbey-like", (t, b) => A.optimizer(t, b, 4)],
  ["any sRGB", (t, b) => A.unbounded(t, b, 4)],
  ["in between", (t, b) => A.between(t, b, 4)],
  ["matched", (t, b) => A.match(t, b, 4)],
  ["hybrid", (t, b) => A.hybrid(t, b, 4)],
];
for (const [name, f] of rows) {
  const ds = cases.map(({ t, orange }) => Math.min(9, ...f(t, six(t)).map((c) => distance(c, orange))));
  console.log(name.padEnd(16), [0.25, 0.5, 0.75].map((p) => q(ds, p).toFixed(3)).join(" "));
}
