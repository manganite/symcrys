//! The point group and the space group of a caller's operations in every dimension
//! (`docs/conventions.md`, "Point group of a list of operations"): the point group from the
//! signatures of the linear parts; the space group, the group of the catalogue with the lattice
//! of full rank, as the group of the point group whose operations a change of coordinates
//! carries onto them, with the change.

use crate::catalogue::affine_group::family::SpaceGroups;
use crate::catalogue::point_group::family::PointGroups;
use crate::catalogue::point_group::{signature, with_signature};
use crate::catalogue::sealed::Operations;
use crate::catalogue::{AffineGroupKey, CatalogueKey, PointGroupKey, Setting};
use crate::error::{ConventionalDefect, Error, Result};
use crate::group::AffineGroup;
use crate::lattice::CoordinateChange;
use crate::math::exact::{self, BigFraction};
use crate::math::normal_form::{self, hermite};
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp};

/// A group of the catalogue identified from a caller's operations in the basis of a lattice, with
/// the change of coordinates that carries the default setting onto them. `N` is the dimension.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "K: serde::Serialize, Setting<K>: serde::Serialize"))
)]
#[must_use]
pub struct AffineIdentified<K: AffineGroupKey, const N: usize> {
    key: K,
    setting: Option<Setting<K>>,
    change: CoordinateChange<N>,
    correspondence: Box<[usize]>,
}

impl<K: AffineGroupKey, const N: usize> AffineIdentified<K, N> {
    /// The group.
    #[must_use]
    pub fn key(&self) -> K {
        self.key
    }

    /// The setting whose operations the group's are modulo the lattice; none for the group with
    /// another origin or in another orientation.
    #[must_use]
    pub fn setting(&self) -> Option<Setting<K>> {
        self.setting
    }

    /// A change of coordinates (P, p) that carries the default setting onto the caller's
    /// operations: each element of the group is, modulo the lattice, an operation of the default
    /// setting changed by it ([`AffineOp::transformed`]). It is unique only up to an element of
    /// the affine normaliser of the group; the one given is fixed by a rule stated where it is
    /// computed.
    pub fn change(&self) -> &CoordinateChange<N> {
        &self.change
    }

    /// For each element of the group, in the order of
    /// [`reduced_operations`](AffineGroup::reduced_operations), the 0-based index of the
    /// operation of the default setting that [`change`](Self::change) carries onto it.
    #[must_use]
    pub fn correspondence(&self) -> &[usize] {
        &self.correspondence
    }
}

/// A point group of the catalogue identified from the linear parts of a caller's operations in the
/// basis of a lattice, the operations of its [`PointGroupMap`](crate::PointGroupMap): the key, and
/// the setting whose matrices they are, with the correspondence of the operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "K: serde::Serialize, Setting<K>: serde::Serialize"))
)]
#[must_use]
pub struct LinearIdentified<K: PointGroupKey> {
    key: K,
    setting: Option<(Setting<K>, Box<[usize]>)>,
}

impl<K: PointGroupKey> LinearIdentified<K> {
    /// The group.
    #[must_use]
    pub fn key(&self) -> K {
        self.key
    }

    /// The setting whose matrices the linear parts are; none for linear parts that are those of
    /// the group in another basis of the lattice (a mirror along a diagonal of the cell).
    #[must_use]
    pub fn setting(&self) -> Option<Setting<K>> {
        self.setting.as_ref().map(|(s, _)| *s)
    }

    /// Where there is a [`setting`](Self::setting): for each operation of the point group, in the
    /// order of the operations of [`point_group_map`](AffineGroup::point_group_map), the 0-based
    /// index of the operation of the setting with its matrix. The element g of the group has the
    /// operation `correspondence[map.correspondence()[g]]` of the setting.
    #[must_use]
    pub fn correspondence(&self) -> Option<&[usize]> {
        self.setting.as_ref().map(|(_, c)| &c[..])
    }
}

const OPERATION: &str = "space group of a caller's operations";

