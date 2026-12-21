//! Timings of the heavy calls, first use and repeated, without dependencies.
//!
//! Every case runs in a process of its own, so that "first" is the first use with cold caches:
//! without `--case N` the binary runs itself once per case. The clock is read once per batch of
//! calls, and a batch lasts at least `BATCH`.

use std::hint::black_box;
use std::process::Command;
use std::time::{Duration, Instant};

use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::{LatticeBasis, LatticeCell, RhombohedralCell};
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::plane_groups::PlaneGroup;
use symcrys::{
    AffineGroup, AffineOp, CatalogueKey, CoordinateChange, Hkl, Matrix, NonMagnetic, Rational,
    Setting, Tolerance, Uvw, Vector, WyckoffDistanceOptions,
};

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

#[allow(clippy::too_many_lines)]
fn cases() -> Vec<Case> {
    vec![
        Case {
            group: "Numbers and matrices",
            label: "integer 3×3 product (entries below 2³¹)",
            setup: || {
                let w = Matrix::new([[0_i64, -1, 0], [1, -1, 0], [0, 0, 1]]);
                call(move || black_box(w).checked_mul(&black_box(w)).expect("product"))
            },
        },
        Case {
            group: "Numbers and matrices",
            label: "integer 3×3 determinant",
            setup: || {
                let w = Matrix::new([[2_i64, -1, 3], [1, 4, 0], [5, 0, 1]]);
                call(move || black_box(w).det().expect("det"))
            },
        },
        Case {
            group: "Numbers and matrices",
            label: "integer 3×3 inverse (rational)",
            setup: || {
                let w = Matrix::new([[2_i64, -1, 3], [1, 4, 0], [5, 0, 1]]);
                call(move || black_box(w).inverse().expect("inverse"))
            },
        },
        Case {
            group: "Numbers and matrices",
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
            group: "Numbers and matrices",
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
            group: "Numbers and matrices",
            label: "f64 3×3 determinant",
            setup: || {
                let m = Matrix::new([[0.5_f64, -0.866, 0.0], [0.866, 0.5, 0.0], [0.0, 0.0, 1.0]]);
                call(move || black_box(m).det().expect("det"))
            },
        },
        Case {
            group: "Numbers and matrices",
            label: "f64 3×3 inverse",
            setup: || {
                let m = Matrix::new([[0.5_f64, -0.866, 0.0], [0.866, 0.5, 0.0], [0.0, 0.0, 1.0]]);
                call(move || black_box(m).inverse().expect("inverse"))
            },
        },
        Case {
            group: "Numbers and matrices",
            label: "f64 3×3 product",
            setup: || {
                let m = Matrix::new([[0.5_f64, -0.866, 0.0], [0.866, 0.5, 0.0], [0.0, 0.0, 1.0]]);
                call(move || black_box(m).checked_mul(&black_box(m)).expect("product"))
            },
        },
        Case {
            group: "Numbers and matrices",
            label: "f64 unit vector",
            setup: || {
                let v = Vector::new([1.0_f64, 1.0, 0.0]);
                call(move || black_box(v).normalised().expect("unit"))
            },
        },
        Case {
            group: "Lattices",
            label: "CoordinateChange::read_with(hR, 1/3)",
            setup: || {
                let third = 1.0 / 3.0;
                let p = Matrix::new([
                    [2.0 * third, -third, -third],
                    [third, third, -2.0 * third],
                    [third, third, third],
                ]);
                let shift = Vector::new([0.25, 0.0, 0.125]);
                call(move || {
                    CoordinateChange::read_with(
                        black_box(p),
                        black_box(shift),
                        Tolerance::default(),
                    )
                    .expect("a change")
                })
            },
        },
        Case {
            group: "Lattices",
            label: "CoordinateChange::read_with refused (shift 0.1234)",
            setup: || {
                let third = 1.0 / 3.0;
                let p = Matrix::new([
                    [2.0 * third, -third, -third],
                    [third, third, -2.0 * third],
                    [third, third, third],
                ]);
                let shift = Vector::new([0.25, 0.0, 0.123_4]);
                call(move || {
                    CoordinateChange::read_with(
                        black_box(p),
                        black_box(shift),
                        Tolerance::default(),
                    )
                    .expect_err("a shift that is no written fraction")
                })
            },
        },
        Case {
            group: "Lattices",
            label: "LatticeCell::change_to(hR R1 → C3)",
            setup: || {
                let from = LatticeCell::HR(RhombohedralCell::default());
                let to = LatticeCell::HR(RhombohedralCell::C3);
                call(move || black_box(from).change_to(black_box(to)).expect("cells"))
            },
        },
        Case {
            group: "Catalogue",
            label: "operations(m-3m)",
            setup: || {
                call(|| {
                    black_box(CrystalClass::MBar3M)
                        .standard_setting()
                        .operations()
                })
            },
        },
        Case {
            group: "Catalogue",
            label: "settings(m-3m)",
            setup: || call(|| black_box(CrystalClass::MBar3M).settings().len()),
        },
        Case {
            group: "Catalogue",
            label: "properties(m-3m): order, system, centrosymmetric, polar, enantiomorphic, Laue class",
            setup: || {
                call(|| {
                    let c = black_box(CrystalClass::MBar3M);
                    (
                        c.order(),
                        c.crystal_system(),
                        c.is_centrosymmetric(),
                        c.is_polar(),
                        c.is_enantiomorphic(),
                        c.laue_class(),
                    )
                })
            },
        },
        Case {
            group: "Catalogue",
            label: "full_symbol(m-3m)",
            setup: || {
                call(|| {
                    black_box(CrystalClass::MBar3M)
                        .standard_setting()
                        .full_symbol()
                })
            },
        },
        Case {
            group: "Catalogue",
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
            group: "Catalogue",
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
            group: "Catalogue",
            label: "magnetic operations(m'-3'm)",
            setup: || {
                call(|| {
                    MagneticPointGroup::BlackWhite(black_box(BlackWhitePointGroup::MPBar3PM))
                        .standard_setting()
                        .operations()
                })
            },
        },
        Case {
            group: "Catalogue",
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
                                + g.schoenflies_symbol().len()
                                + g.shubnikov_symbol().len()
                        })
                        .sum::<usize>()
                })
            },
        },
        Case {
            group: "Catalogue",
            label: "\"m'-3'm\".parse::<MagneticPointGroup>()",
            setup: || call(|| black_box("m'-3'm").parse::<MagneticPointGroup>()),
        },
        Case {
            group: "Catalogue",
            label: "\"m-3m\".parse::<CrystalClass>()",
            setup: || call(|| black_box("m-3m").parse::<CrystalClass>()),
        },
        Case {
            group: "Catalogue",
            label: "operations(p6mm)",
            setup: || call(|| black_box(PlaneGroup::P6mm).standard_setting().operations()),
        },
        Case {
            group: "Catalogue",
            label: "\"p 4 g m\".parse::<PlaneGroup>()",
            setup: || call(|| black_box("p 4 g m").parse::<PlaneGroup>()),
        },
        Case {
            group: "Catalogue",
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
        Case {
            group: "Analysis",
            label: "wyckoff_positions(m-3m)",
            setup: || {
                call(|| {
                    black_box(CrystalClass::MBar3M)
                        .standard_setting()
                        .wyckoff_positions()
                })
            },
        },
        Case {
            group: "Analysis",
            label: "LatticeBasis::operations_in_bravais_group(m-3m, tetragonal cell)",
            setup: || {
                let lattice = symcrys::lattices::LatticeBasis::new(symcrys::Matrix::new([
                    [2.0, 0.0, 0.0],
                    [0.0, 2.0, 0.0],
                    [0.0, 0.0, 3.0],
                ]))
                .expect("a cell");
                call(move || {
                    black_box(&lattice).operations_in_bravais_group_with(
                        CrystalClass::MBar3M.standard_setting().operations(),
                        symcrys::Tolerance::default(),
                    )
                })
            },
        },
        Case {
            group: "Analysis",
            label: "crystal_forms(m-3m)",
            setup: || {
                call(|| {
                    black_box(CrystalClass::MBar3M)
                        .standard_setting()
                        .crystal_forms()
                })
            },
        },
        Case {
            group: "Analysis",
            label: "orbit(m-3m, (321))",
            setup: || {
                call(|| {
                    CrystalClass::MBar3M
                        .standard_setting()
                        .orbit(black_box(Hkl([3, 2, 1])))
                })
            },
        },
        Case {
            group: "Analysis",
            label: "site_symmetry(m-3m, [110])",
            setup: || {
                call(|| {
                    CrystalClass::MBar3M
                        .standard_setting()
                        .site_symmetry(black_box(Uvw([1, 1, 0])))
                })
            },
        },
        Case {
            group: "Analysis",
            label: "wyckoff_positions(p6mm)",
            setup: || {
                call(|| {
                    black_box(PlaneGroup::P6mm)
                        .standard_setting()
                        .wyckoff_positions()
                })
            },
        },
        Case {
            group: "Tensors",
            label: "tensor_form(m-3m, rank 4, pairs exchangeable)",
            setup: || {
                use symcrys::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec};
                let spec = TensorSpec::new(
                    TensorRank::Four,
                    TensorKind::Polar,
                    IntrinsicSymmetry::SymmetricPairsExchangeable,
                )
                .expect("a specification");
                call(move || {
                    black_box(CrystalClass::MBar3M)
                        .standard_setting()
                        .tensor_form(black_box(spec))
                        .parameters()
                        .len()
                })
            },
        },
        Case {
            group: "Tensors",
            label: "Tensor::rotated(rank 4, components near 1)",
            setup: || rotation_case(0, General),
        },
        Case {
            group: "Tensors",
            label: "Tensor::rotated(rank 4, components near 2^700)",
            setup: || rotation_case(700, General),
        },
        Case {
            group: "Tensors",
            label: "tensor_form(m-3m, rank 4 polar)",
            setup: || {
                use symcrys::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec};
                let spec = TensorSpec::new(
                    TensorRank::Four,
                    TensorKind::Polar,
                    IntrinsicSymmetry::General,
                )
                .expect("a specification");
                call(move || {
                    black_box(CrystalClass::MBar3M)
                        .standard_setting()
                        .tensor_form(black_box(spec))
                        .parameters()
                        .len()
                })
            },
        },
        Case {
            group: "Tensors",
            label: "tensor_form(6/mmm, rank 4 polar)",
            setup: || {
                use symcrys::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec};
                let spec = TensorSpec::new(
                    TensorRank::Four,
                    TensorKind::Polar,
                    IntrinsicSymmetry::General,
                )
                .expect("a specification");
                call(move || {
                    black_box(CrystalClass::_6OverMmm)
                        .standard_setting()
                        .tensor_form(black_box(spec))
                        .parameters()
                        .len()
                })
            },
        },
        Case {
            group: "Tensors",
            label: "magnetic tensor_form(m-3m1', rank 4 polar, time-odd)",
            setup: || {
                use symcrys::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec};
                use symcrys::{MagneticTensorSpec, TimeParity};
                let spec = TensorSpec::new(
                    TensorRank::Four,
                    TensorKind::Polar,
                    IntrinsicSymmetry::General,
                )
                .expect("a specification");
                let spec = MagneticTensorSpec::new(spec, TimeParity::Odd);
                call(move || {
                    black_box(MagneticPointGroup::Grey(CrystalClass::MBar3M))
                        .standard_setting()
                        .tensor_form(black_box(spec))
                        .parameters()
                        .len()
                })
            },
        },
        Case {
            group: "Tensors",
            label: "tensor_form(m-3m, piezoelectric)",
            setup: || {
                use symcrys::TensorProperty;
                call(|| {
                    black_box(CrystalClass::MBar3M)
                        .standard_setting()
                        .tensor_form(TensorProperty::Piezoelectric.spec())
                        .parameters()
                        .len()
                })
            },
        },
        Case {
            group: "Tensors",
            label: "allowed_properties(m-3m)",
            setup: || call(|| black_box(CrystalClass::MBar3M).allowed_properties().len()),
        },
        Case {
            group: "Tensors",
            label: "magnetic allowed_properties(m'-3'm)",
            setup: || {
                let group: MagneticPointGroup = "m'-3'm".parse().expect("a magnetic point group");
                call(move || black_box(group).allowed_properties().len())
            },
        },
        Case {
            group: "Groups of a caller",
            label: "CartesianGroup::new(m-3m, exact)",
            setup: || {
                let ops = CrystalClass::MBar3M
                    .standard_setting()
                    .cartesian_operations()
                    .to_vec();
                call(move || symcrys::CartesianGroup::new(black_box(&ops)).expect("a group"))
            },
        },
        Case {
            group: "Groups of a caller",
            label: "CartesianGroup::new + tensor_form(m-3m rounded to 6 decimals, piezoelectric)",
            setup: || {
                use symcrys::TensorProperty;
                let ops: Vec<symcrys::CartesianOp<3>> = CrystalClass::MBar3M
                    .standard_setting()
                    .cartesian_operations()
                    .iter()
                    .map(|o| {
                        let m = o
                            .matrix()
                            .rows()
                            .map(|r| r.map(|x| (x * 1e6).round() / 1e6));
                        symcrys::CartesianOp::new(m, o.time_reversal()).expect("finite")
                    })
                    .collect();
                call(move || {
                    let g = symcrys::CartesianGroup::new_with(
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
            group: "Groups of a caller",
            label: "CartesianGroup::new + point_group(m-3m rounded to 6 decimals)",
            setup: || {
                let ops: Vec<symcrys::CartesianOp<3>> = CrystalClass::MBar3M
                    .standard_setting()
                    .cartesian_operations()
                    .iter()
                    .map(|o| {
                        let m = o
                            .matrix()
                            .rows()
                            .map(|r| r.map(|x| (x * 1e6).round() / 1e6));
                        symcrys::CartesianOp::new(m, o.time_reversal()).expect("finite")
                    })
                    .collect();
                call(move || {
                    symcrys::CartesianGroup::new_with(
                        black_box(&ops),
                        symcrys::Tolerance::default(),
                    )
                    .map(|g| g.point_group())
                })
            },
        },
        Case {
            group: "Groups of a caller",
            label: "CartesianGroup::site_symmetry(m-3m, [110])",
            setup: || {
                let group = symcrys::CartesianGroup::new(
                    CrystalClass::MBar3M
                        .standard_setting()
                        .cartesian_operations(),
                )
                .expect("a group");
                let direction = Vector::new([1.0, 1.0, 0.0]);
                call(move || {
                    group
                        .site_symmetry(black_box(direction))
                        .expect("a site symmetry")
                })
            },
        },
        Case {
            group: "Groups of a caller",
            label: "CartesianGroup::orbit(m-3m, [110])",
            setup: || {
                let group = symcrys::CartesianGroup::new(
                    CrystalClass::MBar3M
                        .standard_setting()
                        .cartesian_operations(),
                )
                .expect("a group");
                let direction = Vector::new([1.0, 1.0, 0.0]);
                call(move || group.orbit(black_box(direction)).expect("an orbit"))
            },
        },
        Case {
            group: "Groups of a caller",
            label: "AffineGroup::new + space_group(p6mm)",
            setup: || {
                let ops = PlaneGroup::P6mm.standard_setting().operations();
                call(move || {
                    symcrys::AffineGroup::new(black_box(ops))
                        .expect("a group")
                        .space_group()
                        .expect("identified")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm Wyckoff distances, generic point",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                call(move || {
                    s.wyckoff_distances(Vector::new([0.123, 0.377]))
                        .expect("distances")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm Wyckoff distances, subnormal point",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                call(move || {
                    s.wyckoff_distances(Vector::new([1e-310, 3e-310]))
                        .expect("distances")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm Wyckoff distances in a basis, subnormal point",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                let basis = LatticeBasis::new(Matrix::new([[1.0, -0.5], [0.0, 3f64.sqrt() / 2.0]]))
                    .expect("a basis");
                let options = WyckoffDistanceOptions::default().lattice_basis(basis);
                call(move || {
                    s.wyckoff_distances_with(Vector::new([1e-310, 3e-310]), options)
                        .expect("distances")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm site symmetry, generic point",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                call(move || {
                    s.site_symmetry_with(Vector::new([0.123, 0.377]), Tolerance::default())
                        .expect("site")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm site symmetry, subnormal point",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                call(move || {
                    s.site_symmetry_with(Vector::new([1e-310, 3e-310]), Tolerance::default())
                        .expect("site")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "Fm-3m of a caller, site symmetry, point on a mirror (0.1, 0.2, 0.3)",
            setup: || {
                let group = face_centred_cubic();
                call(move || {
                    group
                        .site_symmetry(Vector::new([0.1, 0.2, 0.3]))
                        .expect("site")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "Fm-3m of a caller, site symmetry, subnormal point",
            setup: || {
                let group = face_centred_cubic();
                call(move || {
                    group
                        .site_symmetry(Vector::new([1e-310, 2e-310, 3e-310]))
                        .expect("site")
                })
            },
        },
        Case {
            group: "Tensors",
            label: "Tensor::rotated(rank 4, pairs exchangeable, near 1)",
            setup: || rotation_case(0, PairsExchangeable),
        },
        Case {
            group: "Tensors",
            label: "Tensor::rotated(rank 4, totally symmetric, near 1)",
            setup: || rotation_case(0, TotallySymmetric),
        },
        Case {
            group: "Points in floating point",
            label: "p6mm site symmetry, special point (1/3, 2/3)",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                call(move || {
                    s.site_symmetry(black_box(Vector::new([1.0 / 3.0, 2.0 / 3.0])))
                        .expect("site")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm site symmetry, exact point (1/3, 2/3)",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                let x = Vector::new([third(1), third(2)]);
                call(move || s.site_symmetry(black_box(x)).expect("site"))
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm orbit, special point (1/3, 2/3)",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                call(move || {
                    s.orbit(black_box(Vector::new([1.0 / 3.0, 2.0 / 3.0])))
                        .expect("orbit")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm orbit, exact point (1/3, 2/3)",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                let x = Vector::new([third(1), third(2)]);
                call(move || s.orbit(black_box(x)).expect("orbit"))
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm Wyckoff position, point near the line (x, 0)",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                call(move || {
                    s.wyckoff_position(black_box(Vector::new([0.3, 1e-9])))
                        .expect("position")
                })
            },
        },
        Case {
            group: "Points in floating point",
            label: "p6mm Wyckoff position, exact point (3/10, 0)",
            setup: || {
                let s = PlaneGroup::P6mm.standard_setting();
                let x = Vector::new([Rational::new(3, 10).expect("rational"), Rational::ZERO]);
                call(move || s.wyckoff_position(black_box(x)).expect("position"))
            },
        },
        Case {
            group: "Points in floating point",
            label: "AffineGroup p6mm site symmetry, special point (1/3, 2/3)",
            setup: || {
                let group = AffineGroup::new(PlaneGroup::P6mm.standard_setting().operations())
                    .expect("a group");
                call(move || {
                    group
                        .site_symmetry(black_box(Vector::new([1.0 / 3.0, 2.0 / 3.0])))
                        .expect("site")
                })
            },
        },
    ]
}

/// n/3.
fn third(n: i64) -> Rational {
    Rational::new(n, 3).expect("rational")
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

/// Fm3̄m as a caller's group: the 48 signed permutation matrices with the translations of the
/// F centring, 192 operations.
fn face_centred_cubic() -> AffineGroup<3> {
    let half = Rational::new(1, 2).expect("rational");
    let zero = Rational::from(0);
    let centring = [
        [zero, zero, zero],
        [zero, half, half],
        [half, zero, half],
        [half, half, zero],
    ];
    let mut ops = Vec::new();
    for permutation in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        for signs in 0..8 {
            let linear = Matrix::new(std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    if permutation[i] == j {
                        if signs >> i & 1 == 1 { -1 } else { 1 }
                    } else {
                        0
                    }
                })
            }));
            for t in centring {
                ops.push(AffineOp::new(linear, Vector::new(t), NonMagnetic).expect("an operation"));
            }
        }
    }
    AffineGroup::new(&ops).expect("a group")
}

/// The intrinsic symmetry of the rank-4 tensor of a case of rotation.
#[derive(Clone, Copy)]
enum Symmetry {
    General,
    PairsExchangeable,
    TotallySymmetric,
}
use Symmetry::{General, PairsExchangeable, TotallySymmetric};

/// A rank-4 tensor with an intrinsic symmetry, scaled by `2^k`, rotated by a general proper
/// rotation: the component of the indices i, j, k, l is a function of the flat index of the
/// indices that the symmetry makes equal to them with the least flat index (an axial tensor
/// without intrinsic symmetry, a polar one with it).
fn rotation_case(k: i32, symmetry: Symmetry) -> Box<dyn FnMut()> {
    use symcrys::{
        IntrinsicSymmetry, OrthogonalMatrix, Tensor, TensorKind, TensorRank, TensorSpec,
    };
    let (kind, intrinsic) = match symmetry {
        General => (TensorKind::Axial, IntrinsicSymmetry::General),
        PairsExchangeable => (
            TensorKind::Polar,
            IntrinsicSymmetry::SymmetricPairsExchangeable,
        ),
        TotallySymmetric => (TensorKind::Polar, IntrinsicSymmetry::TotallySymmetric),
    };
    let spec = TensorSpec::new(TensorRank::Four, kind, intrinsic).expect("a specification");
    let canonical = |n: u32| -> u32 {
        let mut d = [n / 27, n / 9 % 3, n / 3 % 3, n % 3];
        match symmetry {
            General => {}
            PairsExchangeable => {
                let mut pairs = [
                    [d[0].min(d[1]), d[0].max(d[1])],
                    [d[2].min(d[3]), d[2].max(d[3])],
                ];
                pairs.sort_unstable();
                d = [pairs[0][0], pairs[0][1], pairs[1][0], pairs[1][1]];
            }
            TotallySymmetric => d.sort_unstable(),
        }
        d.iter().fold(0, |acc, x| acc * 3 + x)
    };
    let components: Vec<f64> = (0..81)
        .map(|n| f64::from(canonical(n)))
        .map(|n| ((1.7 * n + 0.3).sin() + 0.1 * n) * 2f64.powi(k))
        .collect();
    let tensor = Tensor::<3>::new(spec, components).expect("a tensor");
    let (s, c) = 0.7_f64.sin_cos();
    let rotation = OrthogonalMatrix::new([
        [c, -s, 0.0],
        [s * 0.6, c * 0.6, -0.8],
        [s * 0.8, c * 0.8, 0.6],
    ])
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
