//! Every operation that the transcriptions of `references/` print with a translation part is read
//! from decimals as print gives it in fractions (`docs/process/conventions.md`, "Translations
//! written as decimals"): each component of its translation part rounded to 3 to 17 places, in its
//! text and in floating point (`AffineOp::read`). The operations are the general positions, with
//! the centrings of their pages, of:
//!
//! - the 17 plane groups, ITA 2016 Chapter 2.2 (pp. 176–192), and the 7 frieze groups, ITC Vol. E
//!   (2010) Part 2 (pp. 32–38);
//! - the space groups Pnma, P4₂/mnm, P6₃/mmc and Ia3̄d, ITA 2006 Part 7 (pp. 299, 469, 601, 717);
//! - the magnetic space group 51.14.400, ITA 2016 Table 3.6.3.2 (p. 862);
//!
//! and the centring vectors of ITA 2016 Table 2.1.1.2 (p. 144), the translations (I, w). The
//! denominators of all of them are 2, 3 and 4: what the conventions say of the multiples of 1/24 is
//! checked as far as these.

mod common;

use std::collections::BTreeSet;

use common::markdown::Document;
use symcrys::{
    AffineOp, CoordinateChange, Coordinates, Error, Magnetic, Matrix, NonMagnetic, Rational, SymOp,
    Vector,
};

const SPACE_GROUPS: &str = "references/itc/vol-a-2006-space-group-operations.md";
const MAGNETIC: &str = "references/itc/vol-a-2016-tables-3.6.3.1-3.6.3.2.md";
const CENTRINGS: &str = "references/itc/vol-a-2016-table-2.1.1.2.md";

/// The fraction `x` rounded to `places` decimals, in integers, a half rounded up (no fraction here
/// lies at one), and written with its sign.
fn decimal(x: Rational, places: u32) -> String {
    let unit = 10_i128.pow(places);
    let (p, q) = (i128::from(x.numer()), i128::from(x.denom()));
    let n = (2 * p * unit + q).div_euclid(2 * q);
    let sign = if n < 0 { '-' } else { '+' };
    let width = usize::try_from(places).unwrap();
    format!("{sign}{}.{:0width$}", n.abs() / unit, n.abs() % unit)
}

/// A printed vector of `N` fractions, `(1/2,0,1/2)+` or `2/3, 1/3`.
fn vector<const N: usize>(text: &str) -> Vector<Rational, N> {
    let inner = text.trim().trim_start_matches('(').trim_end_matches(")+");
    let parts: Vec<Rational> = inner
        .split(',')
        .map(|x| x.trim().parse().unwrap())
        .collect();
    Vector::new(
        parts
            .try_into()
            .unwrap_or_else(|_| panic!("{N} components: {text}")),
    )
}

