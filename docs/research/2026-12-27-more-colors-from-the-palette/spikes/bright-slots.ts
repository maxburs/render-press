// How often today's `pick` takes a bright color that isn't a brighter version
// of the normal one, such as Solarized's grays, and what nudging the normal
// one instead would change.
//
//   node bright-slots.ts

import { hueApart } from "./approaches.ts";
import { contrast, oklch } from "./color.ts";
import { collection } from "./themes.ts";
import { LINE_HUES, MIN_CONTRAST, MIN_DISTANCE, closest, pick, visible } from "./today.ts";

const all = collection();
const isOdd = (t: (typeof all)[number], h: number) => {
  const [n, b] = [oklch(t.ansi[h]!), oklch(t.ansi[h + 8]!)];
  const taken = contrast(t.ansi[h]!, t.background) < MIN_CONTRAST && contrast(t.ansi[h + 8]!, t.background) >= MIN_CONTRAST;
  return taken && n[1] >= 0.06 && (b[1] < n[1] / 3 || hueApart(n[2], b[2]) > 45);
};
const odd = all.filter((t) => LINE_HUES.some((h) => isOdd(t, h)));
const fixed = (t: (typeof all)[number]) => LINE_HUES.map((h) => (isOdd(t, h) ? visible(t.ansi[h]!, t.background) : pick(t, h)));
const clash = (f: (t: (typeof all)[number]) => ReturnType<typeof fixed>) => odd.filter((t) => closest(f(t)) < MIN_DISTANCE).length;
console.log(`${odd.length} of ${all.length} themes; six clash in ${clash((t) => LINE_HUES.map((h) => pick(t, h)))} of them today, ${clash(fixed)} with the normal color nudged`);
console.log(odd.map((t) => t.name).join(", "));
