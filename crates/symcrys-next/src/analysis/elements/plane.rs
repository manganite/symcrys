//! The rotation points and mirror lines of a plane group modulo the lattice ℤ², exact, and the
//! oriented site-symmetry symbol of a group of operations of the plane.
//!
//! In the plane a point with a site symmetry other than 1 is a rotation point or lies on a mirror
//! line: a site-symmetry group that holds two reflections holds their product, a rotation. So the
//! special Wyckoff positions of a plane group are the orbits of these elements (symcrys
//! `docs/conventions.md`, "Plane groups", "Wyckoff positions").

use super::plane_lattice_symmetry_directions;
use crate::catalogue::PlaneCrystalSystem;
use crate::error::Result;
use crate::lattice::Uvw;
use crate::lattice::indices::reduce;
use crate::math::exact::BigFraction;
use crate::math::{Matrix, Rational, Vector};
use crate::op::AffineOp;

/// A rotation point or a mirror line of a plane group with all its lattice translates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlaneElement {
    /// A rotation point, its coordinates in [0, 1).
    Point(Vector<Rational, 2>),
    /// The mirror lines n·x = c + m, m ∈ ℤ: `normal` is n, primitive, its first non-zero component
    /// positive; `constant` is c, in [0, 1). A lattice translation s moves the line n·x = c onto
    /// n·x = c + n·s, and n·s takes every integer value, n being primitive.
    Line {
        /// The normal n, a row of integers.
        normal: [i64; 2],
        /// The constant c, in [0, 1).
        constant: Rational,
    },
}

impl PlaneElement {
    /// The lines n·x = c + m for a non-zero row n of integers, not necessarily primitive.
    pub(crate) fn line(normal: [i64; 2], constant: Rational) -> Result<Self> {
        let primitive = reduce(normal)?;
        // n = g·n′, so n·x = c is n′·x = c/g.
        let g = if normal[0] == 0 {
            normal[1] / primitive[1]
        } else {
            normal[0] / primitive[0]
        };
        let sign = if primitive[0] == 0 {
            primitive[1].signum()
        } else {
            primitive[0].signum()
        };
        let constant = constant.checked_div(Rational::integer(g * sign)?)?;
        Ok(Self::Line {
            normal: primitive.map(|x| x * sign),
            constant: constant.fract(),
        })
    }

    /// The direction of a line, the shortest lattice vector along it with its first non-zero
    /// component positive; none for a point.
    pub(crate) fn direction(&self) -> Option<[i64; 2]> {
        let Self::Line { normal: [a, b], .. } = *self else {
            return None;
        };
        // (−b, a) is normal to (a, b) and primitive with it.
        Some(if b > 0 || (b == 0 && a < 0) {
            [b, -a]
        } else {
            [-b, a]
        })
    }

    /// A point of the element: the rotation point, or the point of the line n·x = c on an axis.
    pub(crate) fn point(&self) -> Result<Vector<Rational, 2>> {
        match *self {
            Self::Point(p) => Ok(p),
            Self::Line {
                normal: [a, b],
                constant,
            } => Ok(if a == 0 {
                Vector::new([Rational::ZERO, constant.checked_div(Rational::integer(b)?)?])
            } else {
                Vector::new([constant.checked_div(Rational::integer(a)?)?, Rational::ZERO])
            }),
        }
    }

    /// The image under an operation, with all its lattice translates.
    pub(crate) fn image(&self, op: &AffineOp<2>) -> Result<Self> {
        match *self {
            Self::Point(p) => Ok(Self::Point(reduced_image(op, &p)?)),
            Self::Line { normal, constant } => {
                // y = Wx + w carries n·x = c onto (W⁻ᵀn)·y = c + (W⁻ᵀn)·w; W⁻ᵀn is the image
                // of n as Miller indices.
                let image = *op.face(&Vector::new(normal))?.components();
                let w = op.translation_part();
                let shift = Rational::integer(image[0])?
                    .checked_mul(w[0])?
                    .checked_add(Rational::integer(image[1])?.checked_mul(w[1])?)?;
                Self::line(image, constant.checked_add(shift)?)
            }
        }
    }

