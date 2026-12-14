// Spike: CSV on stdin -> Vega-Lite line chart -> SVG (vega, renderer none) -> PNG (resvg).
// Usage: node script.mjs < data.csv      |  node script.mjs --big   (100k-row synthetic line)
import { performance } from 'node:perf_hooks';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const t = {};
const mark = (k, t0) => (t[k] = +(performance.now() - t0).toFixed(1));
const here = (p) => fileURLToPath(new URL(p, import.meta.url));
t.process_to_script_ms = +performance.now().toFixed(1);

let t0 = performance.now();
const vega = await import('vega');
mark('import_vega_ms', t0);
t0 = performance.now();
const vl = await import('vega-lite');
mark('import_vegalite_ms', t0);
t0 = performance.now();
const { Resvg } = await import('@resvg/resvg-js');
mark('import_resvg_ms', t0);

const big = process.argv.includes('--big');
let values, spec;
t0 = performance.now();
if (big) {
  const start = Date.UTC(2020, 0, 1);
  values = Array.from({ length: 100_000 }, (_, i) => ({
    date: start + i * 60_000,
    active_users: Math.round(1000 + 300 * Math.sin(i / 500) + Math.random() * 50),
  }));
} else {
  const [header, ...rows] = readFileSync(0, 'utf8').trim().split('\n');
  const cols = header.split(',');
  values = rows.map((r) => {
    const cells = r.split(',');
    return Object.fromEntries(cols.map((c, i) => [c, c === 'active_users' ? Number(cells[i]) : cells[i]]));
  });
}
mark('read_data_ms', t0);

spec = {
  $schema: 'https://vega.github.io/schema/vega-lite/v6.json',
  width: 800,
  height: 300,
  data: { values },
  mark: 'line',
  encoding: {
    x: { field: 'date', type: 'temporal' },
    y: { field: 'active_users', type: 'quantitative' },
    ...(big ? {} : { color: { field: 'platform', type: 'nominal' } }),
  },
};

if (process.env.DUMP_SPEC) writeFileSync(here(`./spec${big ? '-big' : ''}.vl.json`), JSON.stringify(spec));

t0 = performance.now();
const vgSpec = vl.compile(spec).spec;
mark('vl_compile_ms', t0);
t0 = performance.now();
const view = new vega.View(vega.parse(vgSpec), { renderer: 'none' });
const svg = await view.toSVG();
mark('vega_svg_ms', t0);

t0 = performance.now();
const resvg = new Resvg(svg, {
  font: process.env.FONTS === 'arial'
    ? { loadSystemFonts: false, fontFiles: ['/System/Library/Fonts/Supplemental/Arial.ttf'], defaultFontFamily: 'Arial', sansSerifFamily: 'Arial' }
    : { loadSystemFonts: true },
  fitTo: { mode: 'zoom', value: 2 },
});
mark('resvg_parse_fonts_ms', t0);
t0 = performance.now();
const png = resvg.render().asPng();
mark('resvg_render_png_ms', t0);

const suffix = big ? '-big' : '';
writeFileSync(here(`./out${suffix}.svg`), svg);
writeFileSync(here(`./out${suffix}.png`), png);
t.svg_kb = Math.round(svg.length / 1024);
t.png_kb = Math.round(png.length / 1024);
t.total_in_process_ms = +performance.now().toFixed(1);
process.stderr.write(JSON.stringify(t) + '\n');
