//! The descriptions of operations of space are as ITA prints them: every entry of the blocks
//! "Symmetry operations" of Pnma, P4₂/mnm, P6₃/mmc and Ia3̄d (ITA 2006, Part 7, pp. 298, 468, 600
//! and 715; for Ia3̄d both sets), with its kind, the n and sense of its symbol, its screw or glide
//! vector, the location of its symmetry element and, for a rotoinversion, its inversion point.
//!
//! The operation an entry describes is derived from print alone: its linear part is that of the
//! coordinate triplet (n) of the general position, its translation w = `w_g` + (I − W)p for the
//! printed screw or glide vector `w_g` and a printed point p of the element (for a rotoinversion its
//! inversion point). That operation is checked to be the triplet (n) itself, in the (1/2,1/2,1/2)+
//! set (n) followed by the centring, modulo the lattice. A location is compared as the set of its
//! points, since in space the crate writes some lines and planes with other parameters than print
//! (`docs/conventions.md`, "Axes of operations").

mod common;

use symcrys_next::{
    AffineOp, AffineOperationDescription, AffineOperationKind, Coordinates, Matrix, NonMagnetic,
    Rational, Sense, Vector,
};

const OPERATIONS: &str = "references/itc/vol-a-2006-space-group-operations.md";

fn rational(text: &str) -> Rational {
    text.parse()
        .unwrap_or_else(|_| panic!("a fraction: {text}"))
}

/// A printed vector `(1/2,0,1/2)` without its parentheses.
fn vector(text: &str) -> Vector<Rational, 3> {
    let parts: Vec<Rational> = text.split(',').map(rational).collect();
    assert_eq!(parts.len(), 3, "a vector of space: {text}");
    Vector::new([parts[0], parts[1], parts[2]])
}

fn integer(x: i64) -> Rational {
    Rational::integer(x).expect("a small integer")
}

fn coordinates(text: &str) -> Coordinates<3> {
    text.parse()
        .unwrap_or_else(|_| panic!("printed coordinates: {text}"))
}

/// The groups of the transcription: their general positions and their blocks of operations, the
/// second block of Ia3̄d with the centring that follows its operations.
struct Group {
    heading: String,
    general: Vec<Coordinates<3>>,
    blocks: Vec<(Vector<Rational, 3>, Vec<String>)>,
}

fn groups() -> Vec<Group> {
    let text = common::read(OPERATIONS);
    let mut groups: Vec<Group> = Vec::new();
    // 0: none, 1: general position, 2: symmetry operations.
    let mut block = 0;
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            groups.push(Group {
                heading: heading.to_string(),
                general: Vec::new(),
                blocks: Vec::new(),
            });
            block = 0;
        } else if line.starts_with("General position") {
            block = 1;
        } else if line.starts_with("Symmetry operations") {
            let centring = if line.contains("(1/2,1/2,1/2)+ set") {
                vector("1/2,1/2,1/2")
            } else {
                Vector::new([Rational::ZERO; 3])
            };
            groups
                .last_mut()
                .expect("a group")
                .blocks
                .push((centring, Vec::new()));
            block = 2;
        } else if let Some((_, body)) = line
            .strip_prefix('(')
            .and_then(|rest| rest.split_once(") "))
            .filter(|(n, _)| n.bytes().all(|b| b.is_ascii_digit()))
        {
            let group = groups.last_mut().expect("a group");
            match block {
                1 => group.general.push(coordinates(body)),
                2 => group
                    .blocks
                    .last_mut()
                    .expect("a block")
                    .1
                    .push(body.to_string()),
                _ => panic!("an entry outside a block: {line}"),
            }
        }
    }
    groups
}

/// What one printed entry says: kind, n, sense, screw or glide vector, the operation for a
/// translation, the location and the inversion point.
#[derive(Debug)]
struct Printed {
    kind: AffineOperationKind,
    n: u8,
    sense: Option<Sense>,
    intrinsic: Option<Vector<Rational, 3>>,
    translation: Option<Vector<Rational, 3>>,
    location: Option<Coordinates<3>>,
    inversion_point: Option<Vector<Rational, 3>>,
}

