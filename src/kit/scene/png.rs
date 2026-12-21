//! Draws a scene as PNG: resvg draws its SVG at twice its size, in the
//! embedded font.

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

use super::{SCALE, Scene, font};

impl Scene {
    /// The scene as PNG bytes, drawn at twice its size.
    pub fn png(&self) -> Vec<u8> {
        self.pixels().encode_png().expect("a pixmap encodes as PNG")
    }

    fn pixels(&self) -> Pixmap {
        let resolvers = Resolvers {
            font: &font::Embedded,
            ..Default::default()
        };
        let tree = Tree::from_str(&self.svg(), &Options::default(), &resolvers)
            .expect("the scene writes valid SVG");
        let size = tree
            .size()
            .scale_by(SCALE as f32)
            .expect("the scene has a size")
            .to_int_size();
        let mut pixmap = Pixmap::new(size.width(), size.height()).expect("the scene has a size");
        resvg::render(
            &tree,
            Transform::from_scale(SCALE as f32, SCALE as f32),
            &mut pixmap.as_mut(),
        );
        pixmap
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_are_twice_the_size_even_for_half_pixels() {
        let scene = Scene {
            width: 10.5,
            height: 3.0,
            shapes: Vec::new(),
        };
        let pixmap = scene.pixels();
        assert_eq!((pixmap.width(), pixmap.height()), (21, 6));
    }
}
