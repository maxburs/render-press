// Ways to add colors to the six a theme gives. Each takes the theme and the
// colors chosen so far, and returns the ones to add, in order, stopping early
// when it finds no more that work. Two of them can also carry on from colors
// another has already added.

import { type Rgb, contrast, distance, distanceFor, fromOklch, oklab, oklch } from "./color.ts";
import type { Theme } from "./themes.ts";
import { LINE_HUES, MIN_CONTRAST, MIN_DISTANCE, pick, visible } from "./today.ts";

export type Approach = (t: Theme, six: Rgb[], count: number, added?: Rgb[]) => Rgb[];

const clear = (c: Rgb, taken: Rgb[]) => Math.min(...taken.map((o) => distance(c, o)));

/** Colors too gray to have a hue worth using. */
const GRAY = 0.03;

const hueGap = (a: number, b: number) => (b - a + 360) % 360;
const hueApart = (a: number, b: number) => Math.min(hueGap(a, b), hueGap(b, a));

/** Lightness and chroma the theme would give a hue: between its neighbors'. */
export function tuned(anchors: Rgb[]): (hue: number) => [number, number] {
  const lch = anchors.map(oklch).filter((c) => c[1] >= GRAY).sort((a, b) => a[2] - b[2]);
  if (lch.length === 0) {
    const all = anchors.map(oklch);
    const mean = (i: number) => all.reduce((s, c) => s + c[i]!, 0) / all.length;
    return () => [mean(0), mean(1)];
  }
  return (hue) => {
    const after = lch.findIndex((c) => c[2] >= hue);
    const b = lch[after === -1 ? 0 : after]!;
    const a = lch[(after === -1 ? lch.length : after || lch.length) - 1]!;
    const span = hueGap(a[2], b[2]) || 360;
    const share = hueGap(a[2], hue) / span;
    return [a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share];
  };
}

/** 3. The theme's own other variant of each hue. */
export const brights: Approach = (t, six, count) => {
  const out: Rgb[] = [];
  for (const h of LINE_HUES) {
    if (out.length === count) break;
    const c = [t.ansi[h + 8]!, t.ansi[h]!]
      .map((v) => visible(v, t.background))
      .find((v) => clear(v, [...six, ...out]) >= MIN_DISTANCE);
    if (c) out.push(c);
  }
  return out;
};

/** 2. Each hue again, lighter or darker by a set step, whichever is clearer. */
export const shades: Approach = (t, six, count) => {
  const out: Rgb[] = [];
  for (const c of six) {
    if (out.length === count) break;
    const [l, ch, h] = oklch(c);
    const options = [0.16, -0.16]
      .map((d): Rgb => fromOklch([l + d, ch, h]))
      .filter((v) => contrast(v, t.background) >= MIN_CONTRAST)
      .map((v) => ({ v, d: clear(v, [...six, ...out]) }))
      .sort((a, b) => b.d - a.d);
    if (options[0] && options[0].d >= MIN_DISTANCE) out.push(options[0].v);
  }
  return out;
};

/** 1. The middle of the widest gap in hue, tuned to the hues either side. */
export const gaps: Approach = (t, six, count) => {
  const out: Rgb[] = [];
  const tune = tuned(six);
  const hues = six.map(oklch).filter((c) => c[1] >= GRAY).map((c) => c[2]);
  if (hues.length === 0) return [];
  while (out.length < count) {
    hues.sort((a, b) => a - b);
    const widest = hues
      .map((h, i) => ({ h, gap: hueGap(h, hues[(i + 1) % hues.length]!) || 360 }))
      .sort((a, b) => b.gap - a.gap)[0]!;
    const hue = (widest.h + widest.gap / 2) % 360;
    const [l, c] = tune(hue);
    const color = visible(fromOklch([l, c, hue]), t.background);
    if (clear(color, [...six, ...out]) < MIN_DISTANCE) break;
    hues.push(hue);
    out.push(color);
  }
  return out;
};

