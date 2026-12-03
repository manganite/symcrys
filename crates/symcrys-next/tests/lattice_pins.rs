//! The lattice functions give the answers that symcrys pins (`api.pins.json`, numbers rounded to
//! 12 decimals): cells from and to parameters, metric tensors, reciprocal bases, angles between
//! directions and planes, face normals and the validity of cell angles, in space and in the plane;
//! the changes between the cells of a lattice, and the changes of coordinates.

mod common;

use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::Value;
use symcrys_next::{
    BodyCentredTetragonalCell, BravaisLattice, CellAngles, CellChoice, CellParameters,
    CentredCubicCell, CentredOrthorhombicCell, CoordinateChange, Error, HexagonalCell, Hkl,
    Lattice, LatticeCell, Matrix, MillerValues, MonoclinicCell, OrthorhombicSetting,
    PrimitiveTetragonalCell, Rational, RhombohedralCell, RhombohedralSetting, SymbolicIndices,
    Tolerance, TripleHexagonalCell, UniqueAxis, Uvw, Vector, cell_transformation,
    direction_from_four_indices, direction_to_four_indices, plane::PlaneCellParameters,
    plane_from_four_indices, plane_to_four_indices, reduce_indices, zone_axis,
};

const NAMES: [&str; 15] = [
    "reduceIndices",
    "planeToFourIndices",
    "planeFromFourIndices",
    "directionToFourIndices",
    "directionFromFourIndices",
    "zoneAxis",
    "millerIndices",
    "latticeFromParameters",
    "latticeParameters",
    "metricTensor",
    "reciprocalBasis",
    "angleBetweenDirections",
    "angleBetweenPlanes",
    "faceNormal",
    "isValidCell",
];

fn number(v: &Value) -> f64 {
    v.as_f64().expect("a number")
}

fn array<const N: usize>(v: &Value) -> [f64; N] {
    let a = v.as_array().expect("an array");
    std::array::from_fn(|i| number(&a[i]))
}

fn matrix<const N: usize>(v: &Value) -> Matrix<f64, N> {
    let rows = v.as_array().expect("rows");
    Matrix::new(std::array::from_fn(|i| array(&rows[i])))
}

/// Equal to the pinned value, which is rounded to 12 decimals.
fn close(actual: f64, pinned: f64) -> bool {
    (actual - pinned).abs() <= 1e-12 * pinned.abs().max(1.0)
}

fn close_matrix<const N: usize>(actual: &Matrix<f64, N>, pinned: &Matrix<f64, N>) -> bool {
    actual
        .rows()
        .iter()
        .flatten()
        .zip(pinned.rows().iter().flatten())
        .all(|(&a, &p)| close(a, p))
}

fn close_vector<const N: usize>(actual: &Vector<f64, N>, pinned: &[f64; N]) -> bool {
    actual
        .components()
        .iter()
        .zip(pinned)
        .all(|(&a, &p)| close(a, p))
}

/// The text between `before` and `after` in a message.
fn between<'a>(message: &'a str, before: &str, after: &str) -> &'a str {
    let start = message.find(before).expect("the text before") + before.len();
    let end = message[start..].find(after).expect("the text after") + start;
    &message[start..end]
}

/// Whether a change of coordinates is refused with the data of symcrys's message: "the linear
/// part P is not rational within the tolerance t: its entry x is no fraction with a denominator of
/// at most d".
fn refused_as_pinned<const N: usize>(
    pin: &ApiPin,
    change: &symcrys_next::Result<CoordinateChange<N>>,
) -> bool {
    let Outcome::Error { message, .. } = &pin.outcome else {
        return false;
    };
    let Err(Error::NotRational {
        entry,
        tolerance,
        largest_denominator,
    }) = change
    else {
        return false;
    };
    let pinned_tolerance: f64 = between(message, "within the tolerance ", ":")
        .parse()
        .unwrap();
    let pinned_entry: f64 = between(message, "its entry ", " is no").parse().unwrap();
    let pinned_bound: i64 = between(message, "at most ", ".").parse().unwrap();
    entry.to_bits() == pinned_entry.to_bits()
        && tolerance.to_bits() == pinned_tolerance.to_bits()
        && *largest_denominator == pinned_bound
}

