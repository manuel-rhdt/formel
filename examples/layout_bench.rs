//! Times layout of every MathML file in a directory with one reused font, cold (first pass, empty
//! shaper caches) and warm (best of the following passes).
//!
//! ```sh
//! cargo run --release --example layout_bench --features mathml_parser -- \
//!     tests/testfiles web/fonts/stixtwo-math.otf
//! ```

use formel::host::MathFont;
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(dir), Some(font_path)) = (args.next(), args.next()) else {
        eprintln!("usage: layout_bench <dir with .xml> <font>");
        std::process::exit(2);
    };
    let data = std::fs::read(&font_path).expect("could not read font");
    let font = Shaper::from_slice(&data, 0).expect("font has a MATH table");
    let units_per_em = font.units_per_em() as f32;

    let documents: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "xml"))
        .filter_map(|p| {
            mathmlparser::parse(std::io::BufReader::new(std::fs::File::open(p).ok()?)).ok()
        })
        .filter(|d| d.root().is_some())
        .collect();

    let pass = || {
        let start = Instant::now();
        for document in &documents {
            let options = StyleOptions {
                font_size: units_per_em,
                ..Default::default()
            };
            std::hint::black_box(formel::layout(document, &font, options));
        }
        start.elapsed()
    };
    let cold = pass();
    let warm = (0..20).map(|_| pass()).min().unwrap();
    println!("{} documents", documents.len());
    println!("cold pass: {cold:?}");
    println!("warm pass (best of 20): {warm:?}");
}
