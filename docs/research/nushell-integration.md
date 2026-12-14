# How a Nushell `render` command should integrate with Nushell 0.117

> [!NOTE]
> Source report for [research.md](../research.md), produced by a research agent on 2026-12-13 and kept unedited. Claims it could not check are marked unverified.

## Summary

I checked everything against Nushell 0.117.0, using the source at tag `0.117.0` and the live docs on nushell.sh. Max's installed `nu` 0.117.0 (Homebrew, aarch64-apple-darwin) was also used for experiments. Where something is inferred, untested, or from general knowledge, it is marked **[unverified]**.

- **Recommended architecture.** Make `render` a thin Nushell module over a renderer that outputs a PNG as `binary` tagged `image/png`. A `display_output` hook then paints it inline. I tested the hook mechanism end to end with fake PNG bytes: a closure hook gets the pipeline plus its metadata, and can emit OSC 1337 for image-tagged values and fall back to `table` otherwise. This keeps `| save chart.png`, future HTML/Markdown output, and live loops all working off the same value.
- **Plugin or external binary.** A Rust plugin buys typed signatures, help, completions, a fast MessagePack channel, engine access to config, closure evaluation and `/dev/tty` probing. It costs a rebuild and `plugin add` for every Nushell minor release. Those arrive every 5–7 weeks, and I confirmed the removed APIs (see 1c). An external CLI plus `to json` or `to msgpack` has no version coupling and works in any language.
- **Existing example to study.** `fdncred/nu_plugin_render` (MIT, created 2026-11-14, built against `nu-plugin` 0.117.0) is a plugin that already draws tables as kitty/sixel images. It probes the terminal via `/dev/tty` plus `enter_foreground`, and returns the escape sequence as a string value. Its command is also named `render`, so it would collide with Max's command if both are loaded.
- **Gotchas on Max's machine.**
  - The registered `polars` plugin is stale. It points at `/opt/homebrew/Cellar/nushell/0.101.0_1/bin/nu_plugin_polars`, which no longer exists, so any `polars` command fails with "Unable to spawn plugin".
  - `plugin add` stores the symlink-resolved path, so Homebrew plugin paths break on every `brew upgrade`.
  - `chafa`, `kitten`, `rsvg-convert`, `resvg`, `magick`, `gnuplot` and `nupm` are not installed. `cargo`, `rustc` and `python3` are.
  - I couldn't tell which terminal Max uses: no `TERM_PROGRAM` variable was set in my sandbox session.

---

## 1. Plugin system today

**Crates.** In 0.117.0 the plugin crates are `nu-plugin` (the SDK), `nu-plugin-protocol` (message types), `nu-plugin-core` (encoders, local sockets), `nu-plugin-engine` (the engine side), and `nu-plugin-test-support`. The in-repo example plugins include `nu_plugin_python`, `nu_plugin_javascript` and `nu_plugin_nu_example` (`nushell/nushell:crates/` at tag 0.117.0).

**Wire protocol.**
- The encoding is JSON or MessagePack, chosen by the plugin. The plugin sends the encoding name first as a length-prefixed string (`\x04json` or `\x07msgpack`), then a `Hello` message.
- I verified the handshake with the real binary: `nu_plugin_example --stdio` emits `07 6d 73 67 70 61 63 6b` ("msgpack") followed by `{"Hello":{"protocol":"nu-plugin","version":"0.117.0","features":[...]}}`.
- Messages are `Call`, `CallResponse`, `EngineCall`, `EngineCallResponse`, `Signal`, `Goodbye`, plus stream messages `Data`, `End`, `Ack` and `Drop` (the `Ack` and `Drop` messages implement backpressure). Source: https://www.nushell.sh/contributor-book/plugin_protocol_reference.html
- **stdio** is mandatory. stdin and stdout carry the protocol and stderr is inherited.
- **Local socket** is optional. It is advertised via the `LocalSocket` feature in `Hello`. The engine then sends `Goodbye`, and relaunches the plugin with `--local-socket <unix-socket-path>`. Source: `nushell/nushell:crates/nu-plugin-protocol/src/protocol_info.rs:106-113` and `crates/nu-plugin-engine/src/persistent.rs:195-222`.
- Rust plugins get local-socket mode by default, because `nu-plugin`'s default features are `["local-socket"]` (`crates/nu-plugin/Cargo.toml`). Non-Rust plugins must implement the feature themselves.

