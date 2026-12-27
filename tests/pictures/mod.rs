//! Snapshots of drawn charts as PNG files, for judging how charts look.
//! They're in `tests/snapshots/charts/`; on a Mac, this opens them all in one
//! window:
//!
//! ```sh
//! open tests/snapshots/charts/*.png
//! ```
//!
//! When a chart changes, its test fails and writes the new picture beside the
//! old one, as `.snap.new.png`. Run every test, with `--no-fail-fast` so Cargo
//! doesn't stop at the first test file that fails, then compare each pair:
//!
//! ```sh
//! nix develop -c cargo test --no-fail-fast
//! ```
//!
//! This accepts every changed snapshot, text ones too. Before committing, check
//! all that Git shows as changed or new:
//!
//! ```sh
//! INSTA_UPDATE=always nix develop -c cargo test --no-fail-fast
//! ```
//!
//! If you rename or remove a picture, its test or its fixture, delete the old
//! `.snap` and `.snap.png`: nothing else does. If two branches change the same
//! picture, Git can't merge it: keep either version, then run the command above
//! on the merged code.

pub const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/charts");

/// Checks a chart's PNG against the picture called `name`.
pub fn assert_picture(name: &str, png: Vec<u8>) {
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(FOLDER);
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| {
        insta::assert_binary_snapshot!(&format!("{name}.png"), png);
    });
}