/// The operations of a group of the catalogue have small entries, and so have the changes of
/// basis that are tried.
const DATA: &str = "the catalogue and the changes of basis tried hold small exact values";

impl<const N: usize> AffineGroup<N>
where
    NonMagnetic: PointGroups<N>,
{
    /// The point group of the catalogue of the linear parts, the operations of the
    /// [`point_group_map`](Self::point_group_map) (`docs/conventions.md`, "Point group of a list
    /// of operations"): a point group of one dimension, a plane point group or a crystal class,
    /// named by how often each combination of determinant and trace occurs, with the setting
    /// whose matrices the linear parts are, in any basis of the lattice. Every finite group of
    /// integer matrices of one, two or three dimensions is one of these.
    ///
    /// ```
    /// use symcrys_next::crystal_classes::CrystalClass;
    /// use symcrys_next::{AffineGroup, AffineOp, Matrix, NonMagnetic, Vector};
    ///
    /// // A twofold rotation about c and a reflection across the plane normal to a.
    /// let ops = [[[-1, 0, 0], [0, -1, 0], [0, 0, 1]], [[-1, 0, 0], [0, 1, 0], [0, 0, 1]]]
    ///     .map(|w| AffineOp::new(Matrix::new(w), Vector::zero(), NonMagnetic))
    ///     .into_iter()
    ///     .collect::<Result<Vec<_>, _>>()?;
    /// let found = AffineGroup::new(&ops)?.point_group();
    /// assert_eq!(found.key(), CrystalClass::Mm2);
    /// assert_eq!(found.setting(), Some(CrystalClass::Mm2.default_setting()));
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Where the linear parts are no group of the family, or the setting found lacks one of them,
    /// a fault of the crate.
    pub fn point_group(&self) -> LinearIdentified<<NonMagnetic as PointGroups<N>>::Key> {
        let linear = self.point_group_map().operations();
        let key: <NonMagnetic as PointGroups<N>>::Key =
            with_signature(&signature(linear.iter().copied()))
                .expect("every finite group of integer matrices is a point group of its family");
        let setting = Operations::settings_of(key).iter().find_map(|&s| {
            let matrices: Vec<&Matrix<i64, N>> =
                s.operations().iter().map(PointOp::linear_part).collect();
            let same = matrices.len() == linear.len()
                && linear.iter().all(|w| matrices.contains(&w.linear_part()));
            same.then(|| {
                let correspondence = linear
                    .iter()
                    .map(|w| {
                        matrices
                            .iter()
                            .position(|m| *m == w.linear_part())
                            .expect("the setting holds every linear part")
                    })
                    .collect();
                (s, correspondence)
            })
        });
        LinearIdentified { key, setting }
    }
}