**Languages.**
- Rust is the official SDK.
- The in-repo examples are Python (JSON; `nu_plugin_python_example.py`), Node (`nu_plugin_node_example.js`) and Nushell itself (`nu_plugin_nu_example.nu`, run as `nu --stdin FILE --stdio`).
- Nu picks the interpreter from the file extension: `.py` runs `python FILE --stdio`, `.nu` runs `nu --stdin FILE --stdio`, `.rb` runs ruby and `.jar` runs java (`crates/nu-plugin-engine/src/init.rs:35-80`). Use `plugin add --shell /usr/bin/python3 ./nu_plugin_x.py` to override.
- I found no maintained third-party non-Rust SDK. The only one my GitHub search returned is `presidento/nushell-python-sdk`, archived and last updated 2023.

**Registration.**
- `plugin add <file>` runs the plugin, runs the handshake, and caches its command signatures in the registry. The file name must start with `nu_plugin_`.
- `plugin use <name>` loads the plugin into the current session. `plugin list` and `plugin stop` also exist.
- The registry is a Brotli-compressed MessagePack file, `.msgpackz`. On Max's machine it is `~/Library/Application Support/nushell/plugin.msgpackz` (from `$nu.plugin-path`).
- `plugin add` saves the full path with symlinks resolved.
- `nu --plugins '[./nu_plugin_x]'` loads a plugin for one session without touching the registry. I used this for my experiments.
- Source: https://www.nushell.sh/book/plugins.html

**Version compatibility.**
- The engine compares the plugin's `Hello.version` with its own protocol version using a semver caret rule: the higher version must match `^lower`. The code is `crates/nu-plugin-protocol/src/protocol_info.rs:31-62`; the engine check is `crates/nu-plugin-engine/src/interface/mod.rs:475-488`. The book states that pre-release suffixes are ignored.
- For 0.x, the minor version must match exactly. A plugin built for 0.117.0 works on any 0.117.x, and fails on 0.118 with `Plugin failed to load: Plugin 'x' is compiled for nushell version 0.116.0, which is not compatible with version 0.117.0`.
- The check runs at every plugin spawn (and at `plugin add`), **not** at Nushell startup. A stale plugin therefore loads silently and then fails when you first run one of its commands.
- Rust plugins must be rebuilt for each minor release, because the serialized types are the `nu-protocol` types. This is also a source-compatibility burden. The 0.117.0 blog lists removed APIs (`ShellError::GenericError`, `PipelineData::metadata()`, `EngineState::current_work_dir()`). Source: https://www.nushell.sh/blog/2026-11-09-nushell_v0_117_0.html
- **[unverified, inferred from source]** A hand-written JSON plugin could echo back the engine's version string from its own `Hello`, because the engine only compares the version string the plugin declares. The `nu_plugin_python_example.py` commit history for the last six months shows only version-constant bumps, which suggests the Signature/Run surface for plain values is stable across minors. This is not a documented contract.
- Release cadence (GitHub releases): 0.113.1 on 2026-05-30, 0.114.0 on 07-05, 0.115.0 on 08-15, 0.116.0 on 09-26, 0.117.0 on 11-10. `main` is currently 0.117.1-dev, so 0.118 had not shipped as of 2026-12-13.
- Measured on Max's machine with `nu_plugin_example`: cold plugin spawn about 6 ms, warm call about 50 µs, and 200k rows (3 columns) through a plugin round trip about 0.5 s. A plugin is stopped by the garbage collector after 10 s idle by default (`$env.config.plugin_gc`) unless it calls `engine.set_gc_disabled(true)`.

---

## 2. Terminal access from a plugin

**What the engine does at spawn** (`crates/nu-plugin-core/src/communication_mode/mod.rs:71-90`, `crates/nu-plugin-engine/src/init.rs:86-97`):

