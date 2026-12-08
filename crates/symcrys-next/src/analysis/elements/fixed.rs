//! Fixed sets modulo a lattice of translations, in every dimension and for every rank of the
//! lattice: the points that an operation (W, w + t) fixes for a lattice translation t, with all
//! their lattice translates, exact (ITA 2016 § 1.2.2.4, pp. 15–17). The location of a symmetry
//! element is the fixed set of an operation reduced by its intrinsic translation (§ 1.2.3,
//! pp. 18–21), and a point with a site symmetry other than 1 lies on a fixed set.
//!
//! The operations (W, w + t), t in the lattice L, fall into classes with one location modulo L:
//! a translation s conjugates (W, w + t) into (W, w + t + (I − W)s), the element moved by s, and a
//! vector t of L in the kernel of I − W changes the intrinsic translation alone. So the locations
//! modulo L are one per coset of L modulo (I − W)L + (L ∩ ker(I − W)), a sublattice of full rank,
//! and the box of the diagonal of its Hermite normal form holds one t of each coset.
//!
//! The lattices are those of the catalogue: spanned by basis vectors eᵢ of the coordinate system,
//! ℤ in the periodic coordinates and {0} in the others, the centring translations of a group
//! further translations where it has them. A translation moves an element of a group of the
//! catalogue only along the periodic coordinates.

use crate::analysis::orbits::caller::{fixing, image};
use crate::analysis::{AffineOperationDescription, AffineOperationKind};
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::lattice::Coordinates;
use crate::math::exact::{self, BigFraction, Equation};
use crate::math::normal_form::{hermite, nullspace, relations};
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};

const OPERATION: &str = "fixed set of an operation";

/// The lattices and further translations are small exact data of the catalogue.
const DATA: &str = "the lattices and translations of the catalogue are small exact data";

/// An integer as an exact fraction.
fn integer(x: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(x))
}

/// The set of the points x with a·x = t, written as the location of a symmetry element: its
/// directions the shortest integer vectors of the reduced echelon basis of the solutions of
/// a·x = 0, the first non-zero component of each positive, each in the column of its first
/// non-zero component; its constant the solution whose coordinates are zero from the last
/// backwards, as far as the set allows.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow), named after `operation`, where a direction or the
/// constant does not fit.
///
/// # Panics
///
/// Where a·x = t has no solution, a fault of the caller in the crate.
pub(crate) fn location<const N: usize>(
    a: &exact::Rows<N>,
    t: &[BigFraction; N],
    operation: &'static str,
) -> Result<Coordinates<N>> {
    let system: Vec<Equation<N>> = a.iter().cloned().zip(t.iter().cloned()).collect();
    let (equations, _) =
        exact::reduced(system).expect("the equations of a location have a solution");
    // The directions: the reduced echelon form of a basis of the solutions of a·x = 0, so that
    // each has its own first non-zero component, the column of its parameter.
    let (directions, pivots) = exact::primitive_echelon(&exact::nullspace(a), operation)?;
    let mut linear = [[0; N]; N];
    for (d, first) in directions.into_iter().zip(pivots) {
        for (row, x) in linear.iter_mut().zip(d) {
            row[first] = x;
        }
    }
    // The constant: a·x = t with x_i = 0 added from the last coordinate backwards while each
    // equation is independent of those before, until the solution is one point.
    let mut constrained = equations;
    for i in (0..N).rev() {
        if constrained.len() == N {
            break;
        }
        let mut row: [BigFraction; N] = std::array::from_fn(|_| integer(0));
        row[i] = integer(1);
        let mut candidate = constrained.clone();
        candidate.push((row, integer(0)));
        // An equation x_i = 0 that depends on those before either adds nothing or contradicts
        // them; one that does not keeps the system solvable and fixes one more parameter.
        if let Some((next, _)) = exact::reduced(candidate)
            && next.len() > constrained.len()
        {
            constrained = next;
        }
    }
    let point: [BigFraction; N] = std::array::from_fn(|i| constrained[i].1.clone());
    Ok(Coordinates {
        linear: Matrix::new(linear),
        constant: Vector::new(exact::to_rationals(&point, operation)?),
    })
}