    /// Whether the operation, with some lattice translation, fixes every point of the element:
    /// W·x + w ≡ x modulo ℤ² for a point x of it, and for a line W·d = d.
    pub(crate) fn is_fixed_by(&self, op: &AffineOp<2>) -> Result<bool> {
        if let Some(d) = self.direction() {
            let d = Vector::new(d);
            if op.linear_part().checked_apply(&d)? != d {
                return Ok(false);
            }
        }
        Ok(fixing_translation(op, &self.point()?)?.is_some())
    }
}

/// The lattice translation t with W·x + w + t = x, where W·x + w − x is an integer vector; none
/// where it is not. Decided exactly for every x, in fractions of integers of any length.
///
/// # Errors
///
/// [`Error::Overflow`](crate::error::Error::Overflow) for a component of t beyond `i64`.
pub(crate) fn fixing_translation(
    op: &AffineOp<2>,
    x: &Vector<Rational, 2>,
) -> Result<Option<Vector<i64, 2>>> {
    let w = op.linear_part().rows();
    let shift = op.translation_part();
    let mut t = [0; 2];
    for i in 0..2 {
        // x − W·x − w.
        let mut sum = BigFraction::of(x[i]).sub(&BigFraction::of(shift[i]));
        for (j, &entry) in w[i].iter().enumerate() {
            sum = sum.sub(&BigFraction::of(Rational::integer(entry)?).mul(&BigFraction::of(x[j])));
        }
        if !sum.is_integer() {
            return Ok(None);
        }
        t[i] = sum.to_rational(OPERATION)?.numer();
    }
    Ok(Some(Vector::new(t)))
}

const OPERATION: &str = "site symmetry of a point";

/// The image W·x + w modulo ℤ², in [0, 1)², reduced in fractions of integers of any length, so
/// that an overflow means only that the reduced image does not fit.
///
/// # Errors
///
/// [`Error::Overflow`](crate::error::Error::Overflow) where a component of the reduced image does
/// not fit.
pub(crate) fn reduced_image(
    op: &AffineOp<2>,
    x: &Vector<Rational, 2>,
) -> Result<Vector<Rational, 2>> {
    let w = op.linear_part().rows();
    let shift = op.translation_part();
    let mut out = [Rational::ZERO; 2];
    for (i, o) in out.iter_mut().enumerate() {
        let mut sum = BigFraction::of(shift[i]);
        for (j, &entry) in w[i].iter().enumerate() {
            sum = sum.add(&BigFraction::of(Rational::integer(entry)?).mul(&BigFraction::of(x[j])));
        }
        *o = sum
            .minus_multiple(&sum.floor_quotient(1), 1)
            .to_rational(OPERATION)?;
    }
    Ok(Vector::new(out))
}

/// The rotation points and mirror lines of a group of operations of the plane modulo ℤ², each
/// once, in the order of the operations whose fixed sets they are.
///
/// An element is the fixed set of an operation (W, w + t) with t ∈ ℤ² and W ≠ I; it has a lattice
/// translate that meets the cell [0, 1)², and for a point x of the cell (I − W)x = w + t bounds t:
/// each component of (I − W)x lies within the sum Rₖ of the magnitudes of its row, so that with
/// w in [0, 1)² every tₖ lies in [−Rₖ − 1, Rₖ].
pub(crate) fn elements(ops: &[AffineOp<2>]) -> Result<Vec<PlaneElement>> {
    let mut found: Vec<PlaneElement> = Vec::new();
    for op in ops {
        let [[a, b], [c, d]] = *op.linear_part().rows();
        let m = [[1 - a, -b], [-c, 1 - d]];
        if m == [[0, 0], [0, 0]] {
            continue;
        }
        let w = op.translation_part().fract();
        let bound = m.map(|row| row[0].abs() + row[1].abs());
        for t0 in -bound[0] - 1..=bound[0] {
            for t1 in -bound[1] - 1..=bound[1] {
                let v = [
                    w[0].checked_add(Rational::integer(t0)?)?,
                    w[1].checked_add(Rational::integer(t1)?)?,
                ];
                if let Some(element) = fixed_set(m, v)?
                    && !found.contains(&element)
                {
                    found.push(element);
                }
            }
        }
    }
    Ok(found)
}

