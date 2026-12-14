# Report: publishing a Rust or Node program

From a research agent, 2026-12-13. Every claim was checked against the linked
primary source that day; "unverified" marks the ones that weren't.

**Summary:** The best fit for crates.io, npm, Homebrew and Nix together is
Rust with `dist`, which generates the release workflow and a Homebrew tap
formula and installers. TypeScript is viable, but a standalone binary is large
and resvg's native addon needs workarounds. Homebrew core is out for now.
`render-press` is free on npm, crates.io and Homebrew (all 404).

## 1. Rust release tooling

- `dist` is maintained: v0.34.0 was released 2026-11-02, the last push was
  2026-12-10, and it isn't archived
  ([releases](https://github.com/axodotdev/cargo-dist/releases),
  [changelog](https://axodotdev.github.io/cargo-dist/changelog/)). It was
  renamed from cargo-dist, but the crate is still `cargo-dist`. Version 0.29
  merged Astral's fork.
- It generates:
  - a GitHub Actions `release.yml` (plan, build, host, publish, announce);
  - shell, PowerShell, npm, Homebrew and MSI installers
    ([book](https://axodotdev.github.io/cargo-dist/book/installers/index.html)).
- The npm installer downloads prebuilt archives at install time, not through
  per-platform packages. The docs show an `NPM_TOKEN` secret, so whether OIDC
  trusted publishing works is unverified
  ([npm installer](https://axodotdev.github.io/cargo-dist/book/installers/npm.html)).
- The Homebrew installer pushes to a tap (`homebrew-tap`) using a personal
  access token secret. It has `bin-aliases` and `formula` settings, which
  suit `render` plus `render-press`
  ([homebrew](https://axodotdev.github.io/cargo-dist/book/installers/homebrew.html)).
- The shell installer prepends its install path to PATH, which could shadow
  Render.com's `render`
  ([shell](https://axodotdev.github.io/cargo-dist/book/installers/shell.html)).
- Alternatives:
  - [release-plz](https://release-plz.dev/docs/github/quickstart) 0.5.0
    (2026-12-03) opens release pull requests and publishes to crates.io with
    trusted publishing. A new crate's first publish must be manual.
  - cargo-release 1.1.7 (2026-10-21).
  - [GoReleaser](https://goreleaser.com/customization/builds/builders/rust/)
    2.20.6 has a Rust builder using cargo-zigbuild. Its
    [npm publisher](https://goreleaser.com/customization/publish/npm/) is
    Pro-only and downloads at postinstall.
- Per-platform `optionalDependencies` is the usual npm pattern for native
  programs (npm registry metadata):
  - biome 2.6.11 has 10 platform packages and no install script.
  - esbuild 0.28.2 has 26 platform packages plus a postinstall fallback.
  - @resvg/resvg-js 2.6.2 has 12.

## 2. Node and TypeScript releases

- npm [trusted publishing](https://docs.npmjs.com/trusted-publishers) requires
  npm CLI 11.5.1 or later and Node 22.14 or later, with `id-token: write`.
  - Provenance is automatic for public repos and public packages.
  - A new trusted-publisher configuration must complete its first publish
    within 2 days.
  - [Staged publishing](https://docs.npmjs.com/staged-publishing)
    (`npm stage publish`, CLI 11.15 or later) needs approval with 2FA.
    Trusted-publisher configurations created after 2026-09-03 default to
    stage-only.
- Release tooling:
  - changesets CLI 3.2.0 (2026-12-11);
    [changesets/action](https://github.com/changesets/action) 2.1.2
    recommends its sub-actions with trusted publishing.
  - [release-please](https://github.com/googleapis/release-please) 17.12.0 and
    its action 5.0.2 support both `node` and `rust` release types.
- Node single executable applications
  ([docs](https://nodejs.org/api/single-executable-applications.html)) are at
  stability 1.1 (active development).
  - `--build-sea` needs Node 25.5 or later. Node 24 uses
    `--experimental-sea-config` plus postject. Node 26.15 is the current LTS
    ([index](https://nodejs.org/dist/index.json)).
  - Native addons can't load from the embedded file system. The `.node` file
    has to ship as an asset, be written to a temporary file and loaded with
    `process.dlopen()`, which needs a shim for resvg-js's loader (unverified).
  - macOS needs `codesign`.
  - GoReleaser has an experimental builder for them, Node 25.5 or later only
    ([docs](https://goreleaser.com/customization/builds/builders/node/)).
- Bun can embed `.node` files
  ([docs](https://bun.com/docs/compiler/executables)). Bun with resvg-js is
  unverified.
- Sizes, from official releases:
  - Node binary on darwin-arm64: 122.8 MB (v24.24.0) and 147.3 MB (v26.15.0).
  - Bun 1.4.5 on darwin-arm64: 88.7 MB. A compiled program may be smaller
    (unverified).
  - npm unpacked sizes: resvg darwin-arm64 3.5 MB, vega 3.7 MB, vega-lite
    5.9 MB.
  - Estimated, not measured: roughly 130–160 MB for a Node single executable
    and 95–105 MB for Bun.

## 3. Homebrew

- Core's [notability policy](https://docs.brew.sh/Package-Acceptance-Policy):
  - at least 75 stars, 30 forks or 30 watchers;
  - for a self-submission, at least 225 stars, 90 forks or 90 watchers;
  - a repo under 30 days old is normally ineligible.
  - `maxburs/nu-render` was created on 2026-12-13 with 0 stars (GitHub API),
    so core isn't possible yet.
- Core must build from source
  ([formula rules](https://docs.brew.sh/Acceptable-Formulae)), and the
  [dist book](https://axodotdev.github.io/cargo-dist/book/installers/homebrew.html)
  says core rejects third-party prebuilt binaries. A tap is the realistic
  route (`brew install maxburs/tap/render-press`).
- Core's `render` formula (Render.com's CLI v2.43.0, in Go) installs
  `bin/render` with no `conflicts_with`
  ([API](https://formulae.brew.sh/api/formula/render.json)). The
  [Cookbook](https://docs.brew.sh/Formula-Cookbook) calls `conflicts_with` a
  last resort and prefers renaming or removing the clashing binary.
  - So in core, ship only `render-press`. In a tap, linking `bin/render` needs
    `conflicts_with "render"`. How core reviewers would treat that is
    unverified.
  - nixpkgs also has `render-cli`, with `mainProgram = "render"`.
- Node formulae
  ([Language-Specific-Formulae](https://docs.brew.sh/Language-Specific-Formulae)):
  `depends_on "node"`, `system "npm", "install", *std_npm_args`, then
  `bin.install_symlink libexec.glob("bin/*")`.
  - `std_npm_args` ignores lifecycle scripts, builds native dependencies from
    source and waits out a cooldown after each release.
  - Native addons are tied to the Node ABI, so a formula needs a test.
  - How this interacts with resvg-js's prebuilt optional packages is
    unverified.

## 4. Nix

- Node ([nixpkgs docs](https://github.com/NixOS/nixpkgs/blob/master/doc/languages-frameworks/javascript.section.md)):
  - `buildNpmPackage` with `npmDepsHash`.
  - pnpm: `fetchPnpmDeps` plus `pnpmConfigHook` and `pnpmBuildHook`,
    `fetcherVersion = 5`, and a pinned `pnpm_11`.
  - resvg's prebuilt binaries on Linux probably need `autoPatchelfHook`
    (unverified).
- Rust: `buildRustPackage` with `cargoHash`
  ([doc](https://github.com/NixOS/nixpkgs/blob/master/doc/languages-frameworks/rust.section.md)).
  crane 0.24.0 (2026-08-21) is active.
- V8 is painful:
  - nixpkgs builds rusty_v8 150.4.0 from source with gn, ninja, clang and 4
    patches, plus 1 on Darwin
    ([default.nix](https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/de/deno/rusty-v8/default.nix)).
  - The cheaper route is to `fetchurl` the prebuilt
    `librusty_v8_release_<target>.a.gz` and set `RUSTY_V8_ARCHIVE`. nixpkgs'
    [vl-convert-python](https://github.com/NixOS/nixpkgs/blob/master/pkgs/development/python-modules/vl-convert-python/default.nix)
    does this, adding protobuf, libffi, sqlite and zstd plus a libffi patch.
  - Its [issue #422253](https://github.com/NixOS/nixpkgs/issues/422253), open
    since 2025-07 with build failures everywhere except aarch64-darwin, shows
    how fragile this is.
  - nixpkgs has no `vl-convert` command-line package.

## 5. Nushell

- [nupm](https://github.com/nushell/nupm): its README still says it's in an
  "experimentation stage and not intended for serious use". It has 337 stars,
  no releases, and its last commit was 2026-07-12. Don't depend on it.
- Plugins ([book](https://www.nushell.sh/book/plugins.html)): the protocol is
  versioned, and a plugin must use the same `nu-plugin` version as Nushell.
  Nushell 0.117.0 shipped 2026-11-10; minor releases come about every 4–6
  weeks.
- Tools that generate their Nushell setup:
  - starship:
    `starship init nu | save -f ($nu.data-dir | path join "vendor/autoload/starship.nu")`
    ([starship.rs](https://starship.rs/)).
  - zoxide: `zoxide init nushell | save -f ~/.zoxide.nu` in `env.nu`, then
    `source` it in `config.nu`; needs Nushell 0.106 or later
    ([README](https://github.com/ajeetdsouza/zoxide)).
  - carapace: `carapace _carapace nushell | save` into `$nu.cache-dir`, then
    `source` it ([docs](https://carapace-sh.github.io/carapace-bin/setup.html)).
  - atuin: `atuin init nu`
    ([docs](https://github.com/atuinsh/atuin/blob/main/docs/docs/reference/init.md)).
- Autoload directories
  ([config book](https://www.nushell.sh/book/configuration.html)):
  `$nu.vendor-autoload-dirs` is meant for package managers.
  - On macOS it covers `/Library/Application Support/nushell/vendor/autoload`,
    `XDG_DATA_DIRS/nushell/vendor/autoload` on Unix, and
    `$nu.data-dir/vendor/autoload`.
  - `$nu.user-autoload-dirs` is a single `autoload` directory in the config
    directory, which Nushell doesn't create.
  - Files load in byte order of their names. `nu -c` skips them.
  - Probably, Homebrew's `/opt/homebrew/share` isn't in the default
    `XDG_DATA_DIRS`, so a formula can't rely on autoload there (unverified).

## 6. vl-convert-rs

- 2.0 is **not released**. The latest tag is 2.0.0-rc7 (2026-09-14), and
  crates.io's `max_stable_version` is 1.9.0
  ([crates.io](https://crates.io/crates/vl-convert-rs),
  [releases](https://github.com/vega/vl-convert/releases)). The 2.0 milestone
  is open with 1 issue, and no code has been committed since September.
- `cargo install vl-convert --locked` is the documented way to build from
  source with only a Rust toolchain
  ([docs](https://github.com/vega/vl-convert/blob/main/docs/source/_topics/getting-started/installation.md)).
  Plain `cargo install` ignores prereleases, so it installs 1.9.0.
- rusty_v8 downloads a prebuilt static library by default; `V8_FROM_SOURCE=1`
  builds it ([README](https://github.com/denoland/rusty_v8)).
  - v158.1.0 has prebuilt libraries for macOS arm64 and x64, Linux gnu and
    musl (x64 and arm64), and Windows msvc (x64 and arm64), about 40 MB
    gzipped each ([releases](https://github.com/denoland/rusty_v8/releases)).
  - Whether a plain cargo build also needs protoc is unverified.
- 2.0.0-rc7 depends on `deno_runtime` ^0.266 and `deno_core` ^0.411, which is
  heavier than 1.x
  ([dependencies](https://crates.io/crates/vl-convert-rs/2.0.0-rc7/dependencies)).
- Program size, from the zip headers of the macOS arm64 release assets:
  - 1.9.0: 72.9 MB (30.7 MB zipped).
  - 2.0.0-rc7: 112.9 MB (46.4 MB zipped).