/// The printed coordinates with the centring `centring`, read from decimals of every length, and
/// the denominators of its translation part added to `denominators`.
fn check<const N: usize>(
    coordinates: &str,
    centring: &Vector<Rational, N>,
    denominators: &mut BTreeSet<i64>,
) {
    let printed: Coordinates<N> = coordinates.parse().unwrap();
    let w = printed.constant.checked_add(centring).unwrap();
    let op = AffineOp::<N>::new(printed.linear, w, NonMagnetic).unwrap();
    let primed: AffineOp<N, Magnetic> = SymOp::new(printed.linear, w, Magnetic(true)).unwrap();
    denominators.extend(w.components().iter().map(|x| x.denom()));
    let linear = Coordinates::from_linear(printed.linear).to_string();
    for places in 3..=17 {
        let decimals = w.components().map(|x| decimal(x, places));
        let text = linear
            .split(',')
            .zip(&decimals)
            .zip(w.components())
            .map(|((form, d), x)| {
                // A component that is zero is written with its places every other time.
                if x.is_zero() && places % 2 == 0 {
                    form.to_string()
                } else {
                    format!("{form}{d}")
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(text.parse(), Ok(op), "{coordinates}: {text}");
        assert_eq!(format!("{text},-1").parse(), Ok(primed), "{text},-1");
        let read = Vector::new(decimals.map(|d| d.parse::<f64>().unwrap()));
        assert_eq!(
            AffineOp::read(printed.linear, read, NonMagnetic),
            Ok(op),
            "{coordinates}: {read:?}"
        );
        assert_eq!(
            AffineOp::read(printed.linear, read, Magnetic(true)),
            Ok(primed)
        );
    }
    // The doubles nearest to the fractions and those beside them, as a program computes them.
    let nearest = w.map(Rational::to_f64);
    for read in [
        nearest,
        nearest.map(f64::next_up),
        nearest.map(f64::next_down),
    ] {
        assert_eq!(
            AffineOp::read(printed.linear, read, NonMagnetic),
            Ok(op),
            "{coordinates}: {read:?}"
        );
    }
}

#[test]
fn every_printed_operation_is_read_from_decimals_of_3_to_17_places() {
    let mut denominators = BTreeSet::new();
    let (mut read, mut printed) = (0, 0);

    let document = Document::parse(&common::read(common::plane_groups::PLANE_GROUPS));
    for page in common::plane_groups::pages(&document) {
        let positions = page.positions();
        let centrings: Vec<Vector<Rational, 2>> = match page.section.field("Centring") {
            Some(field) => field.split_whitespace().map(vector).collect(),
            None => vec![Vector::zero()],
        };
        let coordinates = positions.column_cells("Coordinates").unwrap()[0];
        for centring in &centrings {
            for c in coordinates.split("; ") {
                check::<2>(c, centring, &mut denominators);
                read += 1;
            }
        }
        let multiplicity = positions.column_cells("Multiplicity").unwrap()[0];
        printed += multiplicity.parse::<usize>().unwrap();
    }
    let document = Document::parse(&common::read(common::frieze::FRIEZE_GROUPS));
    for (_, page) in common::frieze::pages(&document) {
        let table = page.tables().unwrap().remove(0);
        for c in table.column_cells("Coordinates").unwrap()[0].split("; ") {
            check::<2>(c, &Vector::zero(), &mut denominators);
            read += 1;
        }
        let multiplicity = table.column_cells("Multiplicity").unwrap()[0];
        printed += multiplicity.parse::<usize>().unwrap();
    }
    // As many operations as the printed multiplicities of the general positions.
    assert_eq!(read, printed);
    assert_eq!(denominators, BTreeSet::from([1, 2]));

    let document = Document::parse(&common::read(SPACE_GROUPS));
    let mut orders = Vec::new();
    for section in document.sections().iter().filter(|s| s.level == 2) {
        let Some(general) = section.block("General position") else {
            continue;
        };
        // The second set of Ia3̄d, as the head of its general position prints it.
        let mut centrings = vec![Vector::zero()];
        if section.heading.contains("Ia-3d") {
            centrings.push(vector::<3>("(1/2,1/2,1/2)+"));
        }
        let mut order = 0;
        for centring in &centrings {
            for line in general.lines {
                let (_, c) = line.split_once(") ").expect("a numbered entry");
                check::<3>(c, centring, &mut denominators);
                order += 1;
            }
        }
        orders.push(order);
    }
    // The multiplicities of the general positions: 8d of Pnma, 16k of P4₂/mnm, 24l of P6₃/mmc and
    // 96h of Ia3̄d.
    assert_eq!(orders, [8, 16, 24, 96]);
    assert_eq!(denominators, BTreeSet::from([1, 2, 4]));

    let document = Document::parse(&common::read(MAGNETIC));
    let table = document.section("Table 3.6.3.2").unwrap().tables().unwrap();
    for c in table[0].column_cells("Coordinate triplet").unwrap() {
        for centring in ["0,0,0", "0,1,0"] {
            check::<3>(c, &vector(centring), &mut denominators);
        }
    }

    let document = Document::parse(&common::read(CENTRINGS));
    for (name, identity) in [("Two dimensions", "x,y"), ("Three dimensions", "x,y,z")] {
        let table = document.section(name).unwrap().tables().unwrap().remove(0);
        for cell in table
            .column_cells("Coordinates of lattice points within cell")
            .unwrap()
        {
            // The two sets of the rhombohedral centring, each with its setting in brackets.
            for set in cell.split(" / ") {
                let set = set.split(" (").next().unwrap();
                for point in set.split("; ") {
                    if identity.len() == 3 {
                        check::<2>(identity, &vector(point), &mut denominators);
                    } else {
                        check::<3>(identity, &vector(point), &mut denominators);
                    }
                }
            }
        }
    }
    assert_eq!(denominators, BTreeSet::from([1, 2, 3, 4]));
}

#[test]
fn the_eighths_of_an_origin_at_a_special_position_are_read() {
    // The general position of Ia3̄d about the origin 1/8,0,1/4, the first point of its position 24c
    // (ITA 2006, p. 717): w′ = w + (W − I)p.
    let document = Document::parse(&common::read(SPACE_GROUPS));
    let sections = document.sections();
    let section = sections
        .iter()
        .find(|s| s.level == 2 && s.heading.contains("Ia-3d"))
        .unwrap();
    let special = section.block("Special positions").unwrap();
    let line = special
        .lines
        .iter()
        .find(|l| l.starts_with("24c "))
        .unwrap();
    let origin = line.split("; ").next().unwrap().rsplit(' ').next().unwrap();
    assert_eq!(origin, "1/8,0,1/4");
    let one = Matrix::<Rational, 3>::identity();
    let change = CoordinateChange::new(one, vector(origin)).unwrap();
    let mut denominators = BTreeSet::new();
    for line in section.block("General position").unwrap().lines {
        let (_, c) = line.split_once(") ").expect("a numbered entry");
        let op: AffineOp<3> = c.parse().unwrap();
        let shifted = op.transformed(&change).unwrap();
        check::<3>(&shifted.to_string(), &Vector::zero(), &mut denominators);
    }
    assert_eq!(denominators, BTreeSet::from([1, 2, 4, 8]));
}

#[test]
fn a_linear_part_and_a_component_are_refused_as_what_they_are() {
    let one = Matrix::<i64, 2>::identity();
    let read = |w: [f64; 2]| AffineOp::read(one, Vector::new(w), NonMagnetic);
    let operation = "AffineOp::read";
    assert_eq!(
        read([0.5, 0.337]),
        Err(Error::NotWrittenTranslation {
            operation,
            component: 1,
            value: 0.337
        })
    );
    assert_eq!(read([0.0, f64::NAN]), Err(Error::NotFinite { operation }));
    assert_eq!(read([1e19, 0.0]), Err(Error::Overflow { operation }));
    // An integer in floating point is itself, also where its shortest digits are another one's.
    let large = 1_i64 << 60;
    #[allow(clippy::cast_precision_loss)]
    let op = read([large as f64, -0.0]).unwrap();
    let expected = Vector::new([Rational::try_from(large).unwrap(), Rational::ZERO]);
    assert_eq!(*op.translation_part(), expected);
    // The linear part first, whatever the translation part.
    assert_eq!(
        AffineOp::read(
            Matrix::new([[2, 0], [0, 1]]),
            Vector::new([0.337, 0.0]),
            NonMagnetic
        ),
        Err(Error::NotUnimodular {
            operation,
            determinant: "2".into()
        })
    );
}
