//! The Cartesian frame of the crate in every dimension (`docs/conventions.md`, "Cartesian frame"):
//! the basis B of a setting of the catalogue, its columns the basis vectors in Cartesian
//! coordinates, and its operations R = B·W·B⁻¹. Each family gives the basis of its settings
//! ([`CartesianFamily`]): x ∥ a, y ∥ b, z ∥ c, but for hexagonal axes b at 120° from a in the plane
//! of x and y, and for rhombohedral axes the obverse ones of that hexagonal cell. Computed exactly
//! in ℚ(√3) and then converted, each entry correctly rounded.

use super::operation::CartesianOp;
use super::sites::{CartesianFamily, family};
use crate::basis::{ExactMetric, LatticeBasis};
use crate::catalogue::{PointGroupKey, Setting};
use crate::math::exact::product;
use crate::math::matrix::Ring;
use crate::math::root3::{Root3, inverse};
use crate::math::{Matrix, Rational};
use crate::op::{PointOp, TimeReversal};

/// A basis of N dimensions in the Cartesian frame, exact, its columns the basis vectors.
pub(crate) type Basis<const N: usize> = [[Root3; N]; N];

/// The basis whose vectors are those of the frame: x ∥ a, y ∥ b, z ∥ c, of length 1.
pub(crate) fn orthonormal<const N: usize>() -> Basis<N> {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| if i == j { Root3::one() } else { Root3::zero() })
    })
}

/// The hexagonal basis: a along x and b at 120° from it in the plane of x and y, both of length 1,
/// the columns (1, 0) and (−1/2, √3/2) there; a further axis along its own (c ∥ z).
///
/// # Panics
///
/// Below two dimensions, which have no hexagonal axes: a fault of the caller in the crate.
pub(crate) fn hexagonal<const N: usize>() -> Basis<N> {
    const AXES: &str = "hexagonal axes are of two dimensions or more";
    let mut basis = orthonormal::<N>();
    let half = Rational::new(1, 2).expect("1/2");
    let (x, rest) = basis.split_first_mut().expect(AXES);
    *x.get_mut(1).expect(AXES) = Root3::rational(-half);
    rest.first_mut().expect(AXES)[1] = Root3::new(Rational::ZERO, half);
    basis
}

/// The basis B·P of the cell whose basis vectors are the columns of P in the cell of B.
pub(crate) fn changed<const N: usize>(basis: &Basis<N>, p: &Matrix<Rational, N>) -> Basis<N> {
    let p = p.rows().map(|row| row.map(Root3::rational));
    product(basis, &p)
}

/// The basis in floating point, each entry correctly rounded.
pub(crate) fn to_matrix<const N: usize>(basis: &Basis<N>) -> Matrix<f64, N> {
    Matrix::new(
        basis
            .each_ref()
            .map(|row| row.each_ref().map(Root3::to_f64)),
    )
}

/// The basis in floating point with its metric `G = BᵀB` and reciprocal metric G⁻¹, exact: computed
/// in ℚ(√3), where they are rational for every basis of the frame, as `BᵀB` is for the hexagonal
/// basis (1 and −1/2) and stays under a rational change of basis, `PᵀGP`.
///
/// # Panics
///
/// Where the metric is not rational, a fault of the caller in the crate.
pub(crate) fn exact_metric<const N: usize>(basis: &Basis<N>) -> ExactMetric {
    let transposed: Basis<N> =
        std::array::from_fn(|i| std::array::from_fn(|j| basis[j][i].clone()));
    let metric = product(&transposed, basis);
    let reciprocal = inverse(&metric);
    let rational = |m: &Basis<N>| {
        m.each_ref().map(|row| {
            row.each_ref().map(|x| {
                x.to_fraction()
                    .expect("the metric of a basis of the frame is rational")
            })
        })
    };
    ExactMetric::new(&to_matrix(basis), rational(&metric), rational(&reciprocal))
}

/// The operations R = B·W·B⁻¹ in the frame, in their order, each entry correctly rounded.
pub(crate) fn cartesian_operations_in<const N: usize, T: TimeReversal>(
    operations: &[PointOp<N, T>],
    basis: &Basis<N>,
) -> Box<[CartesianOp<N, T>]> {
    // In the basis of the frame itself B = I, so that R = B·W·B⁻¹ = W, whose entries are small
    // integers: a fast path of the kind `GUIDE.md` §4 ("No duplicates") calls a specialisation
    // chosen by its data, the basis. The test
    // `the_operations_of_every_setting_are_orthogonal_in_the_frame_and_correctly_rounded` holds it
    // equal, bit for bit, to R = B·W·B⁻¹ computed exactly and rounded, for every setting of every
    // family, B = I or not.
    let in_frame = basis
        .iter()
        .flatten()
        .zip(orthonormal::<N>().iter().flatten())
        .all(|(x, unit)| x.minus(unit).is_zero());
    if in_frame {
        return operations
            .iter()
            .map(|op| {
                let r = op
                    .linear_part()
                    .rows()
                    .map(|row| row.map(|x| f64::from(i32::try_from(x).expect(SMALL))));
                CartesianOp::new(Matrix::new(r), op.time_reversal())
                    .expect("the entries are finite")
            })
            .collect();
    }
    let back = inverse(basis);
    operations
        .iter()
        .map(|op| {
            let w = op
                .linear_part()
                .rows()
                .map(|row| row.map(|x| Root3::rational(Rational::try_from(x).expect(SMALL))));
            let r = product(&product(basis, &w), &back);
            CartesianOp::new(to_matrix(&r), op.time_reversal()).expect("the entries are finite")
        })
        .collect()
}

