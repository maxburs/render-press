//! What must be true of every chart drawn, whatever its data. Development
//! builds check it each time they draw one, so every test that draws a chart
//! does too. Releases don't: a chart with a label out of place is more useful
//! than a crash.

use super::layout::Label;
use crate::kit::scene::Scene;

/// Panics if a text is cut off by the image's edge, or overlaps another.
pub(crate) fn check(scene: &Scene) {
    let labels = Label::drawn(scene);
    for (i, label) in labels.iter().enumerate() {
        let (text, area) = (&label.text, label.bounds());
        let (width, height) = (scene.width, scene.height);
        assert!(
            label.inside(width) && area.top >= 0.0 && area.bottom <= height,
            "{text:?} is cut off in an image {width} by {height}: {area:?}"
        );
        for other in &labels[..i] {
            assert!(
                !label.overlaps(other),
                "{text:?} overlaps {:?} in an image {width} by {height}: {area:?}",
                other.text
            );
        }
    }
}
