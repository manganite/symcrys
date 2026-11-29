//! Dependency-free timings for point-group catalogue and rank-four tensor queries.

use std::hint::black_box;
use std::time::Instant;

use symcrys::magnetic::{MagneticPointGroupKey, SettingOptions};
use symcrys::{
    CartesianOperation, PointGroupKey, TensorKind, TensorPropertyName, TensorSpec, magnetic,
    orbit_of, point_group_of, site_symmetry_of, tensor_form, tensor_form_of,
};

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

    let ops: Vec<CartesianOperation> = symcrys::operations(PointGroupKey::PgMBar3M)
        .iter()
        .map(Into::into)
        .collect();
    measure(
        "caller group (identify + site + orbit + piezo)",
        200,
        || {
            let pg = point_group_of(black_box(&ops)).unwrap();
            let site = site_symmetry_of(black_box(&ops), black_box([1.0, 1.0, 0.0])).unwrap();
            let orb = orbit_of(black_box(&ops), black_box([1.0, 1.0, 0.0])).unwrap();
            let tf = tensor_form_of(black_box(&ops), TensorPropertyName::Piezoelectric).unwrap();
            (pg, site, orb, tf)
        },
    );
}