const SMALL: &str = "the operations of a point group have small entries";

impl<K: PointGroupKey> Setting<K> {
    /// The operations as Cartesian matrices R = B·W·B⁻¹ in the Cartesian frame of the crate, in
    /// the order of [`operations`](Self::operations), with their time reversal: x ∥ a, y ∥ b,
    /// z ∥ c, but for hexagonal axes b at 120° from a in the plane of x and y, and rhombohedral
    /// axes the obverse ones of that hexagonal cell, whose Cartesian operations they share
    /// (`docs/conventions.md`, "Cartesian frame"). Of the crystal classes, the magnetic point
    /// groups, the plane point groups and the point groups of one dimension.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlanePointGroup;
    ///
    /// // The threefold rotation of the plane, by +120°.
    /// let three = PlanePointGroup::_3.standard_setting().cartesian_operations()[1];
    /// let half = 3.0_f64.sqrt() / 2.0;
    /// assert_eq!(three.matrix().rows(), &[[-0.5, -half], [half, -0.5]]);
    /// ```
    #[must_use]
    pub fn cartesian_operations<const N: usize, T: TimeReversal>(
        self,
    ) -> &'static [CartesianOp<N, T>]
    where
        K: family::CartesianFrame<N, T>,
    {
        K::cartesian_group_of(self).operations()
    }

    /// The generators ([`generators`](Self::generators)) as Cartesian matrices R = B·W·B⁻¹ in the
    /// Cartesian frame of the crate, in their order, with their time reversal: each is the
    /// Cartesian operation of [`cartesian_operations`](Self::cartesian_operations) at the index of
    /// its generator in [`operations`](Self::operations), so that they are computed as the
    /// operations are, and they generate the Cartesian operations as the generators generate the
    /// operations, coset by coset (ITA 2016 § 1.4.3, p. 60); made once with the Cartesian group of
    /// the setting. Of the crystal classes, the magnetic point groups, the plane point groups and
    /// the point groups of one dimension.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// // 3 with hexagonal axes: its one generator, 3⁺ along c, the rotation by +120° about z.
    /// let three = CrystalClass::_3.standard_setting();
    /// assert_eq!(three.generators()[0].to_string(), "-y,x-y,z");
    /// let half = 3.0_f64.sqrt() / 2.0;
    /// assert_eq!(
    ///     three.cartesian_generators()[0].matrix().rows(),
    ///     &[[-0.5, -half, 0.0], [half, -0.5, 0.0], [0.0, 0.0, 1.0]],
    /// );
    /// ```
    #[must_use]
    pub fn cartesian_generators<const N: usize, T: TimeReversal>(
        self,
    ) -> &'static [CartesianOp<N, T>]
    where
        K: family::CartesianFrame<N, T>,
    {
        K::cartesian_generators_of(self)
    }

    /// The lattice basis of the setting in the Cartesian frame of the crate: the matrix B
    /// ([`LatticeBasis::basis`]) whose columns are the basis vectors, so that R = B·W·B⁻¹ for every
    /// operation (`docs/conventions.md`, "Cartesian frame"). It is the identity, but for hexagonal
    /// axes the hexagonal basis, whose first two columns are (1, 0) and (−1/2, √3/2) in the plane
    /// of x and y, of the cell of edges 1, and for rhombohedral axes the obverse basis of that
    /// hexagonal cell (ITA 2016 Table 1.5.1.1, p. 78), its columns `a_R` = (2a + b + c)/3, `b_R` =
    /// (−a + b + c)/3 and `c_R` = (−a − 2b + c)/3. For the monoclinic and triclinic classes it is
    /// the basis in which their operations are taken; the basis of a crystal's own cell is
    /// [`CellParameters::lattice_basis`](crate::lattices::CellParameters::lattice_basis). Computed
    /// exactly in ℚ(√3); each entry is the correctly rounded value of the exact one.
    ///
    /// ```
    /// use symcrys::SettingQuery;
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::lattices::AxialSystem;
    ///
    /// let b = CrystalClass::_3
    ///     .setting_with(SettingQuery::new().axes(AxialSystem::Hexagonal))?
    ///     .lattice_basis();
    /// assert_eq!(b.basis().rows()[0], [1.0, -0.5, 0.0]);
    /// assert_eq!(b.basis().rows()[1][1], 3.0_f64.sqrt() / 2.0);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Where the basis of a setting of the catalogue is degenerate, a fault of the crate's data.
    #[must_use]
    pub fn lattice_basis<const N: usize, T: TimeReversal>(self) -> LatticeBasis<N>
    where
        K: family::CartesianFrame<N, T>,
    {
        LatticeBasis::new(K::lattice_basis_of(self))
            .expect("the basis of a setting of the catalogue is not degenerate")
    }
}

/// The Cartesian operations of a setting, computed from the basis its family gives.
pub(crate) fn cartesian_operations_of<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal>(
    setting: Setting<K>,
) -> Box<[CartesianOp<N, T>]> {
    cartesian_operations_in(setting.operations(), &K::exact_basis_of(setting))
}

#[cfg(test)]
mod tests;