impl<const N: usize> AffineGroup<N>
where
    NonMagnetic: SpaceGroups<N>,
{
    /// The space group of the operations, the group of the catalogue with the lattice ℤᴺ: a line
    /// group in one dimension, a plane group in two (`docs/conventions.md`, "Point group of a
    /// list of operations"). It is the group of the point group of the operations
    /// ([`point_group`](Self::point_group)) whose default setting a change of coordinates (P, p)
    /// carries onto them: P the identity, or else the first matrix of determinant 1 with entries
    /// from {−1, 0, 1}, in reading order (−1 < 0 < 1), that carries one; p the least origin in
    /// [0, 1)ᴺ, by its coordinates in order, of those that P admits. So operations in a
    /// conventional cell of their lattice are found, and those in another basis that such a P
    /// reaches; the change is the identity exactly where there is a setting. In the plane the
    /// axes of a rectangular group exchanged are found by the quarter turn (a′, b′) = (b, −a).
    ///
    /// ```
    /// use symcrys_next::plane_groups::PlaneGroup;
    /// use symcrys_next::{AffineGroup, CoordinateChange, Matrix, Rational, Vector};
    ///
    /// // p2mg with its origin moved to (3/4, 0), on a mirror line.
    /// let shift = Vector::new([Rational::new(3, 4)?, Rational::ZERO]);
    /// let change = CoordinateChange::new(Matrix::identity(), shift)?;
    /// let ops = PlaneGroup::P2mg
    ///     .default_setting()
    ///     .operations()
    ///     .iter()
    ///     .map(|op| op.transformed(&change))
    ///     .collect::<Result<Vec<_>, _>>()?;
    /// let found = AffineGroup::new(&ops)?.space_group()?;
    /// assert_eq!(found.key(), PlaneGroup::P2mg);
    /// assert_eq!(found.setting(), None);
    /// // The translation (1/2, 0) maps p2mg onto itself, so the least origin is (1/4, 0).
    /// let least = Vector::new([Rational::new(1, 4)?, Rational::ZERO]);
    /// assert_eq!(found.change().origin_shift(), &least);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotConventional`] for operations in no conventional cell: linear parts that no
    /// such change carries from a group of the point group ([`ConventionalDefect::LinearParts`]),
    /// or a translation besides ℤᴺ that is no centring translation of such a group
    /// ([`ConventionalDefect::Translation`]); [`Error::Overflow`] where a value of the change
    /// does not fit. Every value on the way is exact.
    ///
    /// # Panics
    ///
    /// Where linear parts and translations are those of a group of the point group but no origin
    /// carries one onto the operations, a fault of the crate: every group of the family given in
    /// a conventional cell is a group of the catalogue with another origin, or in another
    /// orientation of that cell.
    pub fn space_group(&self) -> Result<AffineIdentified<<NonMagnetic as SpaceGroups<N>>::Key, N>> {
        let point = self.point_group().key();
        let linear: Vec<Matrix<i64, N>> = self
            .point_group_map()
            .operations()
            .iter()
            .map(|op| *op.linear_part())
            .collect();
        let pure: Vec<usize> = (0..self.reduced_operations().len())
            .filter(|&i| {
                let e = &self.reduced_operations()[i];
                *e.linear_part() == Matrix::identity() && *e.translation_part() != Vector::zero()
            })
            .collect();
        let changes = changes_of_basis::<N>();
        // The translations that some admitted change carries onto a centring translation.
        let mut centring = vec![false; pure.len()];
        let mut admitted = false;
        let mut lattice = false;
        for &key in <<NonMagnetic as SpaceGroups<N>>::Key as CatalogueKey>::ALL {
            let setting = Operations::settings_of(key)[0];
            if setting.point_group().key() != point {
                continue;
            }
            let own: Vec<Matrix<i64, N>> = setting
                .point_group_map()
                .operations()
                .iter()
                .map(|op| *op.linear_part())
                .collect();
            for turn in &changes {
                if !carries_linear_parts(&own, turn, &linear) {
                    continue;
                }
                admitted = true;
                let carried = self.centring_carried(setting.centring(), turn, &pure)?;
                for (c, k) in centring.iter_mut().zip(&carried) {
                    *c |= *k;
                }
                if carried.len() != setting.centring().len() || carried.iter().any(|k| !k) {
                    continue;
                }
                lattice = true;
                if let Some((change, correspondence)) =
                    self.carried(setting.operations(), setting.generators(), turn)?
                {
                    let identity = change == CoordinateChange::identity();
                    return Ok(AffineIdentified {
                        key,
                        setting: identity.then_some(setting),
                        change,
                        correspondence,
                    });
                }
            }
        }
        if !admitted {
            return Err(Error::NotConventional(ConventionalDefect::LinearParts));
        }
        if !lattice {
            let at = centring.iter().position(|c| !c).unwrap_or(0);
            let index = *pure.get(at).expect(
                "a group of each point group has no centring, so that one without translations \
                 has its lattice",
            );
            return Err(Error::NotConventional(ConventionalDefect::Translation {
                index,
            }));
        }
        panic!(
            "every group of the family in a conventional cell is a group of the catalogue with \
             another origin or in another orientation of the cell"
        );
    }
}

