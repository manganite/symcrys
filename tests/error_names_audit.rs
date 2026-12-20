//! Every public method of the library that can fail names itself in the errors that leave it
//! (GUIDE.md §5, "Errors"): its body is `crate::error::named("<Type>::<method>", || …)`, the type
//! as the header of its `impl` writes it, a free function by its name. This holds for every
//! `pub fn` that returns a `Result`, and for `from_str` and `try_from` of `FromStr` and `TryFrom`;
//! a `const fn` cannot run a closure and names itself where it makes its error. Every variant of
//! the error names the method: a call of each that a caller's input reaches shows it.

use std::fs;
use std::path::{Path, PathBuf};

/// The files of library code: `src/` without its test modules and files.
fn library_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .expect("src is readable")
        .map(|e| e.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "tests") {
                library_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs")
            && path.file_name().is_some_and(|n| n != "tests.rs")
        {
            out.push(path);
        }
    }
}

/// The type and the trait of the header of an `impl` at the start of a line.
fn impl_header(line: &str) -> Option<(String, Option<String>)> {
    let rest = line.strip_prefix("impl")?;
    // Skip the generic parameters of the impl.
    let rest = if rest.starts_with('<') {
        let mut depth = 0;
        let mut end = 0;
        for (i, c) in rest.char_indices() {
            match c {
                '<' => depth += 1,
                '>' => {
                    depth -= 1;
                    if depth == 0 {
                        end = i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        &rest[end..]
    } else {
        rest
    };
    let name = |text: &str| -> String {
        let path: String = text
            .trim()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
            .collect();
        path.rsplit("::").next().unwrap_or_default().to_string()
    };
    match rest.split_once(" for ") {
        Some((trait_part, ty)) => Some((name(ty), Some(name(trait_part)))),
        None => Some((name(rest), None)),
    }
}

/// The methods that can fail without naming themselves, with their file and line.
fn unnamed_methods() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    library_files(&root, &mut files);
    let mut found = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path).expect("a source file");
        let lines: Vec<&str> = text.lines().collect();
        let mut header: Option<(String, Option<String>)> = None;
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if line.starts_with("#[cfg(test)]") {
                break;
            }
            if let Some(h) = impl_header(line) {
                header = Some(h);
            }
            let (indent, rest) = if let Some(rest) = line.strip_prefix("    ") {
                ("    ", rest)
            } else {
                ("", line)
            };
            let public = rest.starts_with("pub fn ");
            let read = indent == "    "
                && header
                    .as_ref()
                    .is_some_and(|(_, t)| matches!(t.as_deref(), Some("FromStr" | "TryFrom")))
                && (rest.starts_with("fn from_str(") || rest.starts_with("fn try_from("));
            if !(public || read) {
                i += 1;
                continue;
            }
            let name: String = rest
                .trim_start_matches("pub ")
                .trim_start_matches("fn ")
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let mut signature = line.to_string();
            let mut j = i;
            while !lines[j].trim_end().ends_with('{') {
                j += 1;
                signature.push_str(lines[j]);
            }
            let fallible = signature
                .rsplit_once("->")
                .is_some_and(|(_, ret)| ret.trim_start().starts_with("Result<"));
            if fallible {
                let label = match (&header, indent) {
                    (Some((ty, _)), "    ") => format!("{ty}::{name}"),
                    _ => name.clone(),
                };
                let first = lines.get(j + 1).map_or("", |l| l.trim());
                if !first.starts_with(&format!("crate::error::named(\"{label}\"")) {
                    let file = path.strip_prefix(&root).unwrap_or(&path).display();
                    found.push(format!("{file}:{}: {label}", i + 1));
                }
            }
            i = j + 1;
        }
    }
    found
}

#[test]
fn every_public_method_that_can_fail_names_itself_in_its_errors() {
    let unnamed = unnamed_methods();
    assert!(
        unnamed.is_empty(),
        "methods whose errors do not name them (wrap the body in \
         `crate::error::named(\"<Type>::<method>\", || …)`):\n{}",
        unnamed.join("\n")
    );
}

