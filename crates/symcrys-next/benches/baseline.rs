//! Timings of the heavy calls, first use and repeated, without dependencies.
//!
//! Until the switchover they measure the current crate `symcrys`, the baseline the new
//! implementation is compared with; each building block adds its calls beside them.
//!
//! Every case runs in a process of its own, so that "first" is the first use with cold caches:
//! without `--case N` the binary runs itself once per case. The clock is read once per batch of
//! calls, and a batch lasts at least `BATCH`.

use std::hint::black_box;
use std::process::Command;
use std::time::{Duration, Instant};

use symcrys::magnetic::{self, MagneticPointGroupKey, TimeParity};
use symcrys::plane::{self, PlaneGroupKey};
use symcrys::{
    CartesianOperation, PointGroupKey, SettingOptions, SymbolForm, SymbolOptions, TensorKind,
    TensorPropertyName, TensorSpec,
};
use symcrys_next::catalogue::{
    BlackWhitePointGroup, CatalogueKey, CrystalClass, MagneticPointGroup, PlaneGroup, Setting,
};
use symcrys_next::lattice::{
    CoordinateChange, Hkl, LatticeCell, RhombohedralCell, Uvw, cell_transformation,
};
use symcrys_next::math::{Matrix, Rational, Vector};
use symcrys_next::tolerances::Tolerance;

const BUDGET: Duration = Duration::from_millis(300);
const BATCH: Duration = Duration::from_millis(10);

/// A measured call: its label, and its setup, which returns the call. The setup runs before the
/// clock starts and only in the process of its own case.
struct Case {
    group: &'static str,
    label: &'static str,
    setup: fn() -> Box<dyn FnMut()>,
}

fn call<T>(mut query: impl FnMut() -> T + 'static) -> Box<dyn FnMut()> {
    Box::new(move || {
        black_box(query());
    })
}

fn m3m() -> PointGroupKey {
    PointGroupKey::PgMBar3M
}

fn primed_m3m() -> MagneticPointGroupKey {
    "m'-3'm".parse().expect("magnetic key")
}

fn p6mm() -> PlaneGroupKey {
    "p6mm".parse().expect("plane group key")
}

fn caller_m3m() -> Vec<CartesianOperation> {
    symcrys::operations(m3m()).iter().map(Into::into).collect()
}