/// The pin's answer: `Some(value)`, or `None` for a pinned error.
fn value(pin: &ApiPin) -> Option<&Value> {
    match &pin.outcome {
        Outcome::Value(v) => Some(v),
        Outcome::Error { .. } => None,
    }
}

fn integers<const N: usize>(v: &Value) -> [i64; N] {
    let a = v.as_array().expect("an array");
    assert_eq!(a.len(), N, "{v}");
    std::array::from_fn(|i| a[i].as_i64().expect("an integer"))
}

fn same<T: PartialEq, const N: usize>(
    got: symcrys_next::Result<[T; N]>,
    expected: Option<&Value>,
    read: impl Fn(&Value) -> [T; N],
) -> bool {
    match (got, expected) {
        (Ok(x), Some(e)) => x == read(e),
        (Err(_), None) => true,
        _ => false,
    }
}

/// The index functions, or `None` for another name.
fn check_indices(pin: &ApiPin) -> Option<bool> {
    let args = pin.args.as_ref().expect("a call");
    let expected = value(pin);
    Some(match pin.name.as_str() {
        "reduceIndices" => same(reduce_indices::<3>(integers(&args[0])), expected, integers),
        "planeToFourIndices" => same(
            plane_to_four_indices(Hkl(integers(&args[0]))),
            expected,
            integers,
        ),
        "planeFromFourIndices" => same(
            plane_from_four_indices(integers(&args[0])).map(|h| h.0),
            expected,
            integers,
        ),
        "directionToFourIndices" => same(
            direction_to_four_indices(Uvw(integers(&args[0]))),
            expected,
            integers,
        ),
        "directionFromFourIndices" => same(
            direction_from_four_indices(integers(&args[0])).map(|u| u.0),
            expected,
            integers,
        ),
        "zoneAxis" => match (
            zone_axis(Hkl(integers(&args[0])), Hkl(integers(&args[1]))),
            expected,
        ) {
            (Ok(z), Some(e)) => z.map(|z| z.0) == (!e.is_null()).then(|| integers(e)),
            (Err(_), None) => true,
            _ => false,
        },
        "millerIndices" => {
            let letter = |l: &str| args[1].get(l).and_then(Value::as_i64);
            let values = MillerValues {
                h: letter("h"),
                k: letter("k"),
                l: letter("l"),
            };
            let face = args[0]
                .as_str()
                .expect("a string")
                .parse::<SymbolicIndices>()
                .and_then(|s| s.substitute(values));
            same(face, expected, integers)
        }
        _ => return None,
    })
}

