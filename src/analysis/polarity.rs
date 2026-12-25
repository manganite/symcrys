//! The polar axes and the nonpolar directions of a point group: a direction is nonpolar where an
//! operation reverses it.
//!
//! The directions an operation W reverses are the solutions of (W + 1)·d = 0: the plane normal to a
//! twofold axis, the normal of a mirror plane, the axis of a rotoinversion −4 or −6, and every
//! direction for the inversion, in the plane for the twofold rotation. They belong to the
//! symmetry direction along which the operation has its axis or normal, and are listed in the order
//! of the symmetry directions of the setting (ITA 2016 Table 2.1.3.1, p. 151), as ITA 2016 Table
//! 3.2.2.2 (p. 739) lists them. The table itself is read by the tests only.

use super::descriptions::OperationDescription;
use super::elements::fixed::in_columns;
use crate::basis::{SymbolicDirection, Uvw};
use crate::catalogue::{PointGroupKey, Setting};
use crate::math::Matrix;
use crate::math::exact::{integer_nullspace, integer_primitive_echelon};

/// The operation of an error of the linear algebra here, which no setting of the catalogue has.
const OPERATION: &str = "nonpolar directions";

/// Directions that one operation reverses, by independent vectors in reduced echelon form with the
/// columns of their first components.
#[derive(Clone, PartialEq, Eq)]
struct Reversed<const N: usize> {
    vectors: Vec<[i64; N]>,
    firsts: Vec<usize>,
}

impl<const N: usize> Reversed<N> {
    /// The span of vectors.
    fn span(vectors: &[[i64; N]]) -> Self {
        let (vectors, firsts) = integer_primitive_echelon(vectors, OPERATION).expect(SMALL);
        Self { vectors, firsts }
    }

    /// The directions that the operation with the matrix `w` reverses, (W + 1)·d = 0.
    fn by(w: &Matrix<i64, N>) -> Self {
        let mut rows = *w.rows();
        for (i, row) in rows.iter_mut().enumerate() {
            row[i] += 1;
        }
        Self::span(&integer_nullspace(&rows, OPERATION).expect(SMALL))
    }

    /// Whether every direction of `other` is one of these.
    fn holds(&self, other: &Self) -> bool {
        let both: Vec<[i64; N]> = self.vectors.iter().chain(&other.vectors).copied().collect();
        Self::span(&both) == *self
    }

    /// The images of the directions under an operation.
    fn image(&self, w: &Matrix<i64, N>) -> Self {
        let image = |d: &[i64; N]| {
            let row = |r: &[i64; N]| r.iter().zip(d).map(|(a, b)| a * b).sum();
            w.rows().map(|r| row(&r))
        };
        Self::span(&self.vectors.iter().map(image).collect::<Vec<_>>())
    }
}

/// Why the linear algebra here does not fail: its numbers are those of the matrices of a point
/// group in a conventional basis and of its symmetry directions.
const SMALL: &str = "the operations of the catalogue have small entries";

/// The sets of nonpolar directions of a point group, equivalent ones together: `operations` its
/// matrices with their descriptions, `directions` its symmetry directions in their order.
///
/// A set that lies in another is left out. The sets that belong to one symmetry direction stand
/// with the smaller dimension first, as print writes `[001]; [uv0]` of `-4`. A single direction is
/// written as the symmetry direction, others with a letter for each column of their echelon form.
fn nonpolar<const N: usize>(
    operations: &[(Matrix<i64, N>, OperationDescription<N>)],
    directions: &[Uvw<N>],
) -> Vec<Vec<SymbolicDirection<N>>> {
    // Each set with the place of its symmetry direction, one without an axis or normal first.
    let mut sets: Vec<(usize, Reversed<N>)> = operations
        .iter()
        .map(|(w, description)| {
            let place = description.axis.map_or(0, |axis| {
                let along = |d: &Uvw<N>| axis == *d || axis.0.map(|x| -x) == d.0;
                let place = directions.iter().position(along);
                1 + place.expect("every axis and normal is along a symmetry direction")
            });
            (place, Reversed::by(w))
        })
        .filter(|(_, set)| !set.vectors.is_empty())
        .collect();
    sets.sort_by_key(|(place, set)| (*place, set.vectors.len()));
    let mut largest: Vec<(usize, Reversed<N>)> = Vec::new();
    for (place, set) in &sets {
        let in_a_larger = sets
            .iter()
            .any(|(_, other)| other != set && other.holds(set));
        if !in_a_larger && !largest.iter().any(|(_, other)| other == set) {
            largest.push((*place, set.clone()));
        }
    }
    let written = |place: usize, set: &Reversed<N>| -> SymbolicDirection<N> {
        match (&set.vectors[..], place.checked_sub(1)) {
            // Where one direction is every direction, on a line, it is written with its letter.
            ([_], Some(i)) if set.vectors.len() < N => {
                SymbolicDirection::from_single(directions[i])
            }
            _ => SymbolicDirection::from_linear(in_columns((
                set.vectors.clone(),
                set.firsts.clone(),
            ))),
        }
    };
    let mut classes: Vec<(Reversed<N>, Vec<SymbolicDirection<N>>)> = Vec::new();
    for (place, set) in largest {
        let of = classes
            .iter_mut()
            .find(|(first, _)| operations.iter().any(|(w, _)| first.image(w) == set));
        let set_written = written(place, &set);
        match of {
            Some((_, class)) => class.push(set_written),
            None => classes.push((set, vec![set_written])),
        }
    }
    classes.into_iter().map(|(_, class)| class).collect()
}

pub(crate) mod family {
    use super::{SymbolicDirection, Uvw, nonpolar};
    use crate::analysis::descriptions::family::Described;
    use crate::analysis::{DirectionElements, OperationKind};
    use crate::catalogue::{PointGroupKey, Setting};
    use crate::math::Matrix;
    use crate::op::{PointOp, TimeReversal};

