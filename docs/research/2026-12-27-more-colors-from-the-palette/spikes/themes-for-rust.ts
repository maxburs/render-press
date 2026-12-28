// Writes every theme's background, red, green and line colors for the Rust
// port to read, and the colors the TypeScript adds, to compare.
//
//   node themes-for-rust.ts /tmp/themes.txt /tmp/expected.txt [matched]

import { writeFileSync } from "node:fs";
import * as A from "./approaches.ts";
import { type Rgb, hex } from "./color.ts";
import { collection } from "./themes.ts";
import { pick, six } from "./today.ts";

const [input, expected, which] = process.argv.slice(2);
if (!input || !expected) throw new Error("usage: node themes-for-rust.ts themes.txt expected.txt");
const add = which === "matched" ? A.match : A.hybrid;
const row = (colors: Rgb[]) => `${colors.map(hex).join(" ")}\n`;
const all = collection().map((t) => ({ t, base: A.distinct(six(t)) }));
writeFileSync(input, all.map(({ t, base }) => row([t.background, pick(t, 1), pick(t, 2), ...base])).join(""));
writeFileSync(expected, all.map(({ t, base }) => row(add(t, base, 10 - base.length))).join(""));