/// The fixed set of (W, v) for M = I − W ≠ 0: the solutions x of M·x = v, a rotation point where M
/// is invertible, a mirror line where it has rank 1 and v lies in its image; none for a glide
/// reflection, whose v does not.
fn fixed_set(m: [[i64; 2]; 2], v: [Rational; 2]) -> Result<Option<PlaneElement>> {
    let r = Rational::integer;
    let matrix = Matrix::new(m);
    if matrix.det()? != 0 {
        let x = matrix.inverse()?.checked_apply(&Vector::new(v))?;
        return Ok(Some(PlaneElement::Point(x.fract())));
    }
    // The rows are multiples of the normal; M·x = v is solvable where v is a multiple of a
    // non-zero column, the image of M.
    let k = usize::from(m[0] == [0, 0]);
    let column = if m[0][0] == 0 && m[1][0] == 0 {
        [m[0][1], m[1][1]]
    } else {
        [m[0][0], m[1][0]]
    };
    let cross = r(column[0])?
        .checked_mul(v[1])?
        .checked_sub(r(column[1])?.checked_mul(v[0])?)?;
    if !cross.is_zero() {
        return Ok(None);
    }
    PlaneElement::line(m[k], v[k]).map(Some)
}

/// The oriented site-symmetry symbol of a group of linear parts of the plane (ITA 2016 § 2.1.3.12,
/// p. 163): `1` for the trivial group; else the order of its rotations (a dot for 1), then per set
/// of symmetry directions of the lattice (ITA 2016 Table 2.1.3.1, p. 151) one `m` for each orbit of
/// its directions under the group that carries a mirror normal to it, a dot if none does (`2mm.`,
/// `..m`, `4mm`).
///
/// The matrices are those of a plane group or plane point group, with entries of magnitude at most
/// 1, so that their products with the directions of the lattice are small.
pub(crate) fn oriented_symbol(system: PlaneCrystalSystem, site: &[&Matrix<i64, 2>]) -> String {
    if site.len() == 1 {
        return "1".into();
    }
    let rotations = site.iter().filter(|w| w.det() == Ok(1)).count();
    // The normal of a mirror is the direction its reflection reverses, along the columns of W − I.
    let normals: Vec<[i64; 2]> = site
        .iter()
        .filter(|w| w.det() == Ok(-1))
        .map(|w| {
            let [[a, b], [c, d]] = *w.rows();
            if a - 1 == 0 && c == 0 {
                [b, d - 1]
            } else {
                [a - 1, c]
            }
        })
        .collect();
    let parallel = |p: [i64; 2], q: [i64; 2]| Matrix::new([p, q]).det() == Ok(0);
    let image = |w: &Matrix<i64, 2>, u: Uvw<2>| {
        *w.checked_apply(&Vector::new(u.0))
            .expect("a matrix of a plane group maps a symmetry direction to a small vector")
            .components()
    };
    let mut symbol = if rotations == 1 {
        ".".to_string()
    } else {
        rotations.to_string()
    };
    for set in plane_lattice_symmetry_directions(system) {
        let mut orbits: Vec<Vec<[i64; 2]>> = Vec::new();
        for &u in *set {
            if orbits.iter().flatten().any(|&x| parallel(x, u.0)) {
                continue;
            }
            orbits.push(
                set.iter()
                    .map(|x| x.0)
                    .filter(|&x| site.iter().any(|w| parallel(image(w, u), x)))
                    .collect(),
            );
        }
        let carrying = orbits
            .iter()
            .filter(|o| o.iter().any(|&x| normals.iter().any(|&n| parallel(n, x))))
            .count();
        if carrying == 0 {
            symbol.push('.');
        } else {
            symbol.push_str(&"m".repeat(carrying));
        }
    }
    symbol
}

#[cfg(test)]
mod tests {
    use super::{PlaneElement, elements, oriented_symbol};
    use crate::catalogue::{CatalogueKey, PlaneCrystalSystem, PlaneGroup};
    use crate::math::{Matrix, Rational, Vector};

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    fn found(group: PlaneGroup) -> Vec<PlaneElement> {
        elements(group.default_setting().operations()).unwrap()
    }

    #[test]
    fn the_twofold_points_of_p2_are_the_four_halves_of_the_cell() {
        let mut points: Vec<[Rational; 2]> = found(PlaneGroup::P2)
            .iter()
            .map(|e| match e {
                PlaneElement::Point(p) => *p.components(),
                PlaneElement::Line { .. } => panic!("p2 has no mirror line"),
            })
            .collect();
        points.sort();
        let (zero, half) = (r(0, 1), r(1, 2));
        assert_eq!(
            points,
            [[zero, zero], [zero, half], [half, zero], [half, half]]
        );
    }

