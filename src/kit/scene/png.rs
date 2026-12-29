//! Draws a scene as PNG: resvg draws its SVG at twice its size, in the
//! embedded font, and the png crate encodes the pixels.

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

use super::{SCALE, Scene, font};

/// How hard to compress a PNG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    /// Quicker to write, but two or three times as big: for a chart shown in
    /// the terminal once.
    Fast,
    /// Smaller: for a file, which is kept and shared.
    Balanced,
}

impl Scene {
    /// The scene as PNG bytes, drawn at twice its size.
    pub fn png(&self, compression: Compression) -> Vec<u8> {
        let pixmap = self.pixels();
        let (width, height) = (pixmap.width(), pixmap.height());
        let mut out = Vec::new();
        let mut encoder = ::png::Encoder::new(&mut out, width, height);
        encoder.set_color(::png::ColorType::Rgba);
        encoder.set_depth(::png::BitDepth::Eight);
        encoder.set_compression(match compression {
            Compression::Fast => ::png::Compression::Fast,
            Compression::Balanced => ::png::Compression::Balanced,
        });
        let mut writer = encoder.write_header().expect("PNG writes to memory");
        writer
            .write_image_data(&pixmap.take_demultiplied())
            .expect("PNG writes to memory");
        writer.finish().expect("PNG writes to memory");
        out
    }

    fn pixels(&self) -> Pixmap {
        let resolvers = Resolvers {
            font: &font::Embedded,
            ..Default::default()
        };
        let tree = Tree::from_str(&self.svg_for_png(), &Options::default(), &resolvers)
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