fn check_space(pin: &ApiPin) -> bool {
    if let Some(result) = check_indices(pin) {
        return result;
    }
    let args = pin.args.as_ref().expect("a call");
    let expected = value(pin);
    let parameters = |p: &Value| CellParameters {
        a: number(&p["a"]),
        b: number(&p["b"]),
        c: number(&p["c"]),
        alpha: number(&p["alpha"]),
        beta: number(&p["beta"]),
        gamma: number(&p["gamma"]),
    };
    match pin.name.as_str() {
        "latticeFromParameters" => match (parameters(&args[0]).lattice(), expected) {
            (Ok(l), Some(e)) => close_matrix(l.basis(), &matrix::<3>(e)),
            (Err(_), None) => true,
            _ => false,
        },
        "isValidCell" => {
            let angles = CellAngles {
                alpha: number(&args[0]["alpha"]),
                beta: number(&args[0]["beta"]),
                gamma: number(&args[0]["gamma"]),
            };
            let min = args
                .get(1)
                .and_then(|o| o.get("minVolumeRatio"))
                .map_or(0.0, number);
            match (angles.is_cell_with_volume_ratio(min), expected) {
                (Ok(b), Some(e)) => Some(b) == e.as_bool(),
                (Err(_), None) => true,
                _ => false,
            }
        }
        _ => {
            let lattice = Lattice::<3>::new(matrix::<3>(&args[0]));
            let Ok(lattice) = lattice else {
                return expected.is_none();
            };
            match (pin.name.as_str(), expected) {
                ("latticeParameters", Some(e)) => {
                    let p = lattice.parameters();
                    let pinned = parameters(e);
                    [
                        (p.a, pinned.a),
                        (p.b, pinned.b),
                        (p.c, pinned.c),
                        (p.alpha, pinned.alpha),
                        (p.beta, pinned.beta),
                        (p.gamma, pinned.gamma),
                    ]
                    .iter()
                    .all(|&(a, b)| close(a, b))
                }
                ("metricTensor", e) => match (lattice.metric(), e) {
                    (Ok(g), Some(e)) => close_matrix(&g, &matrix::<3>(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                ("reciprocalBasis", e) => match (lattice.reciprocal(), e) {
                    (Ok(r), Some(e)) => close_matrix(&r, &matrix::<3>(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                ("angleBetweenDirections", e) => match (
                    lattice.angle_between_directions(array(&args[1]), array(&args[2])),
                    e,
                ) {
                    (Ok(a), Some(e)) => close(a, number(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                ("angleBetweenPlanes", e) => match (
                    lattice.angle_between_planes(array(&args[1]), array(&args[2])),
                    e,
                ) {
                    (Ok(a), Some(e)) => close(a, number(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                ("faceNormal", e) => match (lattice.face_normal(array(&args[1])), e) {
                    (Ok(n), Some(e)) => close_vector(&n, &array(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                (_, None) => false,
                (name, Some(_)) => panic!("no check for {name}"),
            }
        }
    }
}

fn check_plane(pin: &ApiPin) -> bool {
    let args = pin.args.as_ref().expect("a call");
    let expected = value(pin);
    let parameters = |p: &Value| PlaneCellParameters {
        a: number(&p["a"]),
        b: number(&p["b"]),
        gamma: number(&p["gamma"]),
    };
    if pin.name == "latticeFromParameters" {
        return match (parameters(&args[0]).lattice(), expected) {
            (Ok(l), Some(e)) => close_matrix(l.basis(), &matrix::<2>(e)),
            (Err(_), None) => true,
            _ => false,
        };
    }
    let Ok(lattice) = Lattice::<2>::new(matrix::<2>(&args[0])) else {
        return expected.is_none();
    };
    match (pin.name.as_str(), expected) {
        ("latticeParameters", Some(e)) => {
            let (p, pinned) = (lattice.parameters(), parameters(e));
            close(p.a, pinned.a) && close(p.b, pinned.b) && close(p.gamma, pinned.gamma)
        }
        ("metricTensor", e) => match (lattice.metric(), e) {
            (Ok(g), Some(e)) => close_matrix(&g, &matrix::<2>(e)),
            (Err(_), None) => true,
            _ => false,
        },
        ("reciprocalBasis", e) => match (lattice.reciprocal(), e) {
            (Ok(r), Some(e)) => close_matrix(&r, &matrix::<2>(e)),
            (Err(_), None) => true,
            _ => false,
        },
        (name, _) => panic!("no check for {name} of the plane"),
    }
}

#[test]
fn the_lattice_functions_answer_as_symcrys_pins_them() {
    let pins: Vec<ApiPin> = api_pins()
        .into_iter()
        .filter(|p| NAMES.contains(&p.name.as_str()) && p.entry != "symcrys/magnetic")
        .collect();
    assert!(pins.len() >= 22, "{} pins", pins.len());
    for pin in &pins {
        let ok = if pin.entry == "symcrys/plane" {
            check_plane(pin)
        } else {
            check_space(pin)
        };
        assert!(
            ok,
            "{} {} {:?}: {:?}",
            pin.entry, pin.name, pin.args, pin.outcome
        );
    }
}

/// A cell named by the fields of symcrys's `Cell`, a field left out taking the value of the
/// conventional cell in the standard setting (symcrys `docs/conventions.md`, "Cells of a lattice").
fn cell(lattice: BravaisLattice, fields: &Value) -> LatticeCell {
    use BravaisLattice as L;
    let text = |name: &str| fields.get(name).map(|v| v.as_str().expect("a string"));
    let index = || fields.get("cell").map(|v| v.as_u64().expect("an index"));
    let centring = text("centring");
    let setting = text("setting");
    match lattice {
        L::MP | L::MS => {
            let m = MonoclinicCell {
                unique_axis: text("uniqueAxis")
                    .map_or(UniqueAxis::default(), |a| a.parse().unwrap()),
                cell_choice: fields.get("cellChoice").map_or(CellChoice::One, |v| {
                    CellChoice::try_from(u8::try_from(v.as_u64().unwrap()).unwrap()).unwrap()
                }),
            };
            if lattice == L::MP {
                LatticeCell::MP(m)
            } else {
                LatticeCell::MS(m)
            }
        }
        L::OP | L::OS | L::OI | L::OF => {
            let s = setting.map_or(OrthorhombicSetting::default(), |s| s.parse().unwrap());
            let c = if centring == Some("P") && lattice != L::OP {
                CentredOrthorhombicCell::Primitive
            } else {
                CentredOrthorhombicCell::Setting(s)
            };
            match lattice {
                L::OP => LatticeCell::OP(s),
                L::OS => LatticeCell::OS(s),
                L::OI => LatticeCell::OI(c),
                _ => LatticeCell::OF(c),
            }
        }
        L::TP => LatticeCell::TP(match (centring, index()) {
            (Some("C"), Some(1)) => PrimitiveTetragonalCell::C1,
            (Some("C"), Some(2)) => PrimitiveTetragonalCell::C2,
            (None | Some("P"), None) => PrimitiveTetragonalCell::Conventional,
            other => panic!("no tP cell {other:?}"),
        }),
        L::TI => LatticeCell::TI(match (centring, index()) {
            (Some("F"), Some(1)) => BodyCentredTetragonalCell::F1,
            (Some("F"), Some(2)) => BodyCentredTetragonalCell::F2,
            (Some("P"), None) => BodyCentredTetragonalCell::Primitive,
            (None | Some("I"), None) => BodyCentredTetragonalCell::Conventional,
            other => panic!("no tI cell {other:?}"),
        }),
        L::HP => {
            use HexagonalCell as H;
            LatticeCell::HP(match (centring, index()) {
                (Some("C"), Some(1)) => H::C1,
                (Some("C"), Some(2)) => H::C2,
                (Some("C"), Some(3)) => H::C3,
                (Some("H"), Some(1)) => H::H1,
                (Some("H"), Some(2)) => H::H2,
                (Some("H"), Some(3)) => H::H3,
                (Some("D"), Some(1)) => H::D1,
                (Some("D"), Some(2)) => H::D2,
                (None | Some("P"), None) => H::Conventional,
                other => panic!("no hP cell {other:?}"),
            })
        }
        L::HR => {
            use RhombohedralCell as R;
            LatticeCell::HR(match (centring, index(), text("axes")) {
                (Some("C"), Some(1), _) => R::C1,
                (Some("C"), Some(2), _) => R::C2,
                (Some("C"), Some(3), _) => R::C3,
                (Some("A"), Some(1), _) => R::A1,
                (Some("A"), Some(2), _) => R::A2,
                (Some("A"), Some(3), _) => R::A3,
                (None, _, Some("rhombohedral")) => R::Rhombohedral,
                (None, k, _) => R::Hexagonal(
                    match k {
                        None | Some(1) => TripleHexagonalCell::R1,
                        Some(2) => TripleHexagonalCell::R2,
                        Some(3) => TripleHexagonalCell::R3,
                        Some(k) => panic!("no hR cell {k}"),
                    },
                    setting.map_or(RhombohedralSetting::Obverse, |s| s.parse().unwrap()),
                ),
                other => panic!("no hR cell {other:?}"),
            })
        }
        L::CI | L::CF => {
            let c = if centring == Some("P") {
                CentredCubicCell::Primitive
            } else {
                CentredCubicCell::Conventional
            };
            if lattice == L::CI {
                LatticeCell::CI(c)
            } else {
                LatticeCell::CF(c)
            }
        }
        L::AP | L::CP => lattice.conventional_cell(),
    }
}

#[test]
fn the_cell_transformations_answer_as_symcrys_pins_them() {
    let pins: Vec<ApiPin> = api_pins()
        .into_iter()
        .filter(|p| p.name == "cellTransformation")
        .collect();
    assert_eq!(pins.len(), 4);
    for pin in &pins {
        let args = pin.args.as_ref().expect("a call");
        let lattice: BravaisLattice = args[0].as_str().unwrap().parse().unwrap();
        let change = cell_transformation(cell(lattice, &args[1]), cell(lattice, &args[2])).unwrap();
        let pinned = matrix::<3>(&value(pin).expect("a value")["linearPart"]);
        let got = change.linear_part().map(Rational::to_f64);
        assert!(close_matrix(&got, &pinned), "{:?}: {got:?}", pin.args);
    }
}

/// A quantity changed in floating point.
type Map<const N: usize> =
    fn(&CoordinateChange<N>, &Vector<f64, N>) -> symcrys_next::Result<Vector<f64, N>>;

/// One change of coordinates of a pin in `N` dimensions: the inverse pair and the points,
/// directions, planes and the metric; the operations are compared with their pins in
/// `op_pins.rs`.
fn check_change<const N: usize>(pin: &ApiPin) -> bool {
    let args = pin.args.as_ref().expect("a call");
    let t = &args[0];
    let linear = matrix::<N>(&t["linearPart"]);
    let shift = t.get("originShift").map_or([0.0; N], array::<N>);
    let tolerance = args
        .get(2)
        .and_then(|o| o.get("tolerance"))
        .map_or(Tolerance::default(), |v| Tolerance::new(number(v)).unwrap());
    let change = CoordinateChange::from_f64(&linear, &Vector::new(shift), tolerance);
    let Some(expected) = value(pin) else {
        return refused_as_pinned(pin, &change);
    };
    let change = change.unwrap();
    let back = change.inverse().unwrap();
    let inverse = &expected["inverse"];
    let mut ok = close_matrix(
        &back.linear_part().map(Rational::to_f64),
        &matrix::<N>(&inverse["linearPart"]),
    ) && close_vector(
        &back.origin_shift().to_f64(),
        &array::<N>(&inverse["originShift"]),
    );
    let quantities = &args[1];
    let list = |name: &str| -> Vec<[f64; N]> {
        quantities.get(name).map_or(Vec::new(), |v| {
            v.as_array().unwrap().iter().map(array::<N>).collect()
        })
    };
    let maps: [(&str, Map<N>); 3] = [
        ("points", CoordinateChange::point_f64),
        ("directions", CoordinateChange::direction_f64),
        ("planes", CoordinateChange::plane_f64),
    ];
    for (name, map) in maps {
        let (given, pinned) = (list(name), list_of::<N>(&expected[name]));
        assert_eq!(given.len(), pinned.len(), "{name}");
        for (x, pinned) in given.iter().zip(pinned) {
            ok &= close_vector(&map(&change, &Vector::new(*x)).unwrap(), &pinned);
        }
    }
    if let Some(g) = quantities.get("metric") {
        ok &= close_matrix(
            &change.metric(&matrix::<N>(g)).unwrap(),
            &matrix::<N>(&expected["metric"]),
        );
    }
    ok
}

fn list_of<const N: usize>(v: &Value) -> Vec<[f64; N]> {
    v.as_array()
        .map_or(Vec::new(), |a| a.iter().map(array::<N>).collect())
}

#[test]
fn the_changes_of_coordinates_answer_as_symcrys_pins_them() {
    let pins: Vec<ApiPin> = api_pins()
        .into_iter()
        .filter(|p| p.name == "changeOfCoordinates")
        .collect();
    assert_eq!(pins.len(), 13);
    for pin in &pins {
        let ok = if pin.entry == "symcrys/plane" {
            check_change::<2>(pin)
        } else {
            check_change::<3>(pin)
        };
        assert!(ok, "{} {:?}: {:?}", pin.entry, pin.args, pin.outcome);
    }
}
