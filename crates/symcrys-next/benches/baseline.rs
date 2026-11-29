//! Timings of the heavy calls, first use and repeated, without dependencies.
//!
//! Until the switchover they measure the current crate `symcrys`, the baseline the new
//! implementation is compared with; each building block adds its calls beside them.

use std::hint::black_box;
use std::time::{Duration, Instant};

use symcrys::magnetic::MagneticPointGroupKey;
use symcrys::plane::{self, PlaneGroupKey};
use symcrys::{
    CartesianOperation, PointGroupKey, SymbolForm, SymbolOptions, TensorKind, TensorPropertyName,
    TensorSpec,
};

/// Runs `query` once (first use, with whatever it initialises) and then until `budget` is spent,
/// and prints both times.
fn measure<T>(label: &str, budget: Duration, mut query: impl FnMut() -> T) {
    let start = Instant::now();
    black_box(query());
    let first = start.elapsed();
    let start = Instant::now();
    let mut calls = 0_u32;
    while start.elapsed() < budget || calls < 3 {
        black_box(query());
        calls += 1;
    }
    let repeated = start.elapsed() / calls;
    println!("{label:<52} first {first:>12.3?}   repeated {repeated:>12.3?}   ({calls} calls)");
}

fn main() {
    let budget = Duration::from_millis(300);
    let m3m = PointGroupKey::PgMBar3M;
    let magnetic: MagneticPointGroupKey = "m'-3'm".parse().expect("magnetic key");
    let p6mm: PlaneGroupKey = "p6mm".parse().expect("plane group key");

    println!("Point groups (catalogue)");
    measure("operations of all 122 magnetic groups", budget, || {
        symcrys::magnetic::MAGNETIC_POINT_GROUP_KEYS
            .iter()
            .map(|&k| symcrys::magnetic::operations(k).len())
            .sum::<usize>()
    });
    measure("operations(m-3m)", budget, || {
        symcrys::operations(black_box(m3m))
    });
    measure("magnetic operations(m'-3'm)", budget, || {
        symcrys::magnetic::operations(black_box(magnetic))
    });
    measure("point_group(m-3m)", budget, || {
        symcrys::point_group(black_box(m3m))
    });
    measure("settings(m-3m)", budget, || {
        symcrys::settings(black_box(m3m))
    });
    let full = SymbolOptions::new().with_form(SymbolForm::Full);
    measure("symbol(m-3m, full)", budget, || {
        symcrys::symbol_with(black_box(m3m), &full).expect("symbol")
    });
    measure("find_point_group(\"m-3m\")", budget, || {
        symcrys::find_point_group(black_box("m-3m")).expect("found")
    });
    measure("magnetic find_point_group(\"m'-3'm\")", budget, || {
        symcrys::magnetic::find_point_group(black_box("m'-3'm")).expect("found")
    });
    measure("wyckoff_positions(m-3m)", budget, || {
        symcrys::wyckoff_positions(black_box(m3m))
    });
    measure("crystal_forms(m-3m)", budget, || {
        symcrys::crystal_forms(black_box(m3m))
    });

    println!("Tensors (catalogue)");
    let rank4 = TensorSpec::new(4, TensorKind::Polar);
    measure("tensor_form(m-3m, rank 4 polar)", budget, || {
        symcrys::tensor_form(black_box(m3m), rank4).expect("form")
    });
    measure("tensor_form(m-3m, piezoelectric)", budget, || {
        symcrys::tensor_form(black_box(m3m), TensorPropertyName::Piezoelectric).expect("form")
    });
    measure("allowed_properties(m-3m)", budget, || {
        symcrys::allowed_properties(black_box(m3m))
    });
    measure("magnetic allowed_properties(m'-3'm)", budget, || {
        symcrys::magnetic::allowed_properties(black_box(magnetic))
    });

    println!("Operations of a caller (m-3m as Cartesian matrices)");
    let ops: Vec<CartesianOperation> = symcrys::operations(m3m).iter().map(Into::into).collect();
    measure("point_group_of", budget, || {
        symcrys::point_group_of(black_box(&ops)).expect("group")
    });
    measure("site_symmetry_of [1, 1, 0]", budget, || {
        symcrys::site_symmetry_of(black_box(&ops), [1.0, 1.0, 0.0]).expect("site")
    });
    measure("orbit_of [1, 1, 0]", budget, || {
        symcrys::orbit_of(black_box(&ops), [1.0, 1.0, 0.0]).expect("orbit")
    });
    measure("tensor_form_of piezoelectric", budget, || {
        symcrys::tensor_form_of(black_box(&ops), TensorPropertyName::Piezoelectric).expect("form")
    });

    println!("Plane groups");
    measure("operations(p6mm)", budget, || {
        plane::operations(black_box(p6mm))
    });
    measure("wyckoff_positions(p6mm)", budget, || {
        plane::wyckoff_positions(black_box(p6mm))
    });
    let plane_ops = plane::operations(p6mm);
    measure("plane_group_of(p6mm)", budget, || {
        plane::plane_group_of(black_box(&plane_ops)).expect("group")
    });
}
