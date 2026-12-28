// Terminal themes to measure: every one in a clone of iTerm2-Color-Schemes,
// read from its Ghostty files, and the three the 2026-12-18 research used.

import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { type Rgb, contrast, rgb } from "./color.ts";

export interface Theme {
  name: string;
  background: Rgb;
  foreground: Rgb;
  /** ANSI 0-15. */
  ansi: Rgb[];
  dark: boolean;
}

function theme(name: string, background: string, foreground: string, ansi: string[]): Theme {
  const bg = rgb(background);
  const dark = contrast([255, 255, 255], bg) > contrast([0, 0, 0], bg);
  return { name, background: bg, foreground: rgb(foreground), ansi: ansi.map(rgb), dark };
}

export const known: Theme[] = [
  theme("iTerm2 profile (muted)", "#292929", "#c6c8c6", [
    "#4b4e54", "#be5c5d", "#9ba858", "#ccb457", "#6989ae", "#92739c", "#749fb1", "#c6c8c6",
    "#9a9b99", "#eb4036", "#388044", "#c5874e", "#3e82e2", "#eb447a", "#4c807f", "#fefecb",
  ]),
  theme("VS Code Dark Modern", "#181818", "#cccccc", [
    "#000000", "#cd3131", "#0dbc79", "#e5e510", "#2472c8", "#bc3fbc", "#11a8cd", "#e5e5e5",
    "#666666", "#f14c4c", "#23d18b", "#f5f543", "#3b8eea", "#d670d6", "#29b8db", "#e5e5e5",
  ]),
  theme("VS Code Light Modern", "#f8f8f8", "#3b3b3b", [
    "#000000", "#cd3131", "#107c10", "#949800", "#0451a5", "#bc05bc", "#0598bc", "#555555",
    "#666666", "#f14c4c", "#14ce14", "#b5ba00", "#3b8eea", "#d670d6", "#29b8db", "#a5a5a5",
  ]),
];

const CLONE = process.env["THEMES"] ?? "/tmp/palette-research/themes";

/** The collection's themes, leaving out ones whose colors repeat another's. */
export function collection(): Theme[] {
  const seen = new Set<string>();
  return readdirSync(join(CLONE, "ghostty"))
    .sort()
    .flatMap((name) => {
      const text = readFileSync(join(CLONE, "ghostty", name), "utf8");
      const one = (key: string) => new RegExp(`^${key} = (#[0-9a-fA-F]{6})`, "m").exec(text)?.[1];
      const ansi = Array.from({ length: 16 }, (_, i) =>
        new RegExp(`^palette = ${i}=(#[0-9a-fA-F]{6})`, "m").exec(text)?.[1] ?? "",
      );
      const [bg, fg] = [one("background"), one("foreground")];
      if (!bg || !fg || ansi.includes("")) return [];
      const key = [bg, fg, ...ansi].join().toLowerCase();
      if (seen.has(key)) return [];
      seen.add(key);
      return [theme(name, bg, fg, ansi)];
    });
}