| | stdio mode | local-socket mode |
|---|---|---|
| stdin / stdout | piped (carry the protocol) | **inherited**, so they are the user's terminal |
| stderr | inherited | inherited |
| process group | new group (`process_group(0)`) | new group |
| working directory | the plugin binary's directory | same |

- `SUPPRESS_STDERR` can silence stderr in some engine contexts.
- The design intent is stated in PR #12448 ("Local socket mode and foreground terminal control for plugins", milestone 0.93): "This frees up stdio for use to make plugins that use stdio to create terminal UIs".
- `EngineInterface::is_using_stdio()` (`crates/nu-plugin/src/plugin/interface/mod.rs:594-598`) tells a plugin whether it may use stdin/stdout. Nushell silently falls back to stdio if the socket fails (`persistent.rs:99-121`), so check it and error out if you need a TTY.

**Raw mode and reading terminal replies.**
- The protocol has no raw-mode call. The plugin must set raw mode itself on a tty file descriptor.
- Because plugins run in their own process group, they are in the terminal's *background* group. A background read from the tty triggers SIGTTIN. `EngineInterface::enter_foreground()` (`interface/mod.rs:794-811`) asks the engine to move the plugin into the foreground group. The engine side calls `tcsetpgrp(stdin_fd, pid)` (`crates/nu-system/src/foreground.rs:320`).
- It returns a `ForegroundGuard` (`interface/mod.rs:1161-1197`). `.leave()` returns the error; dropping the guard discards it. The foreground is also released automatically when the call response is sent. It errors if the plugin is already in the foreground.
- Writing to the tty does not need foreground. **[unverified]** The reason is general POSIX behavior (SIGTTOU applies only with `tostop` set), not something I tested.

