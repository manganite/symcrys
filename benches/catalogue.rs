//! Dependency-free timings for point-group catalogue and rank-four tensor queries.

use std::hint::black_box;
use std::time::Instant;

use symcrys::magnetic::{MagneticPointGroupKey, SettingOptions};
use symcrys::{PointGroupKey, TensorKind, TensorSpec, magnetic, tensor_form};

fn measure<T>(label: &str, iterations: u32, mut query: impl FnMut() -> T) {
    let start = Instant::now();
    black_box(query());
    let first = start.elapsed();
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(query());
    }
    let repeated = start.elapsed() / iterations;
    println!("{label}: first {first:?}, repeated mean {repeated:?} ({iterations} calls)");
}

fn main() {
    let key: MagneticPointGroupKey = "m'-3'm".parse().unwrap();
    let settings = [
        SettingOptions::default(),
        SettingOptions::new().with_index(1),
    ];
    for (label, options) in ["default", "index 1"].into_iter().zip(&settings) {
        measure(label, 20_000, || {
            magnetic::operations_with(black_box(key), black_box(options)).unwrap()
        });
    }

    let spec = TensorSpec::new(4, TensorKind::Polar);
    measure("rank-four tensor", 100, || {
        tensor_form(black_box(PointGroupKey::PgMBar3M), black_box(spec)).unwrap()
    });
}
