//! Renders a MathML file twice with the bundled Latin Modern Math font: glyph by glyph, and with the
//! outlines that belong together (the parts of a stretched glyph assembly, a radical's bar and its
//! surd) unioned into one path by linesweeper.
//!
//! ```sh
//! cargo run --example render_union --features mathml_parser,union -- tests/testfiles/root.xml out
//! # writes out.plain.svg and out.merged.svg
//! ```

use formel::host::MathFont;
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;
use formel::svg_renderer::{self, Flags};

const FONT: &[u8] = include_bytes!("../tests/testfiles/latinmodern-math.otf");

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(input), Some(output)) = (args.next(), args.next()) else {
        eprintln!("usage: render_union <input.xml> <output-prefix>");
        std::process::exit(2);
    };

    let file = std::fs::File::open(&input).expect("could not open input");
    let document = mathmlparser::parse(std::io::BufReader::new(file)).expect("invalid MathML");

    let font = Shaper::from_slice(FONT, 0).expect("font has a MATH table");
    let units_per_em = font.units_per_em() as f32;
    let options = StyleOptions {
        font_size: units_per_em,
        ..Default::default()
    };
    let typeset = formel::layout(&document, &font, options);
    let flags = Flags {
        margin: svg_renderer::DEFAULT_MARGIN_EM * units_per_em,
        font_size: Some(units_per_em),
        ..Default::default()
    };

    let plain =
        svg_renderer::render_to_string(&document, &typeset.layouts, &font, units_per_em, flags);
    let merged = svg_renderer::render_merged_to_string(
        &document,
        &typeset.layouts,
        &font,
        units_per_em,
        flags,
    );
    std::fs::write(format!("{output}.plain.svg"), &plain).unwrap();
    std::fs::write(format!("{output}.merged.svg"), &merged).unwrap();
    eprintln!("plain: {} bytes, merged: {} bytes", plain.len(), merged.len());
}