/// The flat through `point` along the integer `directions`, linearly independent, written as
/// [`location`] writes it: the solutions of n·x = n·point for the normals n of the directions.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a direction or the constant does not fit.
pub(crate) fn flat<const N: usize>(
    point: &[BigFraction; N],
    directions: &[[i64; N]],
    operation: &'static str,
) -> Result<Coordinates<N>> {
    let normals = nullspace(directions);
    let mut a: exact::Rows<N> = std::array::from_fn(|_| std::array::from_fn(|_| integer(0)));
    let mut t: [BigFraction; N] = std::array::from_fn(|_| integer(0));
    for (k, n) in normals.iter().enumerate() {
        a[k] = n.map(integer);
        t[k] = n
            .iter()
            .zip(point)
            .fold(integer(0), |s, (&c, x)| s.add(&integer(c).mul(x)));
    }
    location(&a, &t, operation)
}

/// The directions of a location: its non-zero columns, in their order.
pub(crate) fn directions<const N: usize>(location: &Coordinates<N>) -> Vec<[i64; N]> {
    let rows = location.linear.rows();
    (0..N)
        .map(|j| std::array::from_fn(|i| rows[i][j]))
        .filter(|d: &[i64; N]| d.iter().any(|&x| x != 0))
        .collect()
}

/// A translation as the change of the constant of a location, with the translation itself.
pub(crate) type Shift<const N: usize> = ([Rational; N], [BigFraction; N]);

/// The classes of the translations `generators` modulo ℤ in the coordinates where `wraps`
/// holds, each the sum of generators brought into [0, 1) there, with the translation it is.
///
/// # Panics
///
/// Where a generator moves a coordinate that does not wrap, so that the classes are infinitely
/// many, a fault of the caller in the crate.
pub(crate) fn classes<const N: usize>(
    generators: &[Shift<N>],
    wraps: impl Fn(usize) -> bool,
) -> Vec<Shift<N>> {
    let zero: [BigFraction; N] = std::array::from_fn(|_| integer(0));
    let mut found: Vec<Shift<N>> = vec![([Rational::ZERO; N], zero)];
    let mut i = 0;
    while i < found.len() {
        for (g, s) in generators {
            let (x, t) = &found[i];
            let mut sum = [Rational::ZERO; N];
            let mut shift = exact::sum(t, s);
            for j in 0..N {
                let y = x[j].checked_add(g[j]).expect(DATA);
                if wraps(j) {
                    let f = y.floor();
                    sum[j] = y.fract();
                    shift[j] = shift[j].minus_multiple(&BigInt::from_i64(f), 1);
                } else {
                    assert!(
                        y.is_zero(),
                        "a translation of a group of the catalogue moves its elements only \
                         along the periodic coordinates"
                    );
                }
            }
            if !found.iter().any(|(y, _)| *y == sum) {
                found.push((sum, shift));
            }
        }
        i += 1;
    }
    found
}

/// The coordinates compared from the last backwards.
pub(crate) fn cmp_from_back(a: &[BigFraction], b: &[BigFraction]) -> std::cmp::Ordering {
    a.iter()
        .rev()
        .zip(b.iter().rev())
        .map(|(x, y)| x.cmp_value(y))
        .find(|o| o.is_ne())
        .unwrap_or(std::cmp::Ordering::Equal)
}

