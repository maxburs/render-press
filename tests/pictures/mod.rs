//! Snapshots of drawn charts as PNG files, for judging how charts look.
//! They're in `tests/snapshots/charts/`; on a Mac, this opens them all in one
//! window:
//!
//! ```sh
//! open tests/snapshots/charts/*.png
//! ```
//!
//! When a chart changes, its test fails and writes the new picture beside the
//! old one, as `.snap.new.png`. Compare the two. To accept every changed
//! snapshot, text ones too, run this, then check all that Git shows as changed
//! or new before committing it:
//!
//! ```sh
//! INSTA_UPDATE=always nix develop -c cargo test
//! ```

/// Checks a chart's PNG against the picture called `name`.
pub fn assert_picture(name: &str, png: Vec<u8>) {
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/snapshots/charts"
    ));
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| {
        insta::assert_binary_snapshot!(&format!("{name}.png"), png);
    });
}