/// The change of coordinates onto a group, for every dimension.
impl<const N: usize> AffineGroup<N> {
    /// For each translation of the elements `pure`, whether the change of basis P carries it onto
    /// one of the centring translations of a setting: P·t modulo ℤᴺ among them.
    fn centring_carried(
        &self,
        centring: &[Vector<Rational, N>],
        turn: &Matrix<i64, N>,
        pure: &[usize],
    ) -> Result<Vec<bool>> {
        let p = turn.to_rational().expect(DATA);
        pure.iter()
            .map(|&i| {
                let t = p.checked_apply(self.reduced_operations()[i].translation_part())?;
                Ok(centring.contains(&t.fract()))
            })
            .collect()
    }

    /// The change (P, p), P = `turn`, with the least origin p of those that carry the operations
    /// of a setting onto the group, with the correspondence; none where P admits no origin. The
    /// setting has the operations `operations`, generated by `generators`; its linear parts and
    /// centring translations are carried onto the group's by P.
    ///
    /// An operation (W, w) of the setting is carried onto an element (P⁻¹WP, w′) where
    /// w + (W − I)p ≡ P·w′ modulo the lattice L of the setting, ℤᴺ with its centring
    /// translations. So the origins are the solutions of (W − I)p ≡ P·w′ − w modulo L for the
    /// generators (W, w), one element (P⁻¹WP, w′) of the group for each: with the coordinates
    /// C·x of a vector in a basis of L, an integer system M·p ≡ d modulo ℤᴷ. Its solutions are
    /// the flats along V, the vectors that every W fixes, through finitely many points modulo
    /// ℤᴺ. Each flat meets the points whose coordinates at the pivots of the reduced echelon
    /// basis of V are 0, which the least origin is one of: N − dim V independent rows A of the
    /// system with those coordinates give the candidates A·p = `d_A` + z, one z of each coset of
    /// the lattice of the columns of A, in the box of the diagonal of its Hermite normal form.
    /// Each is reduced to the least of its translates by the vectors of ℤᴺ moved along V onto
    /// those points, and the candidates are checked from the least on.
    fn carried(
        &self,
        operations: &[AffineOp<N>],
        generators: &[AffineOp<N>],
        turn: &Matrix<i64, N>,
    ) -> Result<Option<(CoordinateChange<N>, Box<[usize]>)>> {
        let q = turn.unimodular_inverse().expect(DATA);
        let centring: Vec<Vector<Rational, N>> = operations
            .iter()
            .filter(|op| {
                *op.linear_part() == Matrix::identity() && *op.translation_part() != Vector::zero()
            })
            .map(|op| *op.translation_part())
            .collect();
        let coordinates = lattice_coordinates(&centring);
        let int = |n: i64| BigFraction::of(Rational::integer(n).expect(DATA));
        let p_rows = turn.rows().map(|r| r.map(int));
        // The system M·p ≡ d modulo ℤᴷ, one block of rows C·(W − I) for each generator.
        let mut rows: Vec<[i64; N]> = Vec::new();
        let mut constants: Vec<BigFraction> = Vec::new();
        let mut kernel: Vec<[i64; N]> = Vec::new();
        for op in generators {
            let w = op.linear_part();
            if *w == Matrix::identity() {
                continue;
            }
            let image = q
                .checked_mul(w)
                .and_then(|m| m.checked_mul(turn))
                .expect(DATA);
            let element = self
                .reduced_operations()
                .iter()
                .find(|e| *e.linear_part() == image)
                .expect("P carries the linear parts of the setting onto the group's");
            // P·w′ − w.
            let moved = exact::image(
                &p_rows,
                &exact::components(element.translation_part().components()),
            );
            let target: [BigFraction; N] =
                std::array::from_fn(|i| moved[i].sub(&BigFraction::of(op.translation_part()[i])));
            let minus: [[i64; N]; N] = std::array::from_fn(|i| {
                std::array::from_fn(|j| w.rows()[i][j] - i64::from(i == j))
            });
            kernel.extend(minus);
            let block = coordinates.checked_mul(&Matrix::new(minus)).expect(DATA);
            let c_rows = coordinates.rows().map(|r| r.map(int));
            constants.extend(exact::image(&c_rows, &target));
            rows.extend(*block.rows());
        }
        let candidates = candidates(&rows, &constants, &kernel);
        for p in candidates {
            if let Some(correspondence) = self.correspondence_under(operations, turn, &q, &p)? {
                let mut shift = [Rational::ZERO; N];
                for (s, x) in shift.iter_mut().zip(&p) {
                    *s = x.to_rational(OPERATION)?;
                }
                let basis = turn.to_rational().expect(DATA);
                let change = CoordinateChange::new(basis, Vector::new(shift))?;
                return Ok(Some((change, correspondence)));
            }
        }
        Ok(None)
    }