/// The least translate of a location modulo the lattice and the further translations
/// `centring`: of its translates whose constant has its periodic coordinates in [0, 1), the one
/// whose constant is least, its coordinates compared from the last backwards; with the
/// translation that moves the location onto it.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where the constant does not fit, which happens
/// only in a coordinate that is not periodic.
pub(crate) fn least_translate<const N: usize>(
    location: &Coordinates<N>,
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
) -> Result<(Vector<Rational, N>, [BigFraction; N])> {
    let along = directions(location);
    // A translation s changes the constant by the constant of the flat through s.
    let project = |s: &[BigFraction; N]| -> [Rational; N] {
        *flat(s, &along, OPERATION)
            .expect(DATA)
            .constant
            .components()
    };
    // A coordinate is free where the constant is not zero by the rule: a unit vector along it
    // changes the constant by itself.
    let mut free = [false; N];
    let mut generators: Vec<Shift<N>> = Vec::new();
    for (j, f) in free.iter_mut().enumerate() {
        let unit: [BigFraction; N] = std::array::from_fn(|i| integer(i64::from(i == j)));
        let change = project(&unit);
        *f = change
            == std::array::from_fn(|i| {
                if i == j {
                    Rational::ONE
                } else {
                    Rational::ZERO
                }
            });
        if !*f && lattice.periodic(j) {
            generators.push((change, unit));
        }
    }
    for tau in centring {
        let tau = exact::components(tau.components());
        generators.push((project(&tau), tau));
    }
    let wraps = |j: usize| free[j] && lattice.periodic(j);
    let constant = exact::components(location.constant.components());
    let wrapped = |(change, shift): &Shift<N>| {
        let mut x = constant.clone();
        let mut shift = shift.clone();
        for j in 0..N {
            x[j] = x[j].add(&BigFraction::of(change[j]));
            if wraps(j) {
                let f = x[j].floor_quotient(1);
                x[j] = x[j].minus_multiple(&f, 1);
                shift[j] = shift[j].minus_multiple(&f, 1);
            }
        }
        (x, shift)
    };
    let least = classes(&generators, wraps)
        .iter()
        .map(wrapped)
        .min_by(|a, b| cmp_from_back(&a.0, &b.0))
        .expect("the classes hold the zero translation");
    Ok((
        Vector::new(exact::to_rationals(&least.0, OPERATION)?),
        least.1,
    ))
}

/// The lattice translations t of one operation (W, w + t) of each class with one location modulo
/// the lattice: one t per coset of the lattice L modulo (I − W)L + (L ∩ ker(I − W)), in the
/// periodic coordinates the box of the diagonal of the Hermite normal form of that sublattice.
pub(crate) fn representatives<const N: usize>(
    w: &Matrix<i64, N>,
    lattice: &TranslationLattice<N>,
) -> Vec<[i64; N]> {
    let periodic: Vec<usize> = (0..N).filter(|&j| lattice.periodic(j)).collect();
    let r = periodic.len();
    if r == 0 {
        return vec![[0; N]];
    }
    let rows = w.rows();
    for &j in &periodic {
        assert!(
            (0..N).all(|i| lattice.periodic(i) || rows[i][j] == 0),
            "an operation of a group of the catalogue keeps its lattice"
        );
    }
    // (I − W)e_j in the periodic coordinates.
    let images: Vec<Vec<i64>> = periodic
        .iter()
        .map(|&j| {
            periodic
                .iter()
                .map(|&i| i64::from(i == j) - rows[i][j])
                .collect()
        })
        .collect();
    // L ∩ ker(I − W): the integer combinations of the images that vanish.
    let kernel = relations(&images, r).expect(DATA);
    let generators: Vec<Vec<i64>> = images.iter().cloned().chain(kernel).collect();
    let form = hermite(&generators, r).expect(DATA);
    assert_eq!(
        form.pivots,
        (0..r).collect::<Vec<_>>(),
        "the classes of the operations of a coset are finitely many"
    );
    let mut out = vec![[0; N]];
    for (i, &j) in periodic.iter().enumerate() {
        out = out
            .into_iter()
            .flat_map(|t| {
                (0..form.basis[i][i]).map(move |k| {
                    let mut t = t;
                    t[j] = k;
                    t
                })
            })
            .collect();
    }
    out
}

/// The operation (W, w + t).
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where the translation does not fit.
pub(crate) fn shifted<const N: usize>(op: &AffineOp<N>, t: &[i64; N]) -> Result<AffineOp<N>> {
    let t = Vector::new(*t).to_rational()?;
    AffineOp::new(
        *op.linear_part(),
        op.translation_part().checked_add(&t)?,
        NonMagnetic,
    )
}

/// A fixed set with all its lattice translates: a flat of points, written as its least translate
/// modulo the lattice ([`least_translate`]), so that two are equal exactly when they are
/// translates of each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FixedSet<const N: usize> {
    location: Coordinates<N>,
}

impl<const N: usize> FixedSet<N> {
    /// The flat of a location with all its lattice translates.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where its least translate does not fit.
    pub(crate) fn new(location: &Coordinates<N>, lattice: &TranslationLattice<N>) -> Result<Self> {
        let (constant, _) = least_translate(location, lattice, &[])?;
        Ok(Self {
            location: Coordinates {
                linear: location.linear,
                constant,
            },
        })
    }