/** Adds whichever candidate is farthest from every color so far. */
function farthest(
  candidates: Rgb[],
  six: Rgb[],
  count: number,
  score: (a: Rgb, b: Rgb) => number,
  least = MIN_DISTANCE,
): Rgb[] {
  const near = candidates.map((c) => Math.min(...six.map((o) => score(c, o))));
  const out: Rgb[] = [];
  while (out.length < count) {
    let best = 0;
    for (let i = 1; i < near.length; i++) if (near[i]! > near[best]!) best = i;
    if (!(near[best]! >= least)) break;
    const c = candidates[best]!;
    out.push(c);
    candidates.forEach((o, i) => (near[i] = Math.min(near[i]!, score(o, c))));
  }
  return out;
}

const range = (xs: number[]): [number, number] => [Math.min(...xs), Math.max(...xs)];

/** 4. glasbey's way: the farthest color at any lightness and chroma the theme's
 * own hues span. It has matched's rules too, so that the two
 * differ only in where they look: every hue at every lightness, or each hue
 * near its neighbors' lightness. */
export const optimizer: Approach = (t, base, count, added = []) => {
  const lch = base.map(oklch);
  const [l0, l1] = range(lch.map((c) => c[0]));
  const [c0, c1] = range(lch.map((c) => c[1]));
  const avoid = [pick(t, 1), pick(t, 2)].map(oklch);
  const candidates: Rgb[] = [];
  for (let hue = 0; hue < 360; hue += 10) {
    if (avoid.some((c) => c[1] >= GRAY && hueApart(c[2], hue) < 25)) continue;
    for (let l = l0 - 0.05; l <= l1 + 0.0501; l += 0.03)
      for (let k = 0; k <= 3; k++) {
        const chroma = c0 + ((c1 - c0) * k) / 3;
        const color = fromOklch([l, chroma, hue]);
        if (oklch(color)[1] >= chroma * 0.9 && contrast(color, t.background) >= MIN_CONTRAST) candidates.push(color);
      }
  }
  const out = [...added];
  while (out.length < count) {
    const taken = [...base, ...out];
    let best: Rgb | undefined;
    let far = 0;
    for (const c of candidates) {
      const d = Math.min(...taken.map((x) => blindScore(c, x)));
      if (d > far && clear(c, taken) >= MIN_DISTANCE) [best, far] = [c, d];
    }
    if (!best) break;
    out.push(best);
  }
  return out;
};

/** How far apart two colors are, counting red-green color blindness three
 * times over. */
const blindScore = (a: Rgb, b: Rgb) =>
  Math.min(distance(a, b), 3 * distanceFor(a, b, "deutan"), 3 * distanceFor(a, b, "protan"));

/** The farthest color in all of sRGB, as pastel aims for. */
export const unbounded: Approach = (t, six, count) => {
  const candidates: Rgb[] = [];
  for (let r = 0; r < 256; r += 15)
    for (let g = 0; g < 256; g += 15)
      for (let b = 0; b < 256; b += 15)
        if (contrast([r, g, b], t.background) >= MIN_CONTRAST) candidates.push([r, g, b]);
  return farthest(candidates, six, count, distance);
};

export interface MatchOptions {
  /** Lightness moves, nearest the theme's own first. */
  steps: number[];
  /** How far a color must be from the rest to stop at a step. */
  enough: number;
  /** How much a color-blind viewer's distance counts; 0 leaves it out. */
  blind: number;
  /** Degrees kept clear either side of the theme's red and green. */
  clearOfRedGreen: number;
  /** How far past the theme's lightest and darkest a color may go. */
  beyond: number;
  /** The least share of the theme's chroma a color may keep, as sRGB has
   * little left near white and black. */
  chroma: number;
  /** Degrees between the hues of any two added colors, so that they aren't,
   * say, three purples. */
  apart: number;
  /** Stop, rather than add a color closer to the rest than this. */
  least?: number;
}

