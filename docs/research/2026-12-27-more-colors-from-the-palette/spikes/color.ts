// The color math of src/kit/color.rs, ported so the numbers match, and what
// the comparison needs beyond it: OKLCH, color blindness and CIEDE2000.

export type Rgb = [number, number, number];
export type Vec3 = [number, number, number];

export const hex = (c: Rgb): string => `#${c.map((v) => v.toString(16).padStart(2, "0")).join("")}`;

export function rgb(h: string): Rgb {
  const n = Number.parseInt(h.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

const linear = (c: number): number => {
  const s = c / 255;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
};

const gamma = (v: number): number => {
  const c = Math.min(Math.max(v, 0), 1);
  return Math.round((c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055) * 255);
};

export const luminance = (c: Rgb): number =>
  0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2]);

export function contrast(a: Rgb, b: Rgb): number {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

function linearToOklab([r, g, b]: Vec3): Vec3 {
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

/** Remembers a color's result: the comparison asks for the same ones often. */
function remember<T>(f: (c: Rgb) => T): (c: Rgb) => T {
  const seen = new Map<number, T>();
  return (c) => {
    const key = (c[0] << 16) | (c[1] << 8) | c[2];
    let v = seen.get(key);
    if (v === undefined) seen.set(key, (v = f(c)));
    return v;
  };
}

export const oklab = remember((c: Rgb): Vec3 => linearToOklab([linear(c[0]), linear(c[1]), linear(c[2])]));

function oklabToLinear([l, a, b]: Vec3): Vec3 {
  const l_ = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m_ = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s_ = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
    -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
    -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
  ];
}

export function fromOklab(lab: Vec3): Rgb {
  const [r, g, b] = oklabToLinear(lab);
  return [gamma(r), gamma(g), gamma(b)];
}

const euclid = (x: Vec3, y: Vec3): number => Math.hypot(x[0] - y[0], x[1] - y[1], x[2] - y[2]);

export const distance = (a: Rgb, b: Rgb): number => euclid(oklab(a), oklab(b));

/** Lightness, chroma, and hue in degrees from 0 to 360. */
export function oklch(c: Rgb): Vec3 {
  const [l, a, b] = oklab(c);
  return [l, Math.hypot(a, b), ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360];
}

/** From OKLCH, losing chroma rather than hue when sRGB can't show it. */
export function fromOklch([l, c, h]: Vec3): Rgb {
  const at = (chroma: number): Vec3 => {
    const rad = (h * Math.PI) / 180;
    return [l, chroma * Math.cos(rad), chroma * Math.sin(rad)];
  };
  const fits = (chroma: number) => oklabToLinear(at(chroma)).every((v) => v >= -1e-4 && v <= 1.0001);
  if (fits(c)) return fromOklab(at(c));
  let [low, high] = [0, c];
  for (let i = 0; i < 16; i++) {
    const mid = (low + high) / 2;
    if (fits(mid)) low = mid;
    else high = mid;
  }
  return fromOklab(at(low));
}

// Machado, Oliveira and Fernandes 2009, severity 1.0, applied to linear RGB.
export const MACHADO = {
  protan: [
    [0.152286, 1.052583, -0.204868],
    [0.114503, 0.786281, 0.099216],
    [-0.003882, -0.048116, 1.051998],
  ],
  deutan: [
    [0.367322, 0.860646, -0.227968],
    [0.280085, 0.672501, 0.047413],
    [-0.01182, 0.04294, 0.968881],
  ],
  tritan: [
    [1.255528, -0.076749, -0.178779],
    [-0.078411, 0.930809, 0.147602],
    [0.004733, 0.691367, 0.3039],
  ],
} as const;
export type Vision = "normal" | keyof typeof MACHADO;

const simulated = (vision: keyof typeof MACHADO) =>
  remember((c: Rgb): Rgb => {
    const v = c.map(linear) as Vec3;
    return MACHADO[vision].map((row) => gamma(row[0] * v[0] + row[1] * v[1] + row[2] * v[2])) as Rgb;
  });
const SIMULATED = { protan: simulated("protan"), deutan: simulated("deutan"), tritan: simulated("tritan") };

export const simulate = (c: Rgb, vision: Vision): Rgb => (vision === "normal" ? c : SIMULATED[vision](c));

export const distanceFor = (a: Rgb, b: Rgb, vision: Vision): number =>
  distance(simulate(a, vision), simulate(b, vision));

function cielab(c: Rgb): Vec3 {
  const [r, g, b] = c.map(linear) as Vec3;
  const f = (t: number) => (t > 216 / 24389 ? Math.cbrt(t) : ((24389 / 27) * t + 16) / 116);
  const x = f((0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047);
  const y = f(0.2126729 * r + 0.7151522 * g + 0.072175 * b);
  const z = f((0.0193339 * r + 0.119192 * g + 0.9503041 * b) / 1.08883);
  return [116 * y - 16, 500 * (x - y), 200 * (y - z)];
}

/** CIEDE2000, as a second opinion on OKLab distance. */
export function ciede2000(p: Rgb, q: Rgb): number {
  const [l1, a1, b1] = cielab(p);
  const [l2, a2, b2] = cielab(q);
  const rad = Math.PI / 180;
  const cBar = (Math.hypot(a1, b1) + Math.hypot(a2, b2)) / 2;
  const g = 0.5 * (1 - Math.sqrt(cBar ** 7 / (cBar ** 7 + 25 ** 7)));
  const [ap1, ap2] = [(1 + g) * a1, (1 + g) * a2];
  const [c1, c2] = [Math.hypot(ap1, b1), Math.hypot(ap2, b2)];
  const hue = (a: number, b: number) => (a === 0 && b === 0 ? 0 : (Math.atan2(b, a) / rad + 360) % 360);
  const [h1, h2] = [hue(ap1, b1), hue(ap2, b2)];
  let dh = 0;
  if (c1 * c2 !== 0) {
    dh = h2 - h1;
    if (dh > 180) dh -= 360;
    else if (dh < -180) dh += 360;
  }
  const dH = 2 * Math.sqrt(c1 * c2) * Math.sin((dh * rad) / 2);
  const lm = (l1 + l2) / 2;
  const cm = (c1 + c2) / 2;
  let hm = h1 + h2;
  if (c1 * c2 !== 0) {
    if (Math.abs(h1 - h2) <= 180) hm /= 2;
    else hm = hm < 360 ? (hm + 360) / 2 : (hm - 360) / 2;
  }
  const t =
    1 -
    0.17 * Math.cos((hm - 30) * rad) +
    0.24 * Math.cos(2 * hm * rad) +
    0.32 * Math.cos((3 * hm + 6) * rad) -
    0.2 * Math.cos((4 * hm - 63) * rad);
  const sl = 1 + (0.015 * (lm - 50) ** 2) / Math.sqrt(20 + (lm - 50) ** 2);
  const sc = 1 + 0.045 * cm;
  const sh = 1 + 0.015 * cm * t;
  const rt =
    -2 *
    Math.sqrt(cm ** 7 / (cm ** 7 + 25 ** 7)) *
    Math.sin(60 * Math.exp(-(((hm - 275) / 25) ** 2)) * rad);
  const [x, y, z] = [(l2 - l1) / sl, (c2 - c1) / sc, dH / sh];
  return Math.sqrt(x * x + y * y + z * z + rt * y * z);
}