#[allow(clippy::too_many_lines)]
fn cases() -> Vec<Case> {
    vec![
        Case {
            group: "Point groups (catalogue)",
            label: "operations of all 122 magnetic groups",
            setup: || {
                call(|| {
                    magnetic::MAGNETIC_POINT_GROUP_KEYS
                        .iter()
                        .map(|&k| magnetic::operations(k).len())
                        .sum::<usize>()
                })
            },
        },
        Case {
            group: "Point groups (catalogue)",
            label: "operations(m-3m)",
            setup: || call(|| symcrys::operations(black_box(m3m()))),
        },
        Case {
            group: "Point groups (catalogue)",
            label: "operations(-3m, setting 3: rhombohedral axes)",
            setup: || {
                let options = SettingOptions::new().with_index(3);
                call(move || {
                    symcrys::operations_with(black_box(PointGroupKey::PgBar3M), &options)
                        .expect("setting 3")
                })
            },
        },
        Case {
            group: "Point groups (catalogue)",
            label: "magnetic operations(m'-3'm)",
            setup: || call(|| magnetic::operations(black_box(primed_m3m()))),
        },
        Case {
            group: "Point groups (catalogue)",
            label: "point_group(m-3m)",
            setup: || call(|| symcrys::point_group(black_box(m3m()))),
        },
        Case {
            group: "Point groups (catalogue)",
            label: "settings(m-3m)",
            setup: || call(|| symcrys::settings(black_box(m3m()))),
        },
        Case {
            group: "Point groups (catalogue)",
            label: "symbol(m-3m, full)",
            setup: || {
                let full = SymbolOptions::new().with_form(SymbolForm::Full);
                call(move || symcrys::symbol_with(black_box(m3m()), &full).expect("symbol"))
            },
        },
        Case {
            group: "Point groups (catalogue)",
            label: "find_point_group(\"m-3m\")",
            setup: || call(|| symcrys::find_point_group(black_box("m-3m")).expect("found")),
        },
        Case {
            group: "Point groups (catalogue)",
            label: "magnetic find_point_group(\"m'-3'm\")",
            setup: || call(|| magnetic::find_point_group(black_box("m'-3'm")).expect("found")),
        },
        Case {
            group: "Point groups (catalogue)",
            label: "wyckoff_positions(m-3m)",
            setup: || call(|| symcrys::wyckoff_positions(black_box(m3m()))),
        },
        Case {
            group: "Point groups (catalogue)",
            label: "crystal_forms(m-3m)",
            setup: || call(|| symcrys::crystal_forms(black_box(m3m()))),
        },
        Case {
            group: "Tensors (catalogue)",
            label: "tensor_form(m-3m, rank 4 polar)",
            setup: || {
                let spec = TensorSpec::new(4, TensorKind::Polar);
                call(move || symcrys::tensor_form(black_box(m3m()), spec).expect("form"))
            },
        },
        Case {
            group: "Tensors (catalogue)",
            label: "tensor_form(6/mmm, rank 4 polar)",
            setup: || {
                let spec = TensorSpec::new(4, TensorKind::Polar);
                call(move || {
                    symcrys::tensor_form(black_box(PointGroupKey::Pg6OverMmm), spec).expect("form")
                })
            },
        },
        Case {
            group: "Tensors (catalogue)",
            label: "magnetic tensor_form(m-3m1', rank 4 polar, time-odd)",
            setup: || {
                let key: MagneticPointGroupKey = "m-3m1'".parse().expect("grey key");
                let spec = magnetic::TensorSpec::new(4, TensorKind::Polar, TimeParity::Odd);
                call(move || magnetic::tensor_form(black_box(key), spec).expect("form"))
            },
        },
        Case {
            group: "Tensors (catalogue)",
            label: "tensor_form(m-3m, piezoelectric)",
            setup: || {
                call(|| {
                    symcrys::tensor_form(black_box(m3m()), TensorPropertyName::Piezoelectric)
                        .expect("form")
                })
            },
        },
        Case {
            group: "Tensors (catalogue)",
            label: "allowed_properties(m-3m)",
            setup: || call(|| symcrys::allowed_properties(black_box(m3m()))),
        },
        Case {
            group: "Tensors (catalogue)",
            label: "magnetic allowed_properties(m'-3'm)",
            setup: || call(|| magnetic::allowed_properties(black_box(primed_m3m()))),
        },
        Case {
            group: "Operations of a caller (m-3m as Cartesian matrices)",
            label: "point_group_of",
            setup: || {
                let ops = caller_m3m();
                call(move || symcrys::point_group_of(black_box(&ops)).expect("group"))
            },
        },
        Case {
            group: "Operations of a caller (m-3m as Cartesian matrices)",
            label: "site_symmetry_of [1, 1, 0]",
            setup: || {
                let ops = caller_m3m();
                call(move || {
                    symcrys::site_symmetry_of(black_box(&ops), [1.0, 1.0, 0.0]).expect("site")
                })
            },
        },
        Case {
            group: "Operations of a caller (m-3m as Cartesian matrices)",
            label: "orbit_of [1, 1, 0]",
            setup: || {
                let ops = caller_m3m();
                call(move || symcrys::orbit_of(black_box(&ops), [1.0, 1.0, 0.0]).expect("orbit"))
            },
        },
        Case {
            group: "Operations of a caller (m-3m as Cartesian matrices)",
            label: "tensor_form_of piezoelectric",
            setup: || {
                let ops = caller_m3m();
                call(move || {
                    symcrys::tensor_form_of(black_box(&ops), TensorPropertyName::Piezoelectric)
                        .expect("form")
                })
            },
        },
        Case {
            group: "New implementation: math",
            label: "integer 3×3 product (entries below 2³¹)",
            setup: || {
                let w = Matrix::new([[0_i64, -1, 0], [1, -1, 0], [0, 0, 1]]);
                call(move || black_box(w).checked_mul(&black_box(w)).expect("product"))
            },
        },
        Case {
            group: "New implementation: math",
            label: "integer 3×3 determinant",
            setup: || {
                let w = Matrix::new([[2_i64, -1, 3], [1, 4, 0], [5, 0, 1]]);
                call(move || black_box(w).det().expect("det"))
            },
        },
        Case {
            group: "New implementation: math",
            label: "integer 3×3 inverse (rational)",
            setup: || {
                let w = Matrix::new([[2_i64, -1, 3], [1, 4, 0], [5, 0, 1]]);
                call(move || black_box(w).inverse().expect("inverse"))
            },
        },
        Case {
            group: "New implementation: math",
            label: "rational 3×3 inverse (small denominators)",
            setup: || {
                let r = |n, d| Rational::new(n, d).expect("rational");
                let m = Matrix::new([
                    [r(1, 2), r(1, 3), r(0, 1)],
                    [r(0, 1), r(2, 1), r(-1, 4)],
                    [r(1, 1), r(0, 1), r(3, 5)],
                ]);
                call(move || black_box(m).inverse().expect("inverse"))
            },
        },
        Case {
            group: "New implementation: math",
            label: "rational 3×3 inverse (denominators near 2⁹⁰ per row, wide path)",
            setup: || {
                // diag(1/q) · U · diag(1/p) with U unimodular: an inverse that fits.
                let (p, q) = (
                    [1_999_999_973_i64, 1_999_999_943, 1_999_999_927],
                    [7_i64, 11, 13],
                );
                let u = [[1_i64, 1, 0], [0, 1, 1], [1, 0, 0]];
                let m: Matrix<Rational, 3> = Matrix::new(std::array::from_fn(|i| {
                    std::array::from_fn(|j| Rational::new(u[i][j], q[i] * p[j]).expect("rational"))
                }));
                call(move || black_box(m).inverse().expect("inverse"))
            },
        },
        Case {
            group: "New implementation: math",
            label: "f64 3×3 determinant",
            setup: || {
                let m = Matrix::new([[0.5_f64, -0.866, 0.0], [0.866, 0.5, 0.0], [0.0, 0.0, 1.0]]);
                call(move || black_box(m).det().expect("det"))
            },
        },
        Case {
            group: "New implementation: math",
            label: "f64 3×3 inverse",
            setup: || {
                let m = Matrix::new([[0.5_f64, -0.866, 0.0], [0.866, 0.5, 0.0], [0.0, 0.0, 1.0]]);
                call(move || black_box(m).inverse().expect("inverse"))
            },
        },
        Case {
            group: "New implementation: math",
            label: "f64 3×3 product",
            setup: || {
                let m = Matrix::new([[0.5_f64, -0.866, 0.0], [0.866, 0.5, 0.0], [0.0, 0.0, 1.0]]);
                call(move || black_box(m).checked_mul(&black_box(m)).expect("product"))
            },
        },
        Case {
            group: "New implementation: math",
            label: "f64 unit vector",
            setup: || {
                let v = Vector::new([1.0_f64, 1.0, 0.0]);
                call(move || black_box(v).normalize().expect("unit"))
            },
        },
        Case {
            group: "New implementation: lattice",
            label: "change of coordinates from f64 (hR, 1/3)",
            setup: || {
                let third = 1.0 / 3.0;
                let p = Matrix::new([
                    [2.0 * third, -third, -third],
                    [third, third, -2.0 * third],
                    [third, third, third],
                ]);
                let shift = Vector::new([0.25, 0.0, 0.123_4]);
                call(move || {
                    CoordinateChange::from_f64(
                        &black_box(p),
                        &black_box(shift),
                        Tolerance::default(),
                    )
                    .expect("a change")
                })
            },
        },
        Case {
            group: "New implementation: lattice",
            label: "cell_transformation(hR R1 → C3)",
            setup: || {
                let from = LatticeCell::HR(RhombohedralCell::default());
                let to = LatticeCell::HR(RhombohedralCell::C3);
                call(move || cell_transformation(black_box(from), black_box(to)).expect("cells"))
            },
        },
        Case {
            group: "Plane groups",
            label: "operations(p6mm)",
            setup: || call(|| plane::operations(black_box(p6mm()))),
        },
        Case {
            group: "Plane groups",
            label: "wyckoff_positions(p6mm)",
            setup: || call(|| plane::wyckoff_positions(black_box(p6mm()))),
        },
        Case {
            group: "Plane groups",
            label: "plane_group_of(p6mm)",
            setup: || {
                let ops = plane::operations(p6mm());
                call(move || plane::plane_group_of(black_box(&ops)).expect("group"))
            },
        },
        Case {
            group: "New implementation: catalogue",
            label: "operations(m-3m)",
            setup: || {
                call(|| {
                    black_box(CrystalClass::MBar3M)
                        .default_setting()
                        .operations()
                })
            },
        },
        Case {
            group: "New implementation: catalogue",
            label: "operations(-3m, setting 3: rhombohedral axes)",
            setup: || {
                call(|| {
                    black_box(CrystalClass::Bar3M)
                        .setting(3)
                        .map(Setting::<CrystalClass>::operations)
                })
            },
        },
        Case {
            group: "New implementation: catalogue",
            label: "operations of every setting of the 32 classes",
            setup: || {
                call(|| {
                    CrystalClass::ALL
                        .iter()
                        .flat_map(|c| c.settings())
                        .map(|s| s.operations().len())
                        .sum::<usize>()
                })
            },
        },
        Case {
            group: "New implementation: catalogue",
            label: "magnetic operations(m'-3'm)",
            setup: || {
                call(|| {
                    MagneticPointGroup::BlackWhite(black_box(BlackWhitePointGroup::MPBar3PM))
                        .default_setting()
                        .operations()
                })
            },
        },
        Case {
            group: "New implementation: catalogue",
            label: "symbols of every setting of the 122 magnetic groups (four forms)",
            setup: || {
                call(|| {
                    MagneticPointGroup::ALL
                        .iter()
                        .flat_map(|g| g.settings())
                        .map(|s| {
                            let g = s.key();
                            s.symbol().len()
                                + s.full_symbol().len()
                                + g.schoenflies().len()
                                + g.shubnikov().len()
                        })
                        .sum::<usize>()
                })
            },
        },
        Case {
            group: "New implementation: catalogue",
            label: "\"m'-3'm\".parse::<MagneticPointGroup>()",
            setup: || call(|| black_box("m'-3'm").parse::<MagneticPointGroup>()),
        },
        Case {
            group: "New implementation: catalogue",
            label: "\"m-3m\".parse::<CrystalClass>()",
            setup: || call(|| black_box("m-3m").parse::<CrystalClass>()),
        },
        Case {
            group: "New implementation: catalogue",
            label: "operations(p6mm)",
            setup: || call(|| black_box(PlaneGroup::P6mm).default_setting().operations()),
        },
        Case {
            group: "New implementation: catalogue",
            label: "\"p 4 g m\".parse::<PlaneGroup>()",
            setup: || call(|| black_box("p 4 g m").parse::<PlaneGroup>()),
        },
        Case {
            group: "New implementation: analysis",
            label: "wyckoff_positions(m-3m)",
            setup: || {
                call(|| {
                    black_box(CrystalClass::MBar3M)
                        .default_setting()
                        .wyckoff_positions()
                })
            },
        },
        Case {
            group: "New implementation: tensor",
            label: "tensor_form(m-3m, rank 4, pairs exchangeable), each setting new",
            setup: || {
                use symcrys_next::tensor::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec};
                let spec = TensorSpec::new(
                    TensorRank::Four,
                    TensorKind::Polar,
                    IntrinsicSymmetry::SymmetricPairsExchangeable,
                )
                .expect("a specification");
                call(move || {
                    black_box(CrystalClass::MBar3M)
                        .default_setting()
                        .tensor_form(black_box(spec))
                        .parameters()
                        .len()
                })
            },
        },
        Case {
            group: "New implementation: tensor",
            label: "CartesianGroup::new + tensor_form(m-3m rounded to 6 decimals, piezoelectric)",
            setup: || {
                use symcrys_next::tensor::TensorProperty;
                let ops: Vec<symcrys_next::cartesian::CartesianOp> = CrystalClass::MBar3M
                    .default_setting()
                    .cartesian_operations()
                    .iter()
                    .map(|o| {
                        let m = o
                            .matrix()
                            .rows()
                            .map(|r| r.map(|x| (x * 1e6).round() / 1e6));
                        symcrys_next::cartesian::CartesianOp::new(m, o.time_reversal())
                            .expect("finite")
                    })
                    .collect();
                call(move || {
                    let g = symcrys_next::cartesian::CartesianGroup::new(
                        black_box(&ops),
                        Tolerance::new(1e-4).expect("a tolerance"),
                    )
                    .expect("a group");
                    g.tensor_form(TensorProperty::Piezoelectric.spec())
                        .expect("a form")
                        .parameters()
                        .len()
                })
            },
        },
        Case {
            group: "New implementation: tensor",
            label: "Tensor::rotated(rank 4, components near 1)",
            setup: || rotation_case(0),
        },
        Case {
            group: "New implementation: tensor",
            label: "Tensor::rotated(rank 4, components near 2^700)",
            setup: || rotation_case(700),
        },
        Case {
            group: "New implementation: cartesian",
            label: "CartesianGroup::new + point_group(m-3m rounded to 6 decimals)",
            setup: || {
                let ops: Vec<symcrys_next::cartesian::CartesianOp> = CrystalClass::MBar3M
                    .default_setting()
                    .cartesian_operations()
                    .iter()
                    .map(|o| {
                        let m = o
                            .matrix()
                            .rows()
                            .map(|r| r.map(|x| (x * 1e6).round() / 1e6));
                        symcrys_next::cartesian::CartesianOp::new(m, o.time_reversal())
                            .expect("finite")
                    })
                    .collect();
                call(move || {
                    symcrys_next::cartesian::CartesianGroup::new(
                        black_box(&ops),
                        symcrys_next::tolerances::Tolerance::default(),
                    )
                    .map(|g| g.point_group())
                })
            },
        },
        Case {
            group: "New implementation: analysis",
            label: "residual_operations_of(m-3m, tetragonal cell)",
            setup: || {
                let lattice =
                    symcrys_next::lattice::Lattice::new(symcrys_next::math::Matrix::new([
                        [2.0, 0.0, 0.0],
                        [0.0, 2.0, 0.0],
                        [0.0, 0.0, 3.0],
                    ]))
                    .expect("a cell");
                call(move || {
                    symcrys_next::analysis::residual_operations_of(
                        CrystalClass::MBar3M.default_setting().operations(),
                        black_box(&lattice),
                        symcrys_next::tolerances::Tolerance::default(),
                    )
                })
            },
        },
        Case {
            group: "New implementation: analysis",
            label: "crystal_forms(m-3m)",
            setup: || {
                call(|| {
                    black_box(CrystalClass::MBar3M)
                        .default_setting()
                        .crystal_forms()
                })
            },
        },
        Case {
            group: "New implementation: analysis",
            label: "orbit(m-3m, (321))",
            setup: || {
                call(|| {
                    CrystalClass::MBar3M
                        .default_setting()
                        .orbit(black_box(Hkl([3, 2, 1])))
                })
            },
        },
        Case {
            group: "New implementation: analysis",
            label: "site_symmetry(m-3m, [110])",
            setup: || {
                call(|| {
                    CrystalClass::MBar3M
                        .default_setting()
                        .site_symmetry(black_box(Uvw([1, 1, 0])))
                })
            },
        },
        Case {
            group: "New implementation: catalogue",
            label: "operations of every setting of the 122 magnetic groups",
            setup: || {
                call(|| {
                    MagneticPointGroup::ALL
                        .iter()
                        .flat_map(|g| g.settings())
                        .map(|s| s.operations().len())
                        .sum::<usize>()
                })
            },
        },
    ]
}