/** Every hue at the theme's own lightness and chroma, taking the farthest from
 * the rest each time, and trying lighter and darker only once none there is far
 * enough. */
export const matched =
  (o: MatchOptions): Approach =>
  (t, base, count) => {
    const tune = tuned(base);
    const avoid = [pick(t, 1), pick(t, 2)].map(oklch);
    const [l0, l1] = range(base.map((c) => oklch(c)[0]));
    const levels = o.steps.map((step) => {
      const colors: Rgb[] = [];
      for (let hue = 0; hue < 360; hue += 10) {
        if (avoid.some((c) => c[1] >= GRAY && hueApart(c[2], hue) < o.clearOfRedGreen)) continue;
        const [l, c] = tune(hue);
        for (const at of step === 0 ? [l] : [l + step, l - step]) {
          if (at > l1 + o.beyond || at < l0 - o.beyond) continue;
          const color = fromOklch([at, c, hue]);
          if (oklch(color)[1] < c * o.chroma) continue;
          if (contrast(color, t.background) >= MIN_CONTRAST) colors.push(color);
        }
      }
      return colors;
    });
    const score = (a: Rgb, b: Rgb) =>
      o.blind === 0
        ? distance(a, b)
        : Math.min(distance(a, b), o.blind * distanceFor(a, b, "deutan"), o.blind * distanceFor(a, b, "protan"));
    const out: Rgb[] = [];
    while (out.length < count) {
      const taken = [...base, ...out];
      let best: Rgb | undefined;
      let far = 0;
      for (const colors of levels) {
        for (const c of colors) {
          if (out.some((x) => hueApart(oklch(x)[2], oklch(c)[2]) < o.apart)) continue;
          const d = Math.min(...taken.map((x) => score(c, x)));
          if (d > far && clear(c, taken) >= MIN_DISTANCE) [best, far] = [c, d];
        }
        if (far >= o.enough) break;
      }
      if (!best || far < (o.least ?? 0)) break;
      out.push(best);
    }
    return out;
  };

/** The theme's hues in order, without any too close to an earlier one. */
export const distinct = (six: Rgb[]): Rgb[] =>
  six.reduce<Rgb[]>((kept, c) => (kept.every((k) => distance(k, c) >= MIN_DISTANCE) ? [...kept, c] : kept), []);

const MATCHED: MatchOptions = {
  steps: [0, 0.06, 0.12],
  enough: 0.08,
  blind: 3,
  clearOfRedGreen: 25,
  beyond: 0.05,
  chroma: 0.75,
  apart: 25,
};
/** Called "matched" in the README. */
export const match = matched(MATCHED);

/** Matched, but leaving the theme's lightness sooner. */
export const between = matched({ ...MATCHED, enough: 0.12 });

/** Matched while its colors score at least this, then glasbey-like. The colors
 * already added stay as they are. */
export const hybridAt =
  (least: number): Approach =>
  (t, base, count) =>
    optimizer(t, base, count, matched({ ...MATCHED, least })(t, base, count));

/** The one recommended. */
export const hybrid = hybridAt(0.07);

/** One state's color, then lighter and darker ones of its hue: the nearest in
 * lightness that are easy to tell from the others, and aren't close to any
 * color that means something else. */
export function stateShades(own: Rgb, background: Rgb, others: Rgb[], count: number): Rgb[] {
  const [l, c, h] = oklch(own);
  const least = Math.min(MIN_CONTRAST, contrast(own, background));
  const out = [own];
  for (let move = 0.12; move <= 0.3 && out.length < count; move += 0.01) {
    for (const at of [l + move, l - move]) {
      if (out.length === count || at > 0.95 || at < 0.2) continue;
      const color = fromOklch([at, c, h]);
      if (contrast(color, background) < least || oklch(color)[1] < c * 0.6) continue;
      if (clear(color, out) < 0.115 || clear(color, others) < 0.08) continue;
      out.push(color);
    }
  }
  return out;
}

export { hueApart, clear, oklab, GRAY };
