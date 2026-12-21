// Screenshot terminal output as VS Code's terminal would draw it, headless.
//
//   nu -c 'use tools/show-inline.nu; show-inline --cols 80 chart.png' | save out.bin
//   node tools/term-harness/src/capture.ts shot.png out.bin
//
// Feeds each input file (or - for stdin), in order, to index.html, which runs
// the xterm.js and image add-on versions VS Code 1.150 ships, in Google Chrome
// at 2x pixel density (or 1x with --sharp). Saves a screenshot of the
// terminal, and prints the cursor position and any replies the terminal sent,
// as JSON.

import { readFile } from "node:fs/promises";
import { parseArgs } from "node:util";
import { chromium } from "playwright-core";

export interface TerminalState {
  replies: string[];
  cursorX: number;
  cursorY: number;
}

// Defined by index.html.
declare global {
  var ready: boolean | undefined;
  function feedBase64(b64: string): Promise<TerminalState>;
}

const USAGE = "usage: capture.ts [--cols N] [--rows N] [--images-off] [--sharp] <out.png> <input>...";

async function readInput(name: string): Promise<Buffer> {
  if (name !== "-") {
    return readFile(name);
  }
  const chunks: Buffer[] = [];
  for await (const chunk of process.stdin) {
    chunks.push(Buffer.from(chunk));
  }
  return Buffer.concat(chunks);
}

async function main(): Promise<void> {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      cols: { type: "string", default: "100" },
      rows: { type: "string", default: "30" },
      "images-off": { type: "boolean", default: false },
      sharp: { type: "boolean", default: false },
    },
  });
  const [out, ...inputs] = positionals;
  if (out === undefined || inputs.length === 0) {
    console.error(USAGE);
    process.exitCode = 2;
    return;
  }

  // xterm.js's image add-on draws in CSS pixels, so at 2x density Chrome
  // stretches its canvas and blurs images, as VS Code does on a Retina screen.
  // --sharp draws at 1x with twice the 12px font and 1600x1000 viewport: the
  // same layout, without the blur.
  const scale = values.sharp ? 1 : 2;
  const url = new URL("../index.html", import.meta.url);
  url.searchParams.set("cols", values.cols);
  url.searchParams.set("rows", values.rows);
  url.searchParams.set("fontSize", String(24 / scale));
  if (values["images-off"]) {
    url.searchParams.set("images", "off");
  }

  // The installed Google Chrome, so Playwright doesn't download a browser.
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({
      deviceScaleFactor: scale,
      viewport: { width: 3200 / scale, height: 2000 / scale },
    });
    await page.goto(url.href);
    await page.waitForFunction(() => globalThis.ready === true);
    let state: TerminalState | null = null;
    for (const name of inputs) {
      const data = await readInput(name);
      state = await page.evaluate((b64) => feedBase64(b64), data.toString("base64"));
    }
    await page.locator("#term").screenshot({ path: out });
    console.log(JSON.stringify(state));
  } finally {
    await browser.close();
  }
}

await main();
