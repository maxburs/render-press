// Run a command in a pty connected live to VS Code's terminal engine, so its
// terminal queries get the replies VS Code would send.
//
//   node tools/term-harness/src/live.ts [--theme dark-modern] [--images-off]
//     [--sharp] [--type "ls" --type-at-ms 50]... [--type-before-replies "ls"]
//     [--shot shot.png] -- command args...
//
// Writes the command's output to index.html's xterm.js, and xterm.js's
// replies back to the pty. --type sends keys as if typed, at the given time
// after the start. --type-before-replies sends keys just ahead of xterm.js's
// first reply, as if typed while the command waited for it. When the command
// exits, saves a screenshot and prints JSON with the exit code, the replies,
// and the screen's text.

import { spawn } from "node:child_process";
import { parseArgs } from "node:util";
import { chromium } from "playwright-core";

export interface Reply {
  atMs: number;
  data: string;
}

export interface LiveResult {
  exitCode: number | null;
  replies: Reply[];
  screen: string[];
}

interface Line {
  translateToString(trimRight: boolean): string;
}

// Defined by index.html.
declare global {
  var ready: boolean | undefined;
  function sendReply(data: string): void;
  var term: {
    rows: number;
    buffer: { active: { baseY: number; getLine(y: number): Line | undefined } };
    onData(listener: (data: string) => void): void;
    write(data: Uint8Array, callback: () => void): void;
  };
}

function quote(arg: string): string {
  return `'${arg.replaceAll("'", "'\\''")}'`;
}

async function main(): Promise<void> {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      cols: { type: "string", default: "100" },
      rows: { type: "string", default: "30" },
      theme: { type: "string" },
      "images-off": { type: "boolean", default: false },
      sharp: { type: "boolean", default: false },
      type: { type: "string", multiple: true, default: [] },
      "type-at-ms": { type: "string", multiple: true, default: [] },
      "type-before-replies": { type: "string" },
      shot: { type: "string" },
      "kill-after-ms": { type: "string", default: "30000" },
    },
  });
  if (positionals.length === 0) {
    console.error(
      "usage: live.ts [--theme dark-modern|light-modern] [--images-off] [--sharp] [--shot out.png] -- command...",
    );
    process.exitCode = 2;
    return;
  }

  // As in capture.ts, --sharp draws at 1x with twice the font size and
  // viewport, so images aren't blurred.
  const scale = values.sharp ? 1 : 2;
  const url = new URL("../index.html", import.meta.url);
  url.searchParams.set("cols", values.cols);
  url.searchParams.set("rows", values.rows);
  url.searchParams.set("fontSize", String(24 / scale));
  if (values.theme !== undefined) {
    url.searchParams.set("theme", values.theme);
  }
  if (values["images-off"]) {
    url.searchParams.set("images", "off");
  }

  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({
      deviceScaleFactor: scale,
      viewport: { width: 3200 / scale, height: 2000 / scale },
    });
    await page.goto(url.href);
    await page.waitForFunction(() => globalThis.ready === true);

    // script gives the command a pty. Node's pipes are sockets, which script
    // rejects as its stdin, so cat stands in between.
    const inner = `stty cols ${values.cols} rows ${values.rows}; exec ${positionals.map(quote).join(" ")}`;
    const child = spawn("bash", ["-c", `exec script -q /dev/null bash -c ${quote(inner)} < <(cat)`], {
      stdio: ["pipe", "pipe", "inherit"],
    });
    const exited = new Promise<number | null>((resolve) => child.on("exit", resolve));

    const replies: Reply[] = [];
    const start = performance.now();
    await page.exposeFunction("sendReply", (data: string) => {
      if (replies.length === 0 && values["type-before-replies"] !== undefined) {
        child.stdin.write(values["type-before-replies"].replaceAll("\\r", "\r"));
      }
      replies.push({ atMs: Math.round(performance.now() - start), data });
      child.stdin.write(data);
    });
    await page.evaluate(() => term.onData((d) => sendReply(d)));

    // Batch the chunks that arrive during a write, so replies aren't held up
    // behind a backlog of output.
    let pending: Buffer[] = [];
    let writing: Promise<void> | null = null;
    function pump(): Promise<void> {
      if (writing !== null) {
        return writing;
      }
      if (pending.length === 0) {
        return Promise.resolve();
      }
      const b64 = Buffer.concat(pending).toString("base64");
      pending = [];
      writing = page
        .evaluate(
          (b) => new Promise<void>((resolve) => term.write(Uint8Array.from(atob(b), (c) => c.charCodeAt(0)), resolve)),
          b64,
        )
        .then(() => {
          writing = null;
          return pump();
        });
      return writing;
    }
    child.stdout.on("data", (chunk: Buffer) => {
      pending.push(chunk);
      void pump();
    });
    const timers = values.type.map((keys, i) =>
      setTimeout(() => child.stdin.write(keys.replaceAll("\\r", "\r")), Number(values["type-at-ms"][i] ?? 0)),
    );
    timers.push(setTimeout(() => child.kill(), Number(values["kill-after-ms"])));
    const exitCode = await exited;
    for (const timer of timers) {
      clearTimeout(timer);
    }
    child.stdin.end();
    await pump();
    // Give the renderer a frame to draw the image layer.
    await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
    if (values.shot !== undefined) {
      await page.locator("#term").screenshot({ path: values.shot });
    }
    const screen = await page.evaluate(() => {
      const lines: string[] = [];
      const { baseY } = term.buffer.active;
      for (let y = 0; y < baseY + term.rows; y++) {
        lines.push(term.buffer.active.getLine(y)?.translateToString(true) ?? "");
      }
      return lines;
    });
    while (screen.at(-1) === "") {
      screen.pop();
    }
    console.log(JSON.stringify({ exitCode, replies, screen } satisfies LiveResult));
  } finally {
    await browser.close();
  }
}

await main();