#[test]
fn the_check_reads_the_headers_of_impls() {
    assert_eq!(
        impl_header("impl<const N: usize, T: TimeReversal> PointOp<N, T> {"),
        Some(("PointOp".to_string(), None))
    );
    assert_eq!(
        impl_header("impl FromStr for Hkil {"),
        Some(("Hkil".to_string(), Some("FromStr".to_string())))
    );
    assert_eq!(
        impl_header("impl TryFrom<CellParameters> for LatticeBasis<3> {"),
        Some(("LatticeBasis".to_string(), Some("TryFrom".to_string())))
    );
    assert_eq!(impl_header("    impl Foo {"), None);
}

mod every_variant {
    use symcrys::crystal_classes::CrystalClass;
    use symcrys::lattices::LatticeBasis;
    use symcrys::plane_groups::PlaneGroup;
    use symcrys::{
        AffineGroup, AffineOp, CartesianGroup, CartesianOp, CoordinateChange, Directions, Error,
        Hkil, Hkl, IntrinsicSymmetry, Matrix, MetricTensors, NonMagnetic, Operations, PointOp,
        Points, Rational, Tensor, TensorKind, TensorProperty, TensorRank, TensorSpec, Tolerance,
        Vector, WyckoffDistanceOptions,
    };

    /// The operation an error names, and its variant, the first word of its `Debug` form.
    fn named(error: &Error) -> (&'static str, String) {
        let operation = match error {
            Error::Overflow { operation }
            | Error::Singular { operation }
            | Error::NotFinite { operation }
            | Error::OutOfRange { operation }
            | Error::ZeroVector { operation }
            | Error::InvalidInput { operation, .. }
            | Error::NotUnimodular { operation, .. }
            | Error::NotRational { operation, .. }
            | Error::NotInteger { operation, .. }
            | Error::NotChangeOfBasis { operation }
            | Error::NotWrittenFraction { operation, .. }
            | Error::InvalidTolerance { operation, .. }
            | Error::DivisionByZero { operation }
            | Error::Parse { operation, .. }
            | Error::NotGroup { operation, .. }
            | Error::OrderExceeded { operation, .. }
            | Error::MetricNotKept { operation, .. }
            | Error::SymmetryElementsExceeded { operation, .. }
            | Error::Ambiguous { operation, .. }
            | Error::UnknownSetting { operation, .. }
            | Error::NotOrthogonal { operation, .. }
            | Error::NotCrystallographic { operation, .. }
            | Error::NotCrystallographicOrder { operation, .. }
            | Error::NoGroupWithin { operation, .. }
            | Error::ToleranceBelowDeviation { operation, .. }
            | Error::NotConventional { operation, .. }
            | Error::NotClosed { operation, .. }
            | Error::FormUnresolved { operation, .. }
            | Error::NotIntrinsicallySymmetric { operation, .. } => operation,
            other => panic!("a variant this test does not know: {other:?}"),
        };
        let debug = format!("{error:?}");
        let variant = debug
            .split(|c: char| !c.is_ascii_alphanumeric())
            .next()
            .unwrap_or_default()
            .to_string();
        (operation, variant)
    }

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    type Rows = [[f64; 3]; 3];

