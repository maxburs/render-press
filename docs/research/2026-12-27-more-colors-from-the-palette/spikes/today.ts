// What src/draw/theme.rs does today, ported: `pick`, `visible`, `hues` and
// the switch to Tableau 10.

import { type Rgb, contrast, distance, fromOklab, oklab, rgb } from "./color.ts";
import type { Theme } from "./themes.ts";

export const MIN_CONTRAST = 3;
export const MIN_DISTANCE = 0.05;
export const NAMES = ["blue", "yellow", "red", "cyan", "green", "magenta"] as const;
/** Blue, yellow, red, cyan, green, magenta. */
export const LINE_HUES = [4, 3, 1, 6, 2, 5] as const;
export const TABLEAU: Rgb[] = [
  "#4e79a7", "#f28e2b", "#e15759", "#76b7b2", "#59a14f", "#d4a91b", "#b07aa1", "#ff9da7", "#9c755f", "#9d9590",
].map(rgb);

export function visible(color: Rgb, bg: Rgb): Rgb {
  if (contrast(color, bg) >= MIN_CONTRAST) return color;
  const target = contrast([255, 255, 255], bg) > contrast([0, 0, 0], bg) ? 1 : 0;
  const [l, a, b] = oklab(color);
  const toward = (t: number, fade: boolean) => {
    const chroma = fade ? 1 - t : 1;
    return fromOklab([l + (target - l) * t, a * chroma, b * chroma]);
  };
  const fade = contrast(toward(1, false), bg) < MIN_CONTRAST;
  let [low, high] = [0, 1];
  for (let i = 0; i < 24; i++) {
    const mid = (low + high) / 2;
    if (contrast(toward(mid, fade), bg) >= MIN_CONTRAST) high = mid;
    else low = mid;
  }
  return toward(high, fade);
}

export function pick(t: Theme, hue: number): Rgb {
  const [normal, bright, bg] = [t.ansi[hue]!, t.ansi[hue + 8]!, t.background];
  if (contrast(normal, bg) >= MIN_CONTRAST) return normal;
  if (contrast(bright, bg) >= MIN_CONTRAST) return bright;
  return visible(contrast(bright, bg) > contrast(normal, bg) ? bright : normal, bg);
}

export const six = (t: Theme): Rgb[] => LINE_HUES.map((h) => pick(t, h));
export const tableau = (t: Theme): Rgb[] => TABLEAU.map((c) => visible(c, t.background));

export function closest(colors: Rgb[], d: (a: Rgb, b: Rgb) => number = distance): number {
  let best = Infinity;
  for (let i = 0; i < colors.length; i++)
    for (let j = i + 1; j < colors.length; j++) best = Math.min(best, d(colors[i]!, colors[j]!));
  return best;
}

/** Part background, part foreground, mixed in sRGB as `mix` does. */
export const blend = (bg: Rgb, fg: Rgb, share: number): Rgb =>
  bg.map((v, i) => Math.round(v + (fg[i]! - v) * share)) as Rgb;