    /// For each element, the index of the operation (W, w) of `ops` that the change (P, p) carries
    /// onto it modulo ℤᴺ: (P⁻¹WP, P⁻¹(w + (W − I)p)), computed in exact fractions; none where the
    /// changed operations are not the group. A changed translation that does not fit once reduced
    /// is no translation of an element.
    fn correspondence_under(
        &self,
        ops: &[AffineOp<N>],
        turn: &Matrix<i64, N>,
        q: &Matrix<i64, N>,
        p: &[BigFraction; N],
    ) -> Result<Option<Box<[usize]>>> {
        let group = self.group();
        if ops.len() != group.order() {
            return Ok(None);
        }
        let int = |n: i64| BigFraction::of(Rational::integer(n).expect(DATA));
        let q_rows = q.rows().map(|r| r.map(int));
        let mut correspondence = vec![usize::MAX; group.order()];
        for (j, op) in ops.iter().enumerate() {
            let w = op.linear_part();
            let linear = q
                .checked_mul(w)
                .and_then(|m| m.checked_mul(turn))
                .expect(DATA);
            // w + (W − I)p.
            let wp = exact::image(&w.rows().map(|r| r.map(int)), p);
            let moved: [BigFraction; N] = std::array::from_fn(|i| {
                BigFraction::of(op.translation_part()[i])
                    .add(&wp[i])
                    .sub(&p[i])
            });
            let changed = exact::image(&q_rows, &moved).map(|c| c.fract());
            let mut translation = [Rational::ZERO; N];
            for (t, c) in translation.iter_mut().zip(&changed) {
                let Ok(r) = c.to_rational(OPERATION) else {
                    return Ok(None);
                };
                *t = r;
            }
            let element = AffineOp::new(linear, Vector::new(translation), NonMagnetic)?;
            let Some(i) = group.find(&element)? else {
                return Ok(None);
            };
            let i = usize::from(i);
            if correspondence[i] != usize::MAX {
                return Ok(None);
            }
            correspondence[i] = j;
        }
        Ok(Some(correspondence.into()))
    }
}

/// The changes of basis P that are tried, in their order: the identity, then the matrices of
/// determinant 1 with entries from {−1, 0, 1} in reading order, −1 < 0 < 1.
fn changes_of_basis<const N: usize>() -> Vec<Matrix<i64, N>> {
    let mut changes = vec![Matrix::identity()];
    let count = 3_usize.pow(u32::try_from(N * N).expect(DATA));
    for k in 0..count {
        // The entries in reading order, the first the most significant digit in base 3.
        let mut digits = k;
        let mut entries = [[0_i64; N]; N];
        for index in (0..N * N).rev() {
            entries[index / N][index % N] = i64::try_from(digits % 3).expect(DATA) - 1;
            digits /= 3;
        }
        let m = Matrix::new(entries);
        if m.det() == Ok(1) && m != Matrix::identity() {
            changes.push(m);
        }
    }
    changes
}

/// Whether P⁻¹WP for the linear parts W of a setting, `own`, are the linear parts of the group.
fn carries_linear_parts<const N: usize>(
    own: &[Matrix<i64, N>],
    turn: &Matrix<i64, N>,
    linear: &[Matrix<i64, N>],
) -> bool {
    let q = turn.unimodular_inverse().expect(DATA);
    own.len() == linear.len()
        && own.iter().all(|w| {
            let image = q
                .checked_mul(w)
                .and_then(|m| m.checked_mul(turn))
                .expect(DATA);
            linear.contains(&image)
        })
}