**How existing plugins do it:**
- `fdncred/nu_plugin_render` (`src/term.rs:1-185`):
  - It checks `engine.is_using_stdio()`, then opens `/dev/tty` read/write and calls `engine.enter_foreground()`.
  - It verifies `tcgetpgrp == getpgrp`, then enters raw mode with termios.
  - It sends one query burst: the kitty graphics query `ESC_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA ESC\`, `CSI 16 t` and `CSI 14 t` for cell size and window size in pixels, and `OSC 11 ; ?` for the background colour. It ends with Device Attributes `ESC[c` as a sentinel (sixel is advertised as DA1 extension 4), and reads replies with a 1000 ms timeout.
  - On any failure it falls back to calling `table` through `engine.find_decl("table")` plus `engine.call_decl(...)` (`src/command.rs:630-662`).
  - It returns the finished escape sequence as a **string value** (`Value::string(out, head)`, `command.rs:376-410`). Nushell prints it, so no stdout access is needed. It also calls `set_gc_disabled(true)` to keep its probe cache alive (`command.rs:433-450`).
- `idanarye/nu_plugin_skim` and `HelgeSverre/nu_plugin_ui` call `engine.enter_foreground()` (the latter errors unless `!is_using_stdio()`, `src/plugin.rs:88-103`) and drive the terminal with `skim` and `ratatui`.
- `amtoine/nu_plugin_explore` (archived 2025-03-24) renders to **stderr** (`CrosstermBackend::new(io::stderr())`, `src/tui/mod.rs:38`). Its crossterm dependency has the `use-dev-tty` feature, so input comes from `/dev/tty`. This works in stdio mode and never calls `enter_foreground`.
- `nu_plugin_plotters` (`cptpiepmatz/nu-jupyter-kernel`) `draw terminal` calls `viuer::print` and `println!("{sixel}")` directly (`crates/nu_plugin_plotters/src/commands/draw/terminal.rs:104-120`). That only works because Rust plugins run in local-socket mode by default and so have the terminal's stdout.

**Without a plugin.** Core Nushell has `term query`, which writes a query to stdout, enters raw mode, and reads stdin until a terminator (`crates/nu-command/src/platform/term/term_query.rs:90-185`). Reading the code, there is **no timeout**: it blocks until the terminator arrives or a Ctrl-C byte is read. A terminal that ignores the query would hang it, so always append DA1 (`ESC[c`) as the terminator trick, as above. **[unverified in a real terminal]** `term size` also exists. `input listen --types [key] --timeout 1sec` reads key, mouse, resize, focus and paste events.

---

## 3. Alternatives to a plugin

**A. Custom command wrapping an external binary.** `charton` (`wangjiawen2013/charton`) already does this. Its `charton-cli/README.md` (lines 480-491) shows `ls | select name size | to json | charton bar - -x name -y size`.

**B. Pure Nushell.** Nushell can build an SVG with string interpolation, but it cannot rasterize. A pure-Nu `render` would still need an external rasterizer (resvg, rsvg-convert or ImageMagick, none installed on Max's machine), or a Rust or Python helper. `chafa` or `kitten icat` can emit the terminal protocol. **[unverified]** The `print -n` approach works in pure Nu and is verified below.

**Type fidelity** (round trip `to X | from X` on a table with `datetime`, `duration`, `filesize`, `float`, a nested record containing a list, `bool` and `null`, run on 0.117.0):

| Format | datetime | duration | filesize | nested record / list / null / float |
|---|---|---|---|---|
| `to json` → `from json` | RFC3339 **string**, offset kept (`"2026-12-13T10:00:00-08:00"`) | **int** nanoseconds | **int** bytes | preserved |
| `to msgpack` → `from msgpack` | native timestamp ext type, **normalized to UTC** (offset lost) | int | int | preserved |
| `to nuon` → `from nuon` | **lossless** | lossless (`1500000000ns`) | lossless (`1572864b`) | lossless |

- JSON and MessagePack lose the unit and type information that the heuristics (see 7) need. If you use them, pass the column types alongside the data.
- Source for the type mapping: https://www.nushell.sh/commands/docs/to_msgpack.html. The `to` commands tag their output with a content type (`application/json`, `application/x-msgpack`, `application/x-nuon`).
- NUON is text and only parseable by Rust (the `nuon` crate, used by `nu_plugin_explore`).
- `to json` and `to msgpack` collect the whole stream. Streaming needs the pattern shown in section 4.
- Measured on 200k rows: `to msgpack` about 20 ms, `to json` about 255 ms.

**Packaging:**
- Modules via `use` / `overlay use`. A module's `export def main` becomes the command named after the module. The search path is `const NU_LIB_DIRS` then `$env.NU_LIB_DIRS`; on Max's machine it defaults to `~/Library/Application Support/nushell/scripts` and `.../completions`.
- `cargo install --path . --locked` produces a binary on PATH or a plugin file for `plugin add`.
- `nupm` (`nushell/nupm`) installs modules and scripts, but its README says "experimentation stage and not intended for serious use". Last push was 2026-07-12. Treat it as optional.

---

## 4. Streaming, live data and dashboards

**Types.** `PipelineData` is `Empty | Value(v, meta) | ListStream(s, meta) | ByteStream(s, meta)` (`crates/nu-protocol/src/pipeline/pipeline_data.rs:~48-53`). A `ListStream` is a lazy, interruptible, one-shot iterator of `Value`s (`crates/nu-protocol/src/pipeline/list_stream.rs:9-20`). A `ByteStream` carries raw bytes, typed `String`, `Binary` or `Unknown`.

**In a plugin.**
- Implement `PluginCommand` (not `SimplePluginCommand`) to get `PipelineData` input. Match `ListStream` or `Value(List)` for lists, and read a `ByteStream` via `.reader()`, `.lines()` or `.chunks()` (https://www.nushell.sh/contributor-book/plugins.html, "Using streams in plugins").
- The command may produce output or side effects while consuming input, because input stream messages "do not need to be consumed before the plugin sends its response".
- Verified empirically: `generate {…sleep 300ms…} | first 4 | example for-each {|x| print -e …}` shows the plugin handling elements about 300 ms apart, as they arrive.
- **0.117.0 change** (PR #19171): the SDK now releases a call's input stream as soon as the response completes or the output is dropped. Reading afterwards gives `ShellError::Interrupted`. Background threads that read input after `run()` returns must call `engine.set_gc_disabled(true)` first.
- A plugin can poll `engine.signals()` for Ctrl-C, and run Nushell closures with `eval_closure` or `eval_closure_with_stream`. 0.117.0 also lets a plugin `call_decl` custom commands.

**Verified live-data patterns on 0.117.0:**
- `generate`, `window N --stride 1` and `for` are all lazy. I saw windows emitted about 210 ms apart.
- Streaming rows into an external process works with `… | each {|r| $r | to json -r} | to text | ^binary`: lines arrived about 300 ms apart. Piping a list of strings directly to an external instead renders a `table` first and delivers everything at the end.
- `job spawn` threads discard a closure's return value and external output; "Only `print` reaches the terminal" (https://www.nushell.sh/book/background_jobs.html). Job messaging is `job send` and `job recv --timeout`. Jobs are described as experimental.
- `watch <path>` without a closure returns a stream of events. `input listen --timeout <duration>` reads keys.

**Validated sketch.** I ran this with a stand-in `render` that prints one line per call, which exercises only the pipeline shapes. The `dash` function was parsed but never run; it needs a TTY.

```nu
# batch
ls | select name size | render bar --x name --y size

# live: redraw a sliding window as data arrives
for w in (generate {|i| sleep 500ms
        {out: {t: (date now), cpu: (random float 0..100)}, next: ($i + 1)} } 0
      | window 60 --stride 1) {
  print -n (ansi cursor_home)
  $w | render linechart --x t --y cpu | print -n
}

# dashboard script: poll sources, redraw panels, 'q' to quit
def dash [--every: duration = 1sec] {
  mut hist = []
  print -n (ansi cursor_off)
  loop {
    let snap = {t: (date now), cpu: (sys cpu | get cpu_usage | math avg)}
    $hist = ($hist | append $snap | last 120)
    print -n $"(ansi clear_entire_screen)(ansi cursor_home)"
    $hist | render linechart --x t --y cpu | print -n
    if (input listen --types [key] --timeout $every | default {} | get code? | default "") == "q" { break }
  }
  print -n (ansi cursor_on)
}
```

- Valid `ansi` names include `cursor_home`, `cursor_off`, `cursor_on`, `clear_entire_screen` and `clear_scrollback_buffer`.
- If `render` returns an escape-sequence string, don't let the REPL print it through `table` inside `each`. Use `print -n`, `for`, or `| ignore`.

---

## 5. Pipeline metadata

**Struct** (`crates/nu-protocol/src/pipeline/metadata.rs:22-27`):
```rust
pub struct PipelineMetadata {
    pub data_source: DataSource,     // None | HtmlThemes | FilePath(PathBuf)
    pub path_columns: Vec<String>,
    pub content_type: Option<String>,
    pub custom: Record,              // arbitrary namespaced keys, e.g. "polars_schema"
}
```

**Commands.**
- `metadata` with no argument returns the pipeline metadata. In 0.117 `metadata <expr>` returns only a span and ignores pipeline input.
- `metadata set --content-type <mime|null>`, plus `--datasource-filepath`, `--path-columns` and `--table-width-priority-columns`.
- `metadata set {|m| $m | insert key val}` sets custom keys.
- `metadata access {|m| ... }` gives a closure both `$in` and the metadata.
- `open --raw foo.png` gets a content type from the extension via `mime_guess`, so `image/png` (`crates/nu-command/src/filesystem/open.rs:~277-386`).

**Propagation** (I tested on 0.117.0 with `content_type = application/vnd.nu.chart`; the docs agree: https://www.nushell.sh/lang-guide/chapters/mime_types.html):

| Kept | Reset |
|---|---|
| `where`, `select`, `sort-by`, `update`, `insert`, `each`, `collect`, `first`, `reverse`, `enumerate`, `tee`, `custom_def_typed` (a custom command whose body is `each`) | `to json` (re-set to `application/json`), `to nuon` (set to `application/x-nuon`) |
| | every `from …` command |
| | `let` variables |
| | `do {|| $in }` (dropped in my test; the cause is `$in`, which collects the value) |
| | a custom command whose body is just `$in` |

- The docs list the commands that remove the content type, including all `from` commands, binary `first`/`last`/`skip`/`take`, and `bytes at`. A value stored in a variable doesn't keep its metadata.
- **Plugins can read and set it.** The protocol's `Value` and stream headers carry `PipelineMetadata`. I verified `example echo` preserves `content_type` for both a value and a list. Rust sketch **[not compiled]**: `PipelineData::value(Value::binary(png, span), PipelineMetadata::default().with_content_type(Some("image/png".into())))`. A Python plugin replies with `{"Value": [<value>, {"data_source":"None","path_columns":[],"content_type":"image/png","custom":{}}]}`.

---

## 6. Display hooks and escape sequences

**How `display_output` works.**
- After a REPL line, `nu -c`, or script finishes, `print_pipeline` (`crates/nu-cli/src/util.rs:219-239`) evaluates the hook with the **pipeline as input**, then `print_raw`s whatever the hook returns. If the hook is null, a plain `table` is used.
- The default is the string `"if (term size).columns >= 100 { table -e } else { table }"` (`crates/nu-protocol/src/config/hooks.rs`).
- Top-level string and closure hooks receive the input (`crates/nu-cmd-base/src/hook.rs:143-150`). The hook also runs for `nu -c` and scripts (https://www.nushell.sh/book/hooks.html), and the hook takes no parameters.

**Tested prototype** (a fake 8-byte PNG header tagged `image/png`; this proves the mechanism, not real image display):
```nu
$env.config.hooks.display_output = {||
  metadata access {|m|
    if ($m.content_type? == "image/png") {
      let b = $in
      print -n $"(ansi osc)1337;File=inline=1;size=($b | bytes length);preserveAspectRatio=1:($b | encode base64)(char bel)\n"
    } else if (term size).columns >= 100 { table -e } else { table }
  }
}
```
Output was `ESC]1337;File=inline=1;size=8;preserveAspectRatio=1:iVBORw0KGgo=BEL`. Untagged tables still go through `table`.

**What passes through and what is stripped.**
- A bare string with `ESC_G…ESC\` (kitty) and `ESC]1337…BEL` (iTerm2) is printed raw, byte for byte (tested).
- Inside `table` cells, escape sequences are **stripped** when ANSI colour is off, for example when piped (I got `ABC` from `A…B…C`). When ANSI colour is on (a real tty), my test shows they pass through verbatim, though image placement inside cells is not something to rely on. `table` calls `strip_ansi_string_likely` / `maybe_strip_color(output, use_ansi_coloring)` (`crates/nu-command/src/viewers/table.rs:238,1225-1228`).
- `explore` always strips (`strip_string` → `strip_ansi_escapes::strip`, `crates/nu-explore/src/explore/views/record/mod.rs:744-748`). `ansi strip` and the new `ansi opt` also exist.
- `print` and bare display of a `binary` value show a hexdump (tested), so a hook is needed to show an image.
- The `nu_plugin_render` README notes that a string-typed hook cannot be run from inside a plugin. Only closure hooks work with `eval_closure`.
- Other hook gotchas: a malformed hook can suppress all output ("Reset with empty string or null", `doc_config.nu:717-721`), and GitHub issue #15520 reports `display_output` sometimes discarding `ls` colours.

---

## 7. Types for heuristics

**Value variants** (`crates/nu-protocol/src/value/mod.rs:80-216`): `Bool, Int, Float, String, Glob, Filesize, Duration, Date, Range, Record, List, Closure, Error, Binary, CellPath, Custom, Nothing`. The `Type` enum is in `crates/nu-protocol/src/ty.rs:11-37`.

**In scripts.**
- `describe` returns a type string: `table<t: datetime, dur: duration, size: filesize, f: float, n: int, nested: record<a: int, b: list<int>>, b: bool, nothing: nothing>`.
- `describe -d` returns per-column records with `type` and `rust_type`, but it embeds every value, so it is heavy on large data. For a light schema, build `{col: type}` from the first row, or use the `describe` string.

**Over the plugin protocol.** A plugin receives a typed `Value` per cell with spans (`Filesize` and `Duration` are ints with a type tag, `Date` carries its offset), so type detection is trivial there. This is better than the JSON route, where durations and sizes arrive as plain ints.

**Polars dataframes.**
- `polars_dataframe`, `polars_lazyframe`, `polars_expression`, `polars_group_by` and others are custom values owned by `nu_plugin_polars`.
- **Verified:** another plugin cannot receive them. `$df | example echo` fails with `Custom value 'polars_dataframe' cannot be sent to plugin`. The source is `PluginCustomValueWithSource::verify_source`, which returns `CustomValueIncorrectForPlugin` (`crates/nu-plugin-engine/src/plugin_custom_value_with_source/mod.rs:~113-125`).
- **Verified fix:** normalize first with `polars into-nu`. I ran this wrapper successfully:
  ```nu
  def norm [] { let x = $in; if (($x | describe) | str starts-with "polars_") { $x | polars into-nu } else { $x } }
  ```
  Both eager and lazy frames came back as `table<t: datetime, v: float, s: string>`. A datetime column is converted to UTC (an offset input of `-08:00` came back as `…18:00:00+00:00`). `polars schema` returns `{t: "datetime<ns, UTC>", v: "f64", s: str}`.
- **[unverified]** A plugin could also do the normalization itself with `find_decl("polars into-nu")` plus `call_decl`, as `nu_plugin_render` does with `table`.

---

## 8. Existing plugins and tools to learn from

| Project | What it does | Notes |
|---|---|---|
| `fdncred/nu_plugin_render` | Draws tables as images via kitty or sixel; `--png` returns PNG bytes; falls back to `table` | MIT, pushed 2026-12-04, **3 stars**, targets 0.117.0; command name `render` collides with the target name |
| `cptpiepmatz/nu-jupyter-kernel` `nu_plugin_plotters` | `series`, `chart`, `draw` with SVG/PNG output and kitty/iTerm/sixel in the terminal | Pushed 2026-11-27, 81 stars; version scheme `x.y.z+<nu-plugin version>` |
| `wangjiawen2013/charton` | Grammar-of-graphics CLI; piping `to json` is the documented Nushell workflow; a `nu_plugin_charton` crate also exists (0.9.2, built for 0.116) | Pushed 2026-12-13, 460 stars |
| `HelgeSverre/nu_plugin_ui` | Reactive TUI dashboards, each pane backed by a Nushell closure that re-runs on a timer | Pinned to `=0.113.0` (stale against 0.117); needs local-socket mode |
| `idanarye/nu_plugin_skim` | Fuzzy finder TUI using `enter_foreground` | 85 stars, targets 0.117 |
| `amtoine/nu_plugin_explore` | Data explorer TUI on stderr plus `/dev/tty` | Archived, pinned to 0.102 |
| `Euphrasiologist/nu_plugin_plot` | ASCII line plots, histograms | Last pushed 2025-06 |
| `FMotalleb/nu_plugin_image` | Converts ANSI strings to PNG and images to ANSI | Last pushed 2026-09 |

`termplot` currently requires a specific third-party terminal (Astrohacker TermSurf), and `nu_plugin_nuplot` opens a browser, so neither is a model for terminal graphics.

I found no Nushell-core feature for inline images. A GitHub issue search for kitty, sixel and iTerm2 turned up only the closed #6222 ("Rich UI and graphics with notcurses"). **[unverified absence]**

---

## Gaps and uncertainties

- I could not render in a graphical terminal, so no real image has been shown. Only the escape-sequence output and the hook mechanics are verified.
- Terminal detection by environment variables (`TERM_PROGRAM`, `KITTY_WINDOW_ID`, `LC_TERMINAL`) and tmux passthrough are general knowledge, not tested **[unverified]**. The DA1-sentinel probe is the verified approach, taken from `nu_plugin_render`'s source.
- Whether a stdio-mode Python plugin can write to `/dev/tty` is inferred, not run.
- Whether a JSON plugin can safely echo the engine's `Hello.version` is inferred from source; the protocol only forbids other messages before `Hello`.
- `term query` hang behavior is from reading the code, not from a run in a real terminal.
- The `charton` repo restructured: the awesome-nu link `charton/tree/main/nu_plugin_charton` now 404s, though crates.io shows `nu_plugin_charton` 0.9.2 pointing at the main `charton` repo.
- Suggested follow-up: build `nu_plugin_render` locally, add it with `nu --plugins`, and check it renders on Max's actual terminal before deciding whether to fork it.

---

## Sources

**Nushell docs**
- https://www.nushell.sh/book/plugins.html
- https://www.nushell.sh/contributor-book/plugins.html
- https://www.nushell.sh/contributor-book/plugin_protocol_reference.html
- https://www.nushell.sh/book/metadata.html
- https://www.nushell.sh/book/hooks.html
- https://www.nushell.sh/book/pipelines.html
- https://www.nushell.sh/book/background_jobs.html
- https://www.nushell.sh/lang-guide/chapters/mime_types.html
- https://www.nushell.sh/commands/docs/to_msgpack.html
- https://www.nushell.sh/blog/2026-11-09-nushell_v0_117_0.html
- https://github.com/nushell/nushell/releases/tag/0.117.0

**Nushell source at tag 0.117.0** (https://github.com/nushell/nushell/blob/0.117.0/…)
- `crates/nu-plugin/src/plugin/mod.rs`
- `crates/nu-plugin/src/plugin/interface/mod.rs`
- `crates/nu-plugin/Cargo.toml`
- `crates/nu-plugin-protocol/src/protocol_info.rs`
- `crates/nu-plugin-core/src/communication_mode/mod.rs`
- `crates/nu-plugin-engine/src/init.rs`
- `crates/nu-plugin-engine/src/persistent.rs`
- `crates/nu-plugin-engine/src/process.rs`
- `crates/nu-plugin-engine/src/interface/mod.rs`
- `crates/nu-plugin-engine/src/plugin_custom_value_with_source/mod.rs`
- `crates/nu-system/src/foreground.rs`
- `crates/nu-cli/src/util.rs`
- `crates/nu-cmd-base/src/hook.rs`
- `crates/nu-protocol/src/config/hooks.rs`
- `crates/nu-protocol/src/pipeline/metadata.rs`
- `crates/nu-protocol/src/pipeline/pipeline_data.rs`
- `crates/nu-protocol/src/pipeline/list_stream.rs`
- `crates/nu-protocol/src/value/mod.rs`
- `crates/nu-protocol/src/ty.rs`
- `crates/nu-command/src/platform/term/term_query.rs`
- `crates/nu-command/src/viewers/table.rs`
- `crates/nu-command/src/filesystem/open.rs`
- `crates/nu-explore/src/explore/views/record/mod.rs`

**Issues and PRs**
- PR #12448 (local socket and foreground control): https://github.com/nushell/nushell/pull/12448
- PR #19171 (plugin input release in 0.117): https://github.com/nushell/nushell/pull/19171
- Issue #15520: https://github.com/nushell/nushell/issues/15520
- Issue #6222: https://github.com/nushell/nushell/issues/6222

**Third-party plugins and tools**
- https://github.com/fdncred/nu_plugin_render
- https://github.com/cptpiepmatz/nu-jupyter-kernel/tree/main/crates/nu_plugin_plotters
- https://github.com/wangjiawen2013/charton
- https://github.com/HelgeSverre/nu_plugin_ui
- https://github.com/idanarye/nu_plugin_skim
- https://github.com/amtoine/nu_plugin_explore
- https://github.com/Euphrasiologist/nu_plugin_plot
- https://github.com/FMotalleb/nu_plugin_image
- https://github.com/nushell/awesome-nu/blob/main/plugin_details.md
- https://github.com/nushell/nupm

**Local experiments** (`nu` 0.117.0, aarch64-apple-darwin, Homebrew): type round trips, metadata propagation, the `display_output` hook, polars and plugin interaction, streaming timings, and the plugin latency measurements.