    /// The rotation by `angle` about `axis`.
    fn turn(axis: [f64; 3], angle: f64) -> Rows {
        let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        let [x, y, z] = axis.map(|v| v / n);
        let (s, c) = angle.sin_cos();
        let k = 1.0 - c;
        [
            [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
            [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
            [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
        ]
    }

    /// The operations of a class turned by `r` and rounded to `decimals` decimals.
    fn turned(class: CrystalClass, r: &Rows, decimals: i32) -> Vec<CartesianOp<3>> {
        let f = 10f64.powi(decimals);
        class
            .default_setting()
            .cartesian_operations()
            .iter()
            .map(|o| {
                let m = o.matrix().rows();
                let rm: Rows = std::array::from_fn(|i| {
                    std::array::from_fn(|j| (0..3).map(|k| r[i][k] * m[k][j]).sum())
                });
                let turned: Rows = std::array::from_fn(|i| {
                    std::array::from_fn(|j| {
                        ((0..3).map(|k| rm[i][k] * r[j][k]).sum::<f64>() * f).round() / f
                    })
                });
                CartesianOp::new(turned, NonMagnetic).unwrap()
            })
            .collect()
    }

    /// For each variant that input of a caller reaches, a call that raises it, with the path of
    /// the method called.
    // One case per variant: the list grows with the variants.
    #[allow(clippy::too_many_lines)]
    fn cases() -> Vec<(&'static str, Error)> {
        let shear = AffineOp::new(
            Matrix::new([[1, 1 << 62], [0, 1]]),
            Vector::new([r(0, 1), r(0, 1)]),
            NonMagnetic,
        )
        .unwrap();
        let skew = CartesianOp::new(
            [[1.0, 0.1, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            NonMagnetic,
        )
        .unwrap();
        let fivefold = CartesianOp::new(
            turn([0.0, 0.0, 1.0], std::f64::consts::TAU / 5.0),
            NonMagnetic,
        )
        .unwrap();
        let small =
            CartesianOp::new(turn([0.0, 0.0, 1.0], 1f64.to_radians()), NonMagnetic).unwrap();
        let r3 = turn([1.0, 2.0, 3.0], 0.7);
        let rough_cubic = turned(CrystalClass::MBar3M, &r3, 3);
        let rough_hexagonal =
            CartesianGroup::new(&turned(CrystalClass::_6OverMmm, &r3, 6)).unwrap();
        let mut site = CrystalClass::Mmm
            .default_setting()
            .site_symmetry(Hkl([0, 0, 1]))
            .unwrap();
        let _ = site.group.remove(0);
        let oblique = LatticeBasis::new(Matrix::new([[1.0, 0.5], [0.0, 0.8]])).unwrap();
        let near_cubic = LatticeBasis::new(Matrix::new([
            [1.0, 0.0, 0.0],
            [0.0, 1.000_003, 0.0],
            [0.0, 0.0, 1.000_006],
        ]))
        .unwrap();
        let symmetric = TensorSpec::new(
            TensorRank::Two,
            TensorKind::Polar,
            IntrinsicSymmetry::SymmetricFirstPair,
        )
        .unwrap();
        let mirror = AffineOp::new(
            Matrix::new([[0, 1], [1, 0]]),
            Vector::new([r(0, 1), r(0, 1)]),
            NonMagnetic,
        )
        .unwrap();
        // The identity turned by 0.2 rad, made exact within 0.23 as the group 1, deviates from
        // it by about 0.2 per entry, above the remainders of the components of a tensor form.
        let (c, s) = (0.2_f64.cos(), 0.2_f64.sin());
        let turned_identity = CartesianGroup::new_with(
            &[
                CartesianOp::new([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]], NonMagnetic)
                    .unwrap(),
            ],
            Tolerance::new(0.23).unwrap(),
        )
        .unwrap();
        let err = |e: Option<Error>| e.expect("the input is refused");
        vec![
            ("SymOp::compose", err(shear.compose(&shear).err())),
            (
                "CoordinateChange::from_linear",
                err(CoordinateChange::from_linear(Matrix::new([
                    [r(1, 1), r(1, 1)],
                    [r(1, 1), r(1, 1)],
                ]))
                .err()),
            ),
            (
                "LatticeBasis::new",
                err(LatticeBasis::new(Matrix::new([[f64::NAN, 0.0], [0.0, 1.0]])).err()),
            ),
            (
                "CoordinateChange::point",
                err(CoordinateChange::from_linear(Matrix::new([[r(1, 2)]]))
                    .unwrap()
                    .point(Vector::new([1.5e308]))
                    .err()),
            ),
            ("Hkl::reduced", err(Hkl([0, 0, 0]).reduced().err())),
            ("Hkil::new", err(Hkil::new([1, 0, 0, 0]).err())),
            (
                "SymOp::new",
                err(PointOp::new(Matrix::new([[2, 0], [0, 1]]), (), NonMagnetic).err()),
            ),
            (
                "CoordinateChange::read",
                err(CoordinateChange::read(Matrix::new([[0.123_456]]), Vector::new([0.0])).err()),
            ),
            (
                "Matrix::to_integer",
                err(Matrix::new([[r(1, 2)]]).to_integer().err()),
            ),
            (
                "PointOp::transformed",
                err(PointOp::new(Matrix::<i64, 1>::identity(), (), NonMagnetic)
                    .unwrap()
                    .transformed(
                        &CoordinateChange::new(Matrix::identity(), Vector::new([r(1, 2)])).unwrap(),
                    )
                    .err()),
            ),
            (
                "CoordinateChange::read",
                err(CoordinateChange::read(Matrix::new([[1.0]]), Vector::new([0.123_456])).err()),
            ),
            ("Tolerance::new", err(Tolerance::<Points>::new(0.0).err())),
            (
                "Tolerance::try_from",
                err(Tolerance::<Operations>::try_from(0.0).err()),
            ),
            (
                "Rational::checked_div",
                err(Rational::ONE.checked_div(Rational::ZERO).err()),
            ),
            (
                "CrystalClass::from_str",
                err("4/mmmm".parse::<CrystalClass>().err()),
            ),
            (
                "TensorKind::from_str",
                err("polarr".parse::<TensorKind>().err()),
            ),
            ("SiteSymmetry::point_group", err(site.point_group().err())),
            (
                "AffineGroup::new",
                err(AffineGroup::new(
                    &(0..12)
                        .flat_map(|x| (0..12).map(move |y| (x, y)))
                        .flat_map(|(x, y)| {
                            [[[1, 0], [0, 1]], [[-1, 0], [0, -1]]].map(|w| {
                                AffineOp::new(
                                    Matrix::new(w),
                                    Vector::new([r(x, 12), r(y, 12)]),
                                    NonMagnetic,
                                )
                                .unwrap()
                            })
                        })
                        .collect::<Vec<_>>(),
                )
                .err()),
            ),
            (
                "Setting::wyckoff_distances_with",
                err(PlaneGroup::P4
                    .default_setting()
                    .wyckoff_distances_with(
                        Vector::new([0.1, 0.2]),
                        WyckoffDistanceOptions::default().lattice_basis(oblique),
                    )
                    .err()),
            ),
            (
                "Setting::symmetry_elements_in",
                err(PlaneGroup::P2
                    .default_setting()
                    .symmetry_elements_in(Vector::zero(), Vector::new([r(0, 1), r(500_000, 1)]))
                    .err()),
            ),
            (
                "CrystalClass::setting",
                err(CrystalClass::_2.setting(4).err()),
            ),
            (
                "CartesianGroup::new",
                err(CartesianGroup::new(&[skew]).err()),
            ),
            (
                "CartesianGroup::describe_operations",
                err(CartesianGroup::new(&[fivefold])
                    .unwrap()
                    .describe_operations()
                    .err()),
            ),
            (
                "CartesianGroup::new",
                err(CartesianGroup::new(&[small]).err()),
            ),
            (
                "CartesianGroup::new_with",
                err(CartesianGroup::new_with(&rough_cubic, Tolerance::new(0.002).unwrap()).err()),
            ),
            (
                "CartesianGroup::site_symmetry_with",
                err(rough_hexagonal
                    .site_symmetry_with(
                        Vector::new([1.0, 2.0, 3.0]),
                        Tolerance::<Directions>::new(0.5 * rough_hexagonal.operator_deviation())
                            .unwrap(),
                    )
                    .err()),
            ),
            (
                "AffineGroup::space_group",
                err(AffineGroup::new(&[mirror]).unwrap().space_group().err()),
            ),
            (
                "LatticeBasis::operations_in_bravais_group_with",
                err(near_cubic
                    .operations_in_bravais_group_with(
                        CrystalClass::MBar3M.default_setting().operations(),
                        Tolerance::<MetricTensors>::new(1e-5).unwrap(),
                    )
                    .err()),
            ),
            (
                "CartesianGroup::tensor_form",
                err(turned_identity
                    .tensor_form(TensorProperty::Gyrotropic.spec())
                    .err()),
            ),
            (
                "Tensor::new",
                err(
                    Tensor::<3>::new(symmetric, [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
                        .err(),
                ),
            ),
        ]
    }

    /// The variants that no input of a caller reaches, with the reason: the unit tests of `Error`
    /// hold their texts, and the match of its operation names them.
    const NOT_REACHED: [&str; 1] = [
        // No symbol of the catalogue names several groups, nor several settings of one group
        // that a query meets without the default.
        "Ambiguous",
    ];

    #[test]
    fn every_variant_names_the_method_the_caller_called() {
        let mut variants = std::collections::BTreeSet::new();
        for (path, error) in cases() {
            let (operation, variant) = named(&error);
            assert_eq!(operation, path, "{error:?}");
            assert!(
                error.to_string().starts_with(&format!("{path}: ")),
                "{error}"
            );
            variants.insert(variant);
        }
        variants.extend(NOT_REACHED.map(String::from));
        assert_eq!(variants.len(), 29, "{variants:?}");
    }
}
