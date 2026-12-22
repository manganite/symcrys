//! Every public method of the library that can fail names itself in the errors that leave it
//! (GUIDE.md §5, "Errors"): its body is `crate::error::named("<Type>::<method>", || …)`, the type
//! as the header of its `impl` writes it, a free function by its name; in an `impl` that a macro
//! writes for a type `$t`, `crate::error::named(concat!(stringify!($t), "::<method>"), || …)`.
//! This holds for every `pub fn` that returns a `Result`, and for `from_str` and `try_from` of
//! `FromStr` and `TryFrom`; a `Deserialize` names `<Type>::deserialize` in the errors of the crate
//! that leave it (`made("<Type>::deserialize", || …)` of `src/serde.rs`). Inside, an error is made
//! with the placeholder of its module, which `named` replaces: no other code of the library writes
//! the path of a method, except a `const fn`, which cannot run a closure and names itself where it
//! makes its error. Every variant of the error names the method: a call of each that a caller's
//! input reaches shows it.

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

/// Each library file, relative to `src/`, with its lines up to its test module.
fn library_sources() -> Vec<(String, Vec<String>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    library_files(&root, &mut files);
    files
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a source file");
            let lines = text
                .lines()
                .take_while(|l| !l.starts_with("#[cfg(test)]"))
                .map(String::from)
                .collect();
            let name = path
                .strip_prefix(&root)
                .unwrap_or(&path)
                .display()
                .to_string();
            (name, lines)
        })
        .collect()
}

/// The type and the trait of the header of an `impl`, the line without its indentation; a type
/// of a macro is its metavariable (`$t`).
fn impl_header(line: &str) -> Option<(String, Option<String>)> {
    let rest = line.strip_prefix("impl")?;
    if !(rest.starts_with('<') || rest.starts_with(' ')) {
        return None;
    }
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
            .take_while(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '$'))
            .collect();
        path.rsplit("::").next().unwrap_or_default().to_string()
    };
    match rest.split_once(" for ") {
        Some((trait_part, ty)) => Some((name(ty), Some(name(trait_part)))),
        None => Some((name(rest), None)),
    }
}

/// The name an error gives the method `method` of the type `ty`, as the source writes it: a
/// string of the path, or for a type of a macro the path the macro writes.
fn written_path(ty: &str, method: &str) -> String {
    if ty.starts_with('$') {
        format!("concat!(stringify!({ty}), \"::{method}\")")
    } else if ty.is_empty() {
        format!("\"{method}\"")
    } else {
        format!("\"{ty}::{method}\"")
    }
}

/// The indentation of a line, in columns.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The methods that can fail without naming themselves, with their file and line.
fn unnamed_methods() -> Vec<String> {
    let mut found = Vec::new();
    for (file, lines) in library_sources() {
        // The type, the trait and the indentation of the `impl` the lines are in.
        let mut header: Option<(String, Option<String>, usize)> = None;
        let mut i = 0;
        while i < lines.len() {
            let line = &lines[i];
            let column = indent(line);
            let text = line.trim_start();
            if let Some((ty, tr)) = impl_header(text) {
                header = Some((ty, tr, column));
            }
            let in_impl = header.as_ref().filter(|(_, _, c)| column == c + 4);
            let trait_of = in_impl.and_then(|(_, t, _)| t.as_deref());
            let kind = if text.starts_with("pub fn ") && (column == 0 || in_impl.is_some()) {
                Some("pub")
            } else if matches!(trait_of, Some("FromStr" | "TryFrom"))
                && (text.starts_with("fn from_str(") || text.starts_with("fn try_from("))
            {
                Some("read")
            } else if trait_of == Some("Deserialize") && text.starts_with("fn deserialize<") {
                Some("deserialize")
            } else {
                None
            };
            let Some(kind) = kind else {
                i += 1;
                continue;
            };
            let name: String = text
                .trim_start_matches("pub ")
                .trim_start_matches("fn ")
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let mut signature = line.clone();
            let mut j = i;
            while !lines[j].trim_end().ends_with('{') {
                j += 1;
                signature.push_str(&lines[j]);
            }
            let ty = in_impl.map_or_else(String::new, |(ty, _, _)| ty.clone());
            let label = if ty.is_empty() {
                name.clone()
            } else {
                format!("{ty}::{name}")
            };
            let at = format!("{file}:{}: {label}", i + 1);
            if kind == "deserialize" {
                // The body, up to the brace that closes the method.
                let end = (j + 1..lines.len())
                    .find(|&k| indent(&lines[k]) == column && lines[k].trim() == "}")
                    .unwrap_or(lines.len());
                let body = lines[j + 1..end].join("\n");
                let named = format!("made({}", written_path(&ty, "deserialize"));
                if body.contains("de::Error::custom)")
                    || body.matches("made(").count() != body.matches(&named).count()
                {
                    found.push(at);
                }
                i = end;
                continue;
            }
            let fallible = signature
                .rsplit_once("->")
                .is_some_and(|(_, ret)| ret.trim_start().starts_with("Result<"));
            if fallible {
                let first = lines.get(j + 1).map_or("", |l| l.trim());
                let named = format!("crate::error::named({}", written_path(&ty, &name));
                if !first.starts_with(&named) {
                    found.push(at);
                }
            }
            i = j + 1;
        }
    }
    found
}