fn printed(entry: &str) -> Printed {
    let (symbol, location) = match entry.split_once(' ') {
        Some((s, l)) => (s, Some(l)),
        None => (entry, None),
    };
    let (location, inversion_point) = match location.map(|l| l.split_once("; ")) {
        Some(Some((axis, point))) => (Some(coordinates(axis)), Some(coordinates(point).constant)),
        Some(None) => (location.map(coordinates), None),
        None => (None, None),
    };
    let (name, intrinsic) = match symbol.split_once('(') {
        Some((name, v)) => (name, Some(vector(v.trim_end_matches(')')))),
        None => (symbol, None),
    };
    let half = |i: usize| {
        let mut v = [Rational::ZERO; 3];
        v[i] = rational("1/2");
        Some(Vector::new(v))
    };
    let with = |kind, n, sense, intrinsic| Printed {
        kind,
        n,
        sense,
        intrinsic,
        translation: None,
        location,
        inversion_point,
    };
    match name {
        "1" => with(AffineOperationKind::Identity, 1, None, None),
        "t" => Printed {
            translation: intrinsic,
            ..with(AffineOperationKind::Translation, 1, None, None)
        },
        "-1" => with(AffineOperationKind::Inversion, 1, None, None),
        "m" => with(AffineOperationKind::Reflection, 2, None, None),
        "a" => with(AffineOperationKind::GlideReflection, 2, None, half(0)),
        "b" => with(AffineOperationKind::GlideReflection, 2, None, half(1)),
        "c" => with(AffineOperationKind::GlideReflection, 2, None, half(2)),
        "n" | "d" | "g" => {
            assert!(intrinsic.is_some(), "a glide vector is printed: {entry}");
            with(AffineOperationKind::GlideReflection, 2, None, intrinsic)
        }
        rotation => {
            let (bar, rest) = match rotation.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, rotation),
            };
            let (n, sense) = match rest.as_bytes() {
                [d] => (*d - b'0', None),
                [d, b'+'] => (*d - b'0', Some(Sense::Plus)),
                [d, b'-'] => (*d - b'0', Some(Sense::Minus)),
                _ => panic!("no symbol of an operation of space: {entry}"),
            };
            let kind = match (bar, intrinsic.is_some()) {
                (true, false) => AffineOperationKind::Rotoinversion,
                (false, false) => AffineOperationKind::Rotation,
                (false, true) => AffineOperationKind::ScrewRotation,
                (true, true) => panic!("a rotoinversion has no screw part: {entry}"),
            };
            with(kind, n, sense, intrinsic)
        }
    }
}

fn add(a: &Vector<Rational, 3>, b: &Vector<Rational, 3>) -> Vector<Rational, 3> {
    Vector::new(std::array::from_fn(|i| {
        a[i].checked_add(b[i]).expect("a small fraction")
    }))
}

fn sub(a: &Vector<Rational, 3>, b: &Vector<Rational, 3>) -> Vector<Rational, 3> {
    Vector::new(std::array::from_fn(|i| {
        a[i].checked_sub(b[i]).expect("a small fraction")
    }))
}

/// (I − W)p.
fn fixed_defect(w: &Matrix<i64, 3>, p: &Vector<Rational, 3>) -> Vector<Rational, 3> {
    let rows = w.rows();
    Vector::new(std::array::from_fn(|i| {
        (0..3).fold(p[i], |acc, j| {
            let term = p[j]
                .checked_mul(integer(rows[i][j]))
                .expect("a small fraction");
            acc.checked_sub(term).expect("a small fraction")
        })
    }))
}

/// The operation an entry describes, derived from print: the linear part of its triplet, and the
/// translation that takes a printed point of its element to itself plus the printed screw or glide
/// vector.
fn derived(linear: &Matrix<i64, 3>, entry: &Printed) -> AffineOp<3> {
    let zero = Vector::new([Rational::ZERO; 3]);
    let translation = match entry.kind {
        AffineOperationKind::Identity => zero,
        AffineOperationKind::Translation => entry.translation.expect("a printed translation"),
        _ => {
            let point = entry
                .inversion_point
                .or(entry.location.map(|l| l.constant))
                .expect("a printed location");
            add(
                &entry.intrinsic.unwrap_or(zero),
                &fixed_defect(linear, &point),
            )
        }
    };
    AffineOp::new(*linear, translation, NonMagnetic).unwrap()
}

/// The rank of a list of rational vectors of space.
fn rank(vectors: &[Vector<Rational, 3>]) -> usize {
    let mut rows: Vec<[Rational; 3]> = vectors.iter().map(|v| *v.components()).collect();
    let mut rank = 0;
    for column in 0..3 {
        let Some(pivot) = (rank..rows.len()).find(|&r| !rows[r][column].is_zero()) else {
            continue;
        };
        rows.swap(rank, pivot);
        let head = rows[rank];
        for (r, row) in rows.iter_mut().enumerate() {
            if r != rank && !row[column].is_zero() {
                let f = row[column]
                    .checked_div(head[column])
                    .expect("a small fraction");
                for (x, h) in row.iter_mut().zip(head) {
                    *x = x
                        .checked_sub(f.checked_mul(h).expect("a small fraction"))
                        .expect("a small fraction");
                }
            }
        }
        rank += 1;
    }
    rank
}

