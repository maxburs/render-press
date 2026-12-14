// inferno (folded stacks -> SVG) + resvg (SVG -> PNG).
// usage: flame-render <flame.txt> <output.png> [--inverted]
use inferno::flamegraph::{self, Direction, Options};
use resvg::{tiny_skia, usvg};

const SCALE: f32 = 2.0;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (input, output) = (&args[1], &args[2]);
    let inverted = args.iter().any(|a| a == "--inverted");

    let folded = std::fs::read_to_string(input).unwrap();
    let mut opts = Options::default();
    opts.image_width = Some(600);
    opts.hash = true; // stable colours between runs instead of random ones
    opts.count_name = "seconds".into();
    if inverted {
        opts.direction = Direction::Inverted;
    }
    let mut svg = Vec::new();
    flamegraph::from_lines(&mut opts, folded.lines(), &mut svg).unwrap();
    if std::env::var_os("SAVE_SVG").is_some() {
        std::fs::write(format!("{output}.svg"), &svg).unwrap();
    }

    // usvg's default resolver has no fonts at all: text silently disappears
    // unless a fontdb-backed resolver is passed in.
    let fonts = usvg::FontdbResolver::system();
    let resolvers = usvg::Resolvers { font: &fonts, ..Default::default() };
    let tree = usvg::Tree::from_data(&svg, &usvg::Options::default(), &resolvers).unwrap();
    let size = tree.size().to_int_size().scale_by(SCALE).unwrap();
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height()).unwrap();
    resvg::render(&tree, tiny_skia::Transform::from_scale(SCALE, SCALE), &mut pixmap.as_mut());
    pixmap.save_png(output).unwrap();
}