/// The integer matrix C that gives the coordinates C·x of a vector x in a basis of the lattice
/// ℤᴺ with the `centring` translations: x lies in the lattice exactly where C·x is an integer
/// vector. With the rows of the basis B, C = (Bᵀ)⁻¹, an integer matrix since the lattice holds
/// ℤᴺ.
fn lattice_coordinates<const N: usize>(centring: &[Vector<Rational, N>]) -> Matrix<i64, N> {
    if centring.is_empty() {
        return Matrix::identity();
    }
    let m = centring
        .iter()
        .flat_map(|t| t.components().iter().map(|c| c.denom()))
        .fold(1, |l, d| crate::math::integer::lcm_i64(l, d).expect(DATA));
    let generators: Vec<Vec<i64>> = (0..N)
        .map(|i| (0..N).map(|j| if i == j { m } else { 0 }).collect())
        .chain(centring.iter().map(|t| {
            t.components()
                .iter()
                .map(|c| c.numer() * (m / c.denom()))
                .collect()
        }))
        .collect();
    let form = hermite(&generators, N).expect(DATA);
    let basis: [[Rational; N]; N] = std::array::from_fn(|i| {
        std::array::from_fn(|j| Rational::new(form.basis[i][j], m).expect(DATA))
    });
    Matrix::new(basis)
        .transpose()
        .inverse()
        .expect(DATA)
        .to_integer()
        .expect("the lattice holds ℤᴺ, so that the coordinates in its basis are integers")
}