/// The non-zero columns of the coefficients of coordinates: the directions of their set.
fn directions(c: &Coordinates<3>) -> Vec<Vector<Rational, 3>> {
    let rows = c.linear.rows();
    (0..3)
        .map(|j| Vector::new(std::array::from_fn(|i| integer(rows[i][j]))))
        .filter(|v: &Vector<Rational, 3>| v.components().iter().any(|x| !x.is_zero()))
        .collect()
}

/// Whether two coordinates give the same set of points.
fn same_set(a: &Coordinates<3>, b: &Coordinates<3>) -> bool {
    let (da, db) = (directions(a), directions(b));
    let both: Vec<_> = da.iter().chain(&db).copied().collect();
    let mut shifted = da.clone();
    shifted.push(sub(&b.constant, &a.constant));
    rank(&da) == rank(&db) && rank(&both) == rank(&da) && rank(&shifted) == rank(&da)
}

/// The sense of the printed symbol about the axis of the linear part: print gives it about the
/// direction of its parameter (ITA 2006 § 11.1.2, p. 811), which is the axis or its reverse. An
/// operation described without a setting has the axis whose first non-zero component is positive
/// (`docs/conventions.md`, "Lattice operations without a setting").
fn sense_about_axis(entry: &Printed, description: &AffineOperationDescription<3>) -> Option<Sense> {
    let sense = entry.sense?;
    let location = entry.location.as_ref().expect("an axis is printed");
    let along = directions(location);
    assert_eq!(along.len(), 1, "an axis: {location}");
    let axis = description.linear.axis.expect("an axis of n = 3, 4, 6");
    assert!(
        axis.0.iter().find(|&&x| x != 0).is_some_and(|&x| x > 0),
        "the axis {axis:?} of an operation without a setting"
    );
    let axis: Vector<Rational, 3> = Vector::new(axis.0.map(integer));
    let reversed = axis.map(|x| -x);
    if along[0] == axis {
        Some(sense)
    } else {
        assert_eq!(along[0], reversed, "the axis {axis:?} along {location}");
        Some(match sense {
            Sense::Plus => Sense::Minus,
            Sense::Minus => Sense::Plus,
        })
    }
}

#[test]
fn every_operation_of_four_space_groups_is_described_as_its_block_symmetry_operations_prints_it() {
    let mut compared = 0;
    let mut groups_read = 0;
    for group in groups() {
        let name = &group.heading;
        for (centring, entries) in &group.blocks {
            assert_eq!(entries.len(), group.general.len(), "{name}");
            for (k, (entry, triplet)) in entries.iter().zip(&group.general).enumerate() {
                let context = format!("{name}, ({}) {entry}", k + 1);
                let p = printed(entry);
                let operation = derived(&triplet.linear, &p);
                // The derived operation is the triplet (n), followed by the centring, modulo the
                // lattice; in the (0,0,0)+ set it is the triplet itself.
                let expected = add(&triplet.constant, centring);
                let difference = sub(operation.translation_part(), &expected);
                assert!(
                    difference.components().iter().all(|x| x.is_integer()),
                    "{context}: not the operation of the triplet {triplet}"
                );
                if centring.components().iter().all(|x| x.is_zero()) {
                    assert_eq!(operation.translation_part(), &triplet.constant, "{context}");
                }
                let d = operation.describe().unwrap();
                assert_eq!(d.kind, p.kind, "{context}");
                assert_eq!(d.linear.n, p.n, "{context}");
                assert_eq!(d.linear.sense, sense_about_axis(&p, &d), "{context}");
                assert_eq!(d.intrinsic_translation, p.intrinsic, "{context}");
                assert_eq!(d.translation, p.translation, "{context}");
                assert_eq!(d.inversion_point, p.inversion_point, "{context}");
                match (&d.location, &p.location) {
                    (None, None) => {}
                    (Some(got), Some(want)) => assert!(
                        same_set(got, want),
                        "{context}: the location {got} is not the printed one"
                    ),
                    (got, want) => panic!("{context}: the location {got:?}, printed {want:?}"),
                }
                compared += 1;
            }
        }
        groups_read += 1;
    }
    assert_eq!((groups_read, compared), (4, 144));
}