/// Times one case: the first call, then batches of calls until `BUDGET` is spent.
fn run(case: &Case) {
    let mut query = (case.setup)();
    let start = Instant::now();
    query();
    let first = start.elapsed();

    let mut batch = 1_u32;
    loop {
        let start = Instant::now();
        for _ in 0..batch {
            query();
        }
        if start.elapsed() >= BATCH || batch >= 1 << 24 {
            break;
        }
        batch *= 2;
    }
    let start = Instant::now();
    let mut calls = 0_u32;
    while start.elapsed() < BUDGET {
        for _ in 0..batch {
            query();
        }
        calls += batch;
    }
    let repeated = start.elapsed() / calls;
    println!(
        "{:<56} first {first:>12.3?}   repeated {repeated:>12.3?}   ({calls} calls)",
        case.label
    );
}

/// A rank-4 tensor without index symmetry, scaled by `2^k`, rotated by a general proper rotation.
fn rotation_case(k: i32) -> Box<dyn FnMut()> {
    use symcrys_next::cartesian::OrthogonalMatrix;
    use symcrys_next::tensor::{IntrinsicSymmetry, Tensor, TensorKind, TensorRank, TensorSpec};
    let spec = TensorSpec::new(
        TensorRank::Four,
        TensorKind::Axial,
        IntrinsicSymmetry::General,
    )
    .expect("a specification");
    let components: Vec<f64> = (0..81)
        .map(f64::from)
        .map(|n| ((1.7 * n + 0.3).sin() + 0.1 * n) * 2f64.powi(k))
        .collect();
    let tensor = Tensor::new(spec, components, Tolerance::default()).expect("a tensor");
    let (s, c) = 0.7_f64.sin_cos();
    let rotation = OrthogonalMatrix::new(
        [
            [c, -s, 0.0],
            [s * 0.6, c * 0.6, -0.8],
            [s * 0.8, c * 0.8, 0.6],
        ],
        Tolerance::default(),
    )
    .expect("orthogonal");
    call(move || {
        black_box(&tensor)
            .rotated(black_box(&rotation))
            .expect("representable")
    })
}

fn main() {
    let cases = cases();
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--case") {
        let n: usize = args
            .get(i + 1)
            .and_then(|n| n.parse().ok())
            .expect("--case takes the number of a case");
        run(&cases[n]);
        return;
    }
    let exe = std::env::current_exe().expect("the path of this benchmark");
    let mut group = "";
    for (n, case) in cases.iter().enumerate() {
        if case.group != group {
            group = case.group;
            println!("{group}");
        }
        let status = Command::new(&exe)
            .args(["--case", &n.to_string()])
            .status()
            .expect("the benchmark runs itself");
        assert!(status.success(), "case {n} ({}) failed", case.label);
    }
}