/// The literal paths of methods, `"Type::method"`, in a line.
fn paths_in(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (start, _) in line.match_indices('"') {
        let rest = &line[start + 1..];
        let Some(end) = rest.find('"') else { break };
        let literal = &rest[..end];
        if let Some((ty, method)) = literal.split_once("::")
            && ty.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            && ty.chars().all(|c| c.is_ascii_alphanumeric())
            && !method.is_empty()
            && method
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            found.push(literal.to_string());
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
         `crate::error::named(\"<Type>::<method>\", || …)`, a deserialization in \
         `made(\"<Type>::deserialize\", || …)`):\n{}",
        unnamed.join("\n")
    );
}

#[test]
fn inside_the_library_an_error_is_made_with_the_placeholder_of_its_module() {
    let mut found = Vec::new();
    for (file, lines) in library_sources() {
        for (i, line) in lines.iter().enumerate() {
            let text = line.trim_start();
            if text.starts_with("//") || text.contains("named(") || text.contains("made(") {
                continue;
            }
            for path in paths_in(line) {
                // `Tolerance::new` is a `const fn`, which cannot run `named`.
                let exception = file == "tolerances/kinds.rs" && path == "Tolerance::new";
                if !exception && !text.starts_with("#[") {
                    found.push(format!("{file}:{}: {path}", i + 1));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "paths of methods inside the library (make the error with the placeholder `OPERATION` \
         of the module; `named` names the method):\n{}",
        found.join("\n")
    );
}

#[test]
fn the_check_reads_the_headers_of_impls_and_the_paths_of_methods() {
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
    // An impl that a macro writes, for its metavariable.
    assert_eq!(
        impl_header("impl<'de, const N: usize> Deserialize<'de> for $t<N>"),
        Some(("$t".to_string(), Some("Deserialize".to_string())))
    );
    assert_eq!(impl_header("implied"), None);
    assert_eq!(
        written_path("$t", "from_str"),
        "concat!(stringify!($t), \"::from_str\")"
    );
    assert_eq!(written_path("Hkil", "new"), "\"Hkil::new\"");
    assert_eq!(
        paths_in(r#"x("Matrix::inverse", "a b", "Hkl", "Option::is_none")"#),
        ["Matrix::inverse", "Option::is_none"]
    );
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

    /// The variant of an error, the first word of its `Debug` form.
    fn variant(error: &Error) -> String {
        format!("{error:?}")
            .split(|c: char| !c.is_ascii_alphanumeric())
            .next()
            .unwrap_or_default()
            .to_string()
    }

    /// The variants of `Error`, read from the source of its definition, so that a variant added
    /// there needs a case here.
    fn variants_of_the_source() -> std::collections::BTreeSet<String> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/error.rs");
        let text = std::fs::read_to_string(path).expect("the source of the error");
        let start = text
            .find("pub enum Error {")
            .expect("the definition of the error");
        text[start..]
            .lines()
            .skip(1)
            .take_while(|l| *l != "}")
            .filter_map(|l| l.strip_prefix("    "))
            .filter(|l| l.starts_with(|c: char| c.is_ascii_uppercase()))
            .map(|l| l.chars().take_while(char::is_ascii_alphanumeric).collect())
            .collect()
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
            .standard_setting()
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
            .standard_setting()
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
            (
                "AffineOp::read",
                err(AffineOp::read(Matrix::new([[1]]), Vector::new([0.1]), NonMagnetic).err()),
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
                    .standard_setting()
                    .wyckoff_distances_with(
                        Vector::new([0.1, 0.2]),
                        WyckoffDistanceOptions::default().lattice_basis(oblique),
                    )
                    .err()),
            ),
            (
                "Setting::symmetry_elements_in",
                err(PlaneGroup::P2
                    .standard_setting()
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
                        CrystalClass::MBar3M.standard_setting().operations(),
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
        // that a query meets without the standard setting.
        "Ambiguous",
    ];

    #[test]
    fn every_variant_names_the_method_the_caller_called() {
        let mut variants = std::collections::BTreeSet::new();
        for (path, error) in cases() {
            assert_eq!(error.operation(), path, "{error:?}");
            assert!(
                error.to_string().starts_with(&format!("{path}: ")),
                "{error}"
            );
            variants.insert(variant(&error));
        }
        variants.extend(NOT_REACHED.map(String::from));
        let defined = variants_of_the_source();
        assert_eq!(defined.len(), 30, "{defined:?}");
        assert_eq!(variants, defined);
    }
}