    /// The families of point groups of N dimensions that tell their polar and nonpolar directions:
    /// the crystal classes, the magnetic point groups, the plane point groups and the point groups
    /// of one dimension.
    pub trait Polarity<const N: usize>: PointGroupKey {
        /// The sets of nonpolar directions of a setting, equivalent ones together.
        fn nonpolar_directions_of(setting: Setting<Self>) -> Vec<Vec<SymbolicDirection<N>>>;

        /// The polar axes of a setting.
        fn polar_axes_of(setting: Setting<Self>) -> Vec<Uvw<N>>;
    }

    /// The symmetry directions of a setting in their order.
    fn symmetry_directions<K: Described<N>, const N: usize>(setting: Setting<K>) -> Vec<Uvw<N>> {
        let positions = K::symbol_positions_of(setting).iter();
        positions
            .flat_map(|p| p.directions.iter().map(DirectionElements::direction))
            .collect()
    }

    impl<K, const N: usize, T> Polarity<N> for K
    where
        K: Described<N> + PointGroupKey<Operation = PointOp<N, T>>,
        T: TimeReversal,
    {
        fn nonpolar_directions_of(setting: Setting<Self>) -> Vec<Vec<SymbolicDirection<N>>> {
            let descriptions = K::descriptions_of(setting).iter().copied();
            let matrices = setting.operations().iter();
            let operations: Vec<(Matrix<i64, N>, _)> = matrices
                .map(|op| *op.linear_part())
                .zip(descriptions)
                .collect();
            nonpolar(&operations, &symmetry_directions(setting))
        }

        fn polar_axes_of(setting: Setting<Self>) -> Vec<Uvw<N>> {
            let nonpolar = Self::nonpolar_directions_of(setting).concat();
            let axes: Vec<Uvw<N>> = K::descriptions_of(setting)
                .iter()
                .filter(|o| o.kind == OperationKind::Rotation)
                .filter_map(|o| o.axis)
                .collect();
            let is_axis = |d: &Uvw<N>| axes.iter().any(|a| a == d || a.0.map(|x| -x) == d.0);
            let is_polar = |d: &Uvw<N>| {
                !nonpolar
                    .iter()
                    .any(|set| set.contains(*d).expect(super::SMALL))
            };
            symmetry_directions(setting)
                .into_iter()
                .filter(|d| is_axis(d) && is_polar(d))
                .collect()
        }
    }
}

impl<K: PointGroupKey> Setting<K> {
    /// The polar axes of a point group in this setting: the axes of its rotations whose two senses
    /// are not equivalent.
    ///
    /// They are equivalent to each other, each given in the sense that an operation carries the
    /// first one onto, as `[100]`, `[010]` and `[-1-10]` of `321`. A direction can be polar without
    /// being an axis: every direction is that is not among the
    /// [`nonpolar_directions`](Self::nonpolar_directions), so that the classes `1` and `m` have
    /// polar directions but no polar axis. In the plane a rotation has a point and no axis, so that
    /// the list is empty.
    ///
    /// A magnetic point group has the polar axes of its crystal class: the two senses are compared
    /// as directions, which time reversal leaves as they are.
    ///
    /// ```
    /// use symcrys::Uvw;
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let axes = |class: CrystalClass| class.standard_setting().polar_axes();
    /// assert_eq!(axes(CrystalClass::_32), [Uvw([1, 0, 0]), Uvw([0, 1, 0]), Uvw([-1, -1, 0])]);
    /// assert_eq!(axes(CrystalClass::Mm2), [Uvw([0, 0, 1])]);
    /// assert!(axes(CrystalClass::_222).is_empty());
    /// ```
    #[must_use]
    pub fn polar_axes<const N: usize>(self) -> Vec<Uvw<N>>
    where
        K: family::Polarity<N>,
    {
        K::polar_axes_of(self)
    }

    /// The nonpolar directions of a point group in this setting: those that an operation carries
    /// onto their opposites, as sets with free letters, equivalent sets together.
    ///
    /// A set is a plane of directions such as `[u,v,0]`, those normal to a rotation axis of even
    /// order, or one direction, the normal of a mirror plane or the axis of a rotoinversion that
    /// lies in no such plane. Every other direction is polar. Where the group holds the inversion
    /// every direction is nonpolar, `[u,v,w]`, as in the plane where it holds a rotation of even
    /// order, `[u,v]`; and there is no set where every direction is polar. The sets are in the
    /// order of the symmetry directions to which they belong.
    ///
    /// A magnetic point group has the nonpolar directions of its crystal class: a direction is
    /// compared with its opposite as a direction, which time reversal leaves as it is.
    ///
    /// ```
    /// use symcrys::Uvw;
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let quartz = CrystalClass::_32.standard_setting().nonpolar_directions();
    /// let written: Vec<String> = quartz[0].iter().map(ToString::to_string).collect();
    /// assert_eq!(written, ["[u,2u,w]", "[2u,u,w]", "[u,-u,w]"]);
    /// assert!(quartz[0][0].contains(Uvw([1, 2, 0]))?);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    // As ITA 2016 Table 3.2.2.2 (p. 739) lists them, but for two things: equivalent sets are
    // together, where print parts the planes normal to [1-10] and to [110] of 432; and a set is
    // written with each letter positive in its first index, [2u,u,w] for the printed [-2u-uw].
    #[must_use]
    pub fn nonpolar_directions<const N: usize>(self) -> Vec<Vec<SymbolicDirection<N>>>
    where
        K: family::Polarity<N>,
    {
        K::nonpolar_directions_of(self)
    }
}
