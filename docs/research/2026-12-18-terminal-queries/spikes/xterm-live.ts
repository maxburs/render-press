// Runs a command in a pty connected live to VS Code's terminal engine, so the
// command's terminal queries get xterm.js's replies, as in VS Code. A spike
// for ../README.md; it uses tools/term-harness's page and its Playwright.
//
//   node xterm-live.ts [--images-off] [--cols 100] [--rows 30]
//     [--type "text" --type-at-ms 500]... [--shot out.png] -- command args...
//
// Writes the command's output to xterm.js and xterm.js's replies back to the
// pty. --type sends keys as if typed, at the given time after start. Prints
// the replies xterm.js sent, as JSON, when the command exits.

import { spawn } from "node:child_process";
import { parseArgs } from "node:util";
import { chromium } from "../../../../tools/term-harness/node_modules/playwright-core/index.mjs";

declare global {
  var ready: boolean | undefined;
  function sendReply(data: string): void;
  var term: {
    onData(listener: (data: string) => void): void;
    write(data: Uint8Array, callback: () => void): void;
  };
}

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    "images-off": { type: "boolean", default: false },
    cols: { type: "string", default: "100" },
    rows: { type: "string", default: "30" },
    type: { type: "string", multiple: true, default: [] },
    "type-at-ms": { type: "string", multiple: true, default: [] },
    shot: { type: "string" },
    "kill-after-ms": { type: "string", default: "30000" },
  },
});

const url = new URL("../../../../tools/term-harness/index.html", import.meta.url);
url.searchParams.set("cols", values.cols);
url.searchParams.set("rows", values.rows);
if (values["images-off"]) url.searchParams.set("images", "off");

const browser = await chromium.launch({ channel: "chrome" });
try {
  const page = await browser.newPage({ deviceScaleFactor: 2, viewport: { width: 1600, height: 1000 } });
  await page.goto(url.href);
  await page.waitForFunction(() => globalThis.ready === true);

  const quoted = positionals.map((a) => `'${a.replaceAll("'", "'\\''")}'`).join(" ");
  // Node's pipes are sockets, which script rejects, so cat gives it a real pipe.
  const inner = `stty cols ${values.cols} rows ${values.rows}; exec ${quoted}`;
  const child = spawn("bash", ["-c", `exec script -q /dev/null bash -c '${inner.replaceAll("'", "'\\''")}' < <(cat)`], {
    stdio: ["pipe", "pipe", "inherit"],
  });
  const replies: { atMs: number; data: string }[] = [];
  const start = performance.now();
  await page.exposeFunction("sendReply", (data: string) => {
    replies.push({ atMs: Math.round(performance.now() - start), data });
    child.stdin.write(data);
  });
  await page.evaluate(() => term.onData((d) => sendReply(d)));

  // Write output as it comes, batching chunks that arrive during a write, so
  // replies aren't held up behind a backlog.
  let pending: Buffer[] = [];
  let busy: Promise<void> | null = null;
  const pump = (): Promise<void> => {
    if (busy || pending.length === 0) return busy ?? Promise.resolve();
    const b64 = Buffer.concat(pending).toString("base64");
    pending = [];
    busy = page
      .evaluate(
        (b) => new Promise<void>((resolve) => term.write(Uint8Array.from(atob(b), (c) => c.charCodeAt(0)), resolve)),
        b64,
      )
      .then(() => {
        busy = null;
        return pump();
      });
    return busy;
  };
  child.stdout.on("data", (chunk: Buffer) => {
    pending.push(chunk);
    void pump();
  });
  values.type.forEach((keys, i) => {
    const at = Number(values["type-at-ms"][i] ?? 0);
    setTimeout(() => child.stdin.write(keys.replaceAll("\\r", "\r")), at);
  });

  const killer = setTimeout(() => child.kill(), Number(values["kill-after-ms"]));
  await new Promise((resolve) => child.on("exit", resolve));
  clearTimeout(killer);
  child.stdin.end();
  await pump();
  // Let the image layer draw.
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  if (values.shot) await page.locator("#term").screenshot({ path: values.shot });
  console.log(JSON.stringify(replies));
} finally {
  await browser.close();
}
