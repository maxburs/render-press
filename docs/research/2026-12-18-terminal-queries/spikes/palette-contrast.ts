// How a terminal's own colors would read as chart colors. For each theme,
// picks six line colors from the ANSI palette (blue, yellow, red, cyan, green,
// magenta, in Tableau 10's order of hues), taking the bright variant when the
// normal one has less than 3:1 contrast with the background (WCAG's minimum
// for graphics), and the higher of the two when neither reaches it. Prints
// each one's contrast, the closest two (distance in OKLab), and how today's
// fixed colors read on the same background. A spike for ../README.md; Node 24.
//
//   node palette-contrast.ts

type Rgb = [number, number, number];

interface Theme {
  name: string;
  background: string;
  foreground: string;
  // ANSI 0-15.
  palette: string[];
}

const themes: Theme[] = [
  {
    // Replies to OSC 10, 11 and 4 in iTerm2 3.7.10, Max's profile.
    name: "iTerm2 (measured)",
    background: "#292929",
    foreground: "#c6c8c6",
    palette: [
      "#4b4e54", "#be5c5d", "#9ba858", "#ccb457", "#6989ae", "#92739c", "#749fb1", "#c6c8c6",
      "#9a9b99", "#eb4036", "#388044", "#c5874e", "#3e82e2", "#eb447a", "#4c807f", "#fefecb",
    ],
  },
  {
    // terminalColorRegistry.ts and dark_modern.json; the terminal's background
    // falls back to panel.background.
    name: "VS Code Dark Modern",
    background: "#181818",
    foreground: "#cccccc",
    palette: [
      "#000000", "#cd3131", "#0dbc79", "#e5e510", "#2472c8", "#bc3fbc", "#11a8cd", "#e5e5e5",
      "#666666", "#f14c4c", "#23d18b", "#f5f543", "#3b8eea", "#d670d6", "#29b8db", "#e5e5e5",
    ],
  },
  {
    name: "VS Code Light Modern",
    background: "#f8f8f8",
    foreground: "#3b3b3b",
    palette: [
      "#000000", "#cd3131", "#107c10", "#949800", "#0451a5", "#bc05bc", "#0598bc", "#555555",
      "#666666", "#f14c4c", "#14ce14", "#b5ba00", "#3b8eea", "#d670d6", "#29b8db", "#a5a5a5",
    ],
  },
];

// src/draw/theme.rs: today's dark theme text and the first six line colors.
const todayText = "#d0d0d0";
const tableau = ["#4e79a7", "#f28e2b", "#e15759", "#76b7b2", "#59a14f", "#d4a91b"];
const order = [4, 3, 1, 6, 2, 5];

function rgb(hex: string): Rgb {
  const n = Number.parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function linear(c: number): number {
  const s = c / 255;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function luminance(hex: string): number {
  const [r, g, b] = rgb(hex).map(linear) as Rgb;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

function oklab(hex: string): Rgb {
  const [r, g, b] = rgb(hex).map(linear) as Rgb;
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

function distance(a: string, b: string): number {
  const [x, y] = [oklab(a), oklab(b)];
  return Math.hypot(x[0] - y[0], x[1] - y[1], x[2] - y[2]);
}

function closest(colors: string[]): string {
  let best = { d: Infinity, pair: "" };
  colors.forEach((a, i) =>
    colors.slice(i + 1).forEach((b) => {
      const d = distance(a, b);
      if (d < best.d) best = { d, pair: `${a} ${b}` };
    }),
  );
  return `${best.d.toFixed(3)} (${best.pair})`;
}

const fmt = (n: number) => `${n.toFixed(1)}:1`;

for (const t of themes) {
  const picked = order.map((i) => {
    const normal = t.palette[i]!;
    const bright = t.palette[i + 8]!;
    if (contrast(normal, t.background) >= 3) return normal;
    if (contrast(bright, t.background) >= 3) return bright;
    return contrast(normal, t.background) >= contrast(bright, t.background) ? normal : bright;
  });
  console.log(`\n${t.name}: background ${t.background}`);
  console.log(`  text: terminal's ${fmt(contrast(t.foreground, t.background))}, today's ${fmt(contrast(todayText, t.background))}`);
  console.log(`  lines from the palette: ${picked.map((c) => `${c} ${fmt(contrast(c, t.background))}`).join(", ")}`);
  console.log(`  lowest: ${fmt(Math.min(...picked.map((c) => contrast(c, t.background))))}; closest pair: ${closest(picked)}`);
  console.log(`  today's lines: ${tableau.map((c) => `${c} ${fmt(contrast(c, t.background))}`).join(", ")}`);
  console.log(`  lowest: ${fmt(Math.min(...tableau.map((c) => contrast(c, t.background))))}; closest pair: ${closest(tableau)}`);
}