/// The candidate origins of the system `rows`·p ≡ `constants` modulo ℤᴷ, whose solutions are
/// flats along the vectors that the matrices `kernel` (the W − I of the generators) send to 0:
/// one point of each flat modulo ℤᴺ, with its coordinates at the pivots of the reduced echelon
/// basis of the flats 0, each the least of its translates, sorted from the least on by their
/// coordinates in order, without repetitions (see [`AffineGroup::carried`]).
fn candidates<const N: usize>(
    rows: &[[i64; N]],
    constants: &[BigFraction],
    kernel: &[[i64; N]],
) -> Vec<[BigFraction; N]> {
    let int = |n: i64| BigFraction::of(Rational::integer(n).expect(DATA));
    let along = normal_form::nullspace(kernel);
    let (echelon, free) = if along.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        normal_form::primitive_echelon(&along)
    };
    let solved: Vec<usize> = (0..N).filter(|c| !free.contains(c)).collect();
    // Independent rows of the system with the coordinates at the pivots of the flats left out.
    let mut chosen: Vec<usize> = Vec::new();
    let mut chosen_rows: Vec<[i64; N]> = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        if chosen.len() == solved.len() {
            break;
        }
        let mut r = *row;
        for &c in &free {
            r[c] = 0;
        }
        let mut trial = chosen_rows.clone();
        trial.push(r);
        if normal_form::primitive_echelon(&trial).0.len() == trial.len() {
            chosen.push(k);
            chosen_rows = trial;
        }
    }
    assert_eq!(
        chosen.len(),
        solved.len(),
        "the system determines the coordinates off the pivots of the flats"
    );
    // The square system: the chosen rows, and the coordinates at the pivots of the flats 0.
    let mut square = [[0_i64; N]; N];
    for (i, r) in chosen_rows.iter().enumerate() {
        square[i] = *r;
    }
    for (i, &c) in free.iter().enumerate() {
        square[chosen.len() + i][c] = 1;
    }
    let inverse = Matrix::new(square).inverse().expect(DATA);
    let inverse_rows = exact::rows(inverse.rows());
    // One z of each coset of the lattice of the columns of the chosen rows: the box of the
    // diagonal of its Hermite normal form.
    let diagonal: Vec<i64> = if solved.is_empty() {
        Vec::new()
    } else {
        let columns: Vec<Vec<i64>> = solved
            .iter()
            .map(|&j| chosen_rows.iter().map(|r| r[j]).collect())
            .collect();
        let form = hermite(&columns, solved.len()).expect(DATA);
        form.basis
            .iter()
            .zip(&form.pivots)
            .map(|(r, &p)| r[p])
            .collect()
    };
    let translates = translates_along(&echelon, &free);
    let mut found: Vec<[BigFraction; N]> = Vec::new();
    let mut z = vec![0_i64; diagonal.len()];
    loop {
        let mut rhs: [BigFraction; N] = std::array::from_fn(|_| int(0));
        for (i, &k) in chosen.iter().enumerate() {
            rhs[i] = constants[k].add(&int(z[i]));
        }
        let p = exact::image(&inverse_rows, &rhs);
        let solves = rows.iter().zip(constants).all(|(row, d)| {
            let value = (0..N).fold(int(0), |s, j| s.add(&int(row[j]).mul(&p[j])));
            value.sub(d).is_integer()
        });
        if solves {
            let least = least_translate(p, &translates);
            if !found.iter().any(|f| same(f, &least)) {
                found.push(least);
            }
        }
        // The next z in the box, the last component fastest.
        let mut i = z.len();
        loop {
            if i == 0 {
                found.sort_by(|a, b| {
                    a.iter()
                        .zip(b)
                        .map(|(x, y)| x.cmp_value(y))
                        .find(|o| o.is_ne())
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                return found;
            }
            i -= 1;
            z[i] += 1;
            if z[i] < diagonal[i] {
                break;
            }
            z[i] = 0;
        }
    }
}

/// The lattice of the translates that keep the coordinates at the pivots `free` of the reduced
/// echelon basis `echelon` of the flats 0: the vectors of ℤᴺ moved along the flats onto those
/// points, eⱼ for the other coordinates and `e_c` − v for the pivot c of a basis vector v scaled to
/// 1 there. Its Hermite normal form, scaled by the common denominator, with that denominator.
fn translates_along<const N: usize>(echelon: &[[i64; N]], free: &[usize]) -> (Vec<Vec<i64>>, i64) {
    let denominator = echelon.iter().zip(free).fold(1, |l, (row, &c)| {
        crate::math::integer::lcm_i64(l, row[c]).expect(DATA)
    });
    let mut generators: Vec<Vec<i64>> = (0..N)
        .filter(|j| !free.contains(j))
        .map(|j| {
            (0..N)
                .map(|i| if i == j { denominator } else { 0 })
                .collect()
        })
        .collect();
    for (row, &c) in echelon.iter().zip(free) {
        let scale = denominator / row[c];
        generators.push(
            (0..N)
                .map(|i| i64::from(i == c) * denominator - row[i] * scale)
                .collect(),
        );
    }
    if generators.is_empty() {
        return (Vec::new(), denominator);
    }
    (hermite(&generators, N).expect(DATA).basis, denominator)
}

/// The least of the translates of p by the lattice of [`translates_along`], its coordinates
/// compared in order: each coordinate at the pivot of a row of the Hermite normal form brought
/// into [0, pivot), from the first on.
fn least_translate<const N: usize>(
    mut p: [BigFraction; N],
    (basis, denominator): &(Vec<Vec<i64>>, i64),
) -> [BigFraction; N] {
    for row in basis {
        let pivot = row
            .iter()
            .position(|&x| x != 0)
            .expect("a row of the Hermite normal form is not zero");
        // ⌊p_c · D / h_c⌋ steps of the row h / D.
        let scaled = p[pivot].mul(&BigFraction::of(
            Rational::integer(*denominator).expect(DATA),
        ));
        let k = BigFraction::integer(&scaled.floor_quotient(row[pivot]));
        for (x, &h) in p.iter_mut().zip(row) {
            let step = BigFraction::of(Rational::new(h, *denominator).expect(DATA));
            *x = x.sub(&k.mul(&step));
        }
    }
    p.map(|x| x.lowest())
}

/// Whether two points are equal.
fn same<const N: usize>(a: &[BigFraction; N], b: &[BigFraction; N]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.cmp_value(y).is_eq())
}

#[cfg(test)]
mod tests;