    #[test]
    fn a_glide_line_is_no_element_and_a_mirror_line_is_one_per_translate() {
        assert_eq!(found(PlaneGroup::Pg), []);
        // pm: the mirror lines 1/2,y and 0,y, x = 1/2 and x = 0.
        let lines = found(PlaneGroup::Pm);
        assert_eq!(
            lines,
            [
                PlaneElement::line([1, 0], r(1, 2)).unwrap(),
                PlaneElement::line([1, 0], r(0, 1)).unwrap(),
            ]
        );
        // cm: the mirror line 0,y once, its translate by the centring 1/2,y too.
        assert_eq!(found(PlaneGroup::Cm).len(), 2);
    }

    #[test]
    fn a_line_is_kept_with_a_primitive_normal_and_its_constant_modulo_one() {
        assert_eq!(
            PlaneElement::line([-2, 2], r(3, 1)).unwrap(),
            PlaneElement::Line {
                normal: [1, -1],
                constant: r(1, 2),
            }
        );
        let line = PlaneElement::line([0, -3], r(1, 1)).unwrap();
        assert_eq!(line.direction(), Some([1, 0]));
        assert_eq!(
            line.point().unwrap(),
            Vector::new([r(0, 1), r(2, 3)]),
            "0·x + y = 2/3"
        );
        assert_eq!(
            PlaneElement::line([1, 1], r(0, 1)).unwrap().direction(),
            Some([1, -1])
        );
        assert_eq!(
            PlaneElement::line([1, 0], r(0, 1)).unwrap().direction(),
            Some([0, 1])
        );
    }

    #[test]
    fn the_image_of_a_line_is_the_line_moved_by_the_operation() {
        use crate::op::{AffineOp, NonMagnetic};
        // x + y = 0 moved by (1/4, 1/3) is x + y = 7/12.
        let shift = AffineOp::new(
            Matrix::identity(),
            Vector::new([r(1, 4), r(1, 3)]),
            NonMagnetic,
        )
        .unwrap();
        let line = PlaneElement::line([1, 1], r(0, 1)).unwrap();
        assert_eq!(
            line.image(&shift).unwrap(),
            PlaneElement::line([1, 1], r(7, 12)).unwrap()
        );
        // y = 1/3 under the fourfold rotation -y,x followed by (1/4, 0) is x = -1/3 + 1/4.
        let rotation = AffineOp::new(
            Matrix::new([[0, -1], [1, 0]]),
            Vector::new([r(1, 4), r(0, 1)]),
            NonMagnetic,
        )
        .unwrap();
        let line = PlaneElement::line([0, 1], r(1, 3)).unwrap();
        assert_eq!(
            line.image(&rotation).unwrap(),
            PlaneElement::line([1, 0], r(-1, 12)).unwrap()
        );
    }

    #[test]
    fn every_element_is_fixed_by_an_operation_and_its_images_are_elements() {
        for &group in PlaneGroup::ALL {
            let ops = group.default_setting().operations();
            let all = found(group);
            for e in &all {
                assert!(ops.iter().skip(1).any(|op| e.is_fixed_by(op).unwrap()));
                for op in ops {
                    assert!(all.contains(&e.image(op).unwrap()), "{group:?} {e:?}");
                }
            }
        }
    }

    #[test]
    fn the_oriented_symbol_counts_the_rotations_and_the_orbits_of_directions_with_a_mirror() {
        let m = |rows| Matrix::new(rows);
        let one = m([[1, 0], [0, 1]]);
        let two = m([[-1, 0], [0, -1]]);
        let mx = m([[-1, 0], [0, 1]]);
        let my = m([[1, 0], [0, -1]]);
        let diagonal = m([[0, 1], [1, 0]]);
        let square = PlaneCrystalSystem::Square;
        assert_eq!(oriented_symbol(square, &[&one]), "1");
        assert_eq!(oriented_symbol(square, &[&one, &two, &mx, &my]), "2mm.");
        assert_eq!(oriented_symbol(square, &[&one, &diagonal]), "..m");
        assert_eq!(
            oriented_symbol(PlaneCrystalSystem::Rectangular, &[&one, &mx]),
            ".m."
        );
        assert_eq!(
            oriented_symbol(PlaneCrystalSystem::Oblique, &[&one, &two]),
            "2"
        );
    }
}