    /// A point with all its lattice translates.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new).
    pub(crate) fn point(x: &Vector<Rational, N>, lattice: &TranslationLattice<N>) -> Result<Self> {
        Self::new(
            &Coordinates {
                linear: Matrix::zero(),
                constant: *x,
            },
            lattice,
        )
    }

    /// The constant of the least translate, a point of the set.
    pub(crate) fn constant(&self) -> Vector<Rational, N> {
        self.location.constant
    }

    /// The directions, the non-zero columns of the location.
    pub(crate) fn directions(&self) -> Vec<[i64; N]> {
        directions(&self.location)
    }

    /// The image under an operation, with all its lattice translates.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where the image does not fit.
    pub(crate) fn image(&self, op: &AffineOp<N>, lattice: &TranslationLattice<N>) -> Result<Self> {
        let point = image(
            op,
            &exact::components(self.location.constant.components()),
            lattice,
        );
        let along = self
            .directions()
            .iter()
            .map(|d| {
                op.linear_part()
                    .checked_apply(&Vector::new(*d))
                    .map(|v| *v.components())
            })
            .collect::<Result<Vec<_>>>()?;
        Self::new(&flat(&point, &along, OPERATION)?, lattice)
    }

    /// Whether the operation, with some lattice translation, fixes every point of the set: it
    /// keeps each direction and fixes a point modulo the lattice.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`](crate::Error::Overflow) where the lattice translation does not fit.
    pub(crate) fn is_fixed_by(
        &self,
        op: &AffineOp<N>,
        lattice: &TranslationLattice<N>,
    ) -> Result<bool> {
        for d in self.directions() {
            let d = Vector::new(d);
            if op.linear_part().checked_apply(&d)? != d {
                return Ok(false);
            }
        }
        let x = exact::components(self.location.constant.components());
        Ok(fixing(op, &x, lattice)?.is_some())
    }
}

/// The fixed sets of the operations (W, w + t) of a group, t in the lattice and W ≠ I, each once
/// modulo the lattice, in the order of the operations: of a rotation, a reflection and the
/// inversion their location, of a screw rotation or a glide reflection whose intrinsic
/// translation is a lattice vector the location too, of a rotoinversion its inversion point.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a fixed set does not fit.
pub(crate) fn fixed_sets<const N: usize>(
    ops: &[AffineOp<N>],
    lattice: &TranslationLattice<N>,
) -> Result<Vec<FixedSet<N>>> {
    let mut found: Vec<FixedSet<N>> = Vec::new();
    for (_, d) in coset_descriptions(ops, lattice)? {
        let location = match d.kind {
            AffineOperationKind::Rotoinversion => Coordinates {
                linear: Matrix::zero(),
                constant: d.inversion_point.expect("a rotoinversion has its point"),
            },
            AffineOperationKind::ScrewRotation | AffineOperationKind::GlideReflection => {
                let g = d
                    .intrinsic_translation
                    .expect("a screw or glide has its translation");
                if !lattice.contains(&g)? {
                    continue;
                }
                d.location
                    .expect("an operation other than 1 has a location")
            }
            _ => d
                .location
                .expect("an operation other than 1 has a location"),
        };
        let set = FixedSet::new(&location, lattice)?;
        if !found.contains(&set) {
            found.push(set);
        }
    }
    Ok(found)
}

/// The descriptions of the operations (W, w + t) other than translations, one t of each class of
/// [`representatives`] for each operation, with the index of the operation: one location of
/// each class modulo the lattice.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a description does not fit.
pub(crate) fn coset_descriptions<const N: usize>(
    ops: &[AffineOp<N>],
    lattice: &TranslationLattice<N>,
) -> Result<Vec<(usize, AffineOperationDescription<N>)>> {
    let mut out = Vec::new();
    for (i, op) in ops.iter().enumerate() {
        if *op.linear_part() == Matrix::identity() {
            continue;
        }
        for t in representatives(op.linear_part(), lattice) {
            out.push((i, shifted(op, &t)?.describe()?));
        }
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests;
