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
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

/// Counts allocations, to see what a change does besides the time.
struct Counting;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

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
    let before = ALLOCATIONS.load(Relaxed);
    let cold = pass();
    let cold_allocations = ALLOCATIONS.load(Relaxed) - before;
    let before = ALLOCATIONS.load(Relaxed);
    pass();
    let warm_allocations = ALLOCATIONS.load(Relaxed) - before;
    let warm = (0..20).map(|_| pass()).min().unwrap();
    println!("{} documents", documents.len());
    println!("cold pass: {cold:?}");
    println!("allocations: {cold_allocations} cold, {warm_allocations} warm");
    println!("warm pass (best of 20): {warm:?}");
}
