//! Lattice bases, and cells given by their parameters.
//!
//! A basis has its edge vectors a, b, c (in the plane a, b) as the columns of a Cartesian matrix.
//! The metric is `G = AᵀA`, the reciprocal basis `A⁻ᵀ` with `a_i · a*_j = δ_ij` (no factor 2π). Every
//! computation runs on numbers of a wide exponent, so that a cell of edges near either end of the
//! range of `f64` keeps the digits of the plain formulas.

use crate::basis::{DirectVector, ReciprocalVector};
use crate::error::{Error, Result};
use crate::math::matrix::assert_small;
use crate::math::matrix::{cofactor, leibniz};
use crate::math::trig::{atan2_deg, cos_deg, sin_deg, snapped_to_multiple};
use crate::math::{Ext, Matrix, Vector, dot_ext, ext, unit_and_norm_ext, unit_ext};
use crate::tolerances::{FLAT_CELL_RADICAND, FLAT_CELL_RATIO, angle_rounding_bound};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "lattice basis";

/// A basis of a lattice in Cartesian coordinates, its edge vectors the columns of a matrix.
///
/// The edge vectors are a, b, c in space, a and b in the plane, a on the line. The basis gives the
/// metric tensor, the volume of the cell, the reciprocal basis, the Cartesian vectors of directions
/// and of the normals of faces, the coefficients of a Cartesian vector, the angles between
/// directions and between faces, the parameters of the cell, and which operations are symmetries of
/// the lattice. The lattice is the one the basis spans; the basis of a centred cell spans the
/// lattice of its corners alone. Lengths are in the unit of the caller. Made from its matrix
/// ([`new`](Self::new)), from the parameters of a cell ([`CellParameters::lattice_basis`]) or for a
/// setting ([`Setting::lattice_basis`](crate::Setting::lattice_basis)).
///
/// `N` is 1, 2 or 3; another `N` does not compile:
///
/// ```compile_fail
/// use symcrys::Matrix;
/// use symcrys::lattices::LatticeBasis;
/// let _ = LatticeBasis::new(Matrix::<f64, 4>::identity());
/// ```
// One basis of the infinitely many of a lattice of two or three dimensions (ITA 2016 § 1.3.2.1,
// p. 22).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatticeBasis<const N: usize> {
    basis: Matrix<f64, N>,
}

/// The angles of a unit cell in degrees: α between b and c, β between a and c, γ between a and b.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[allow(clippy::struct_field_names)]
pub struct CellAngles {
    /// The angle α between b and c, in degrees.
    pub alpha: f64,
    /// The angle β between a and c, in degrees.
    pub beta: f64,
    /// The angle γ between a and b, in degrees.
    pub gamma: f64,
}

/// The parameters of a unit cell of space: the lengths of its edges a, b, c, in one unit, and its
/// angles α, β, γ in degrees.
///
/// Any numbers are accepted; whether they form a cell, [`lattice_basis`](Self::lattice_basis)
/// checks.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct CellParameters {
    /// The length of a.
    pub a: f64,
    /// The length of b.
    pub b: f64,
    /// The length of c.
    pub c: f64,
    /// The angle α between b and c, in degrees.
    pub alpha: f64,
    /// The angle β between a and c, in degrees.
    pub beta: f64,
    /// The angle γ between a and b, in degrees.
    pub gamma: f64,
}

/// The parameters of a unit cell of the plane: the lengths of its edges a and b, in one unit, and
/// the angle γ between them in degrees.
///
/// Any numbers are accepted; whether they form a cell, [`lattice_basis`](Self::lattice_basis)
/// checks.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct PlaneCellParameters {
    /// The length of a.
    pub a: f64,
    /// The length of b.
    pub b: f64,
    /// The angle γ between a and b, in degrees.
    pub gamma: f64,
}

impl PlaneCellParameters {
    /// The basis of the cell in Cartesian coordinates: a along x, b at the angle γ from it with
    /// y > 0.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a parameter that is not finite; [`Error::InvalidInput`] for an edge
    /// length that is not positive or an angle that gives no cell; [`Error::Singular`] for a cell
    /// so flat that rounding makes its basis degenerate; [`Error::OutOfRange`] for a basis beyond
    /// the range of `f64`.
    // The angle gives no cell where sin γ is at most FLAT_CELL_RATIO. Near that bound, or farther
    // inside it where an entry of the basis is subnormal, the rounding of the entries can make the
    // basis flatter than the angle, so that `LatticeBasis::new` refuses it.
    pub fn lattice_basis(&self) -> Result<LatticeBasis<2>> {
        crate::error::named("PlaneCellParameters::lattice_basis", || {
            LatticeBasis::<2>::from_plane_parameters(self)
        })
    }
}

impl TryFrom<CellParameters> for LatticeBasis<3> {
    type Error = Error;

    fn try_from(p: CellParameters) -> Result<Self> {
        crate::error::named("LatticeBasis::try_from", || p.lattice_basis())
    }
}

impl TryFrom<PlaneCellParameters> for LatticeBasis<2> {
    type Error = Error;

    fn try_from(p: PlaneCellParameters) -> Result<Self> {
        crate::error::named("LatticeBasis::try_from", || p.lattice_basis())
    }
}

impl CellAngles {
    /// The radicand 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ, the square of V/(abc).
    fn radicand(&self) -> f64 {
        let (ca, cb, cg) = (cos_deg(self.alpha), cos_deg(self.beta), cos_deg(self.gamma));
        1.0 - ca * ca - cb * cb - cg * cg + 2.0 * ca * cb * cg
    }

    /// Whether a cell with these angles exists: each lies between 0° and 180°, their sum is below
    /// 360°, and each is below the sum of the other two.
    ///
    /// At these limits the three edges lie in one plane: 120°, 120°, 120° give no cell. Angles so
    /// near them that V/(abc) is at most 10⁻⁶ ([`FLAT_CELL_RATIO`]) give none either, and
    /// [`CellParameters::lattice_basis`] can still refuse a cell just above it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an angle that is not finite.
    // It can where the rounding of the entries of the basis makes the basis flatter than the
    // angles, near the bound or, where an entry is subnormal, farther inside it.
    pub fn is_cell(&self) -> Result<bool> {
        crate::error::named("CellAngles::is_cell", || {
            let operation = OPERATION;
            if ![self.alpha, self.beta, self.gamma]
                .iter()
                .all(|x| x.is_finite())
            {
                return Err(Error::NotFinite { operation });
            }
            if ![self.alpha, self.beta, self.gamma]
                .iter()
                .all(|&x| x > 0.0 && x < 180.0)
            {
                return Ok(false);
            }
            Ok(self.radicand() > FLAT_CELL_RADICAND)
        })
    }
}

impl CellParameters {
    /// The basis of the cell in Cartesian coordinates: a along x, b in the xy plane with y > 0, c
    /// on the side of +z, so that z is along c* (`docs/process/conventions.md`, "Cartesian frame").
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a parameter that is not finite; [`Error::InvalidInput`] for an edge
    /// length that is not positive or angles that give no cell ([`CellAngles::is_cell`]);
    /// [`Error::Singular`] for a cell so flat that rounding makes its basis degenerate;
    /// [`Error::OutOfRange`] for a basis beyond the range of `f64`.
    pub fn lattice_basis(&self) -> Result<LatticeBasis<3>> {
        crate::error::named("CellParameters::lattice_basis", || {
            LatticeBasis::<3>::from_parameters(self)
        })
    }

    /// The three angles of the cell.
    #[must_use]
    pub const fn angles(&self) -> CellAngles {
        CellAngles {
            alpha: self.alpha,
            beta: self.beta,
            gamma: self.gamma,
        }
    }
}

/// The reason why angles give no cell.
const NO_CELL: &str = "the angles give no cell: each must lie between 0° and 180°, and V/(abc) = \
                       √(1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ) above 1e-6, at \
                       or below which a cell is degenerate; pass the angles of a cell that is \
                       not degenerate";

fn check_edges(edges: &[f64], operation: &'static str) -> Result<()> {
    if !edges.iter().all(|x| x.is_finite()) {
        return Err(Error::NotFinite { operation });
    }
    if !edges.iter().all(|&x| x > 0.0) {
        return Err(Error::InvalidInput {
            operation,
            reason: "an edge length is not above 0: pass positive edge lengths",
        });
    }
    Ok(())
}

impl<const N: usize> LatticeBasis<N> {
    /// The basis whose edge vectors are the columns of the matrix `basis`.
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] for a zero edge vector, for edge vectors on one line or in one plane, or
    /// so nearly that V/(abc) is at most 10⁻⁶ ([`FLAT_CELL_RATIO`]); [`Error::NotFinite`] for an
    /// entry that is not finite; [`Error::OutOfRange`] for an edge longer than `f64::MAX`.
    pub fn new(basis: impl Into<Matrix<f64, N>>) -> Result<Self> {
        crate::error::named("LatticeBasis::new", || {
            Self::checked(basis.into(), OPERATION)
        })
    }

    /// The lattice basis of a matrix, checked as [`LatticeBasis::new`] checks it, with `operation`
    /// named in its errors: the one constructor of a lattice basis, so that every lattice basis,
    /// also one computed from the parameters of a cell, has a basis that [`LatticeBasis::new`]
    /// accepts.
    fn checked(basis: Matrix<f64, N>, operation: &'static str) -> Result<Self> {
        assert_small::<N>();
        let rows = basis.rows();
        let mut a = [[Ext::ZERO; N]; N];
        for (row, out) in rows.iter().zip(&mut a) {
            *out = ext(row, operation)?;
        }
        let mut product = Ext::ONE;
        for j in 0..N {
            let length = basis.column(j).norm().map_err(|e| match e {
                Error::OutOfRange { .. } => Error::OutOfRange { operation },
                other => other,
            })?;
            product = product.mul(Ext::new(length));
        }
        let det = leibniz(N, |r, c| a[r][c]).abs();
        if !product.mul(Ext::new(FLAT_CELL_RATIO)).abs_lt(det) {
            return Err(Error::Singular { operation });
        }
        Ok(Self { basis })
    }

    /// The edge vectors, the columns of a Cartesian matrix.
    #[must_use]
    pub const fn basis(&self) -> &Matrix<f64, N> {
        &self.basis
    }

    fn ext_basis(&self) -> [[Ext; N]; N] {
        self.basis.rows().map(|row| row.map(Ext::new))
    }

    /// The metric tensor G: the scalar products of the edge vectors, gᵢⱼ = aᵢ · aⱼ.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for an entry too large for an `f64`, or one not zero that an `f64`
    /// rounds to zero.
    pub fn metric(&self) -> Result<Matrix<f64, N>> {
        crate::error::named("LatticeBasis::metric", || {
            let operation = OPERATION;
            let a = self.ext_basis();
            let column = |j: usize| -> [Ext; N] { std::array::from_fn(|i| a[i][j]) };
            let mut g = [[0.0; N]; N];
            for (i, row) in g.iter_mut().enumerate() {
                for (j, entry) in row.iter_mut().enumerate() {
                    *entry = dot_ext(&column(i), &column(j)).to_f64(operation)?;
                }
            }
            Ok(Matrix::new(g))
        })
    }

    /// The volume V of the cell, in the plane its area, on a line its length: positive, whatever the
    /// handedness of the basis, in the unit of length cubed (squared in the plane).
    ///
    /// Over the product of the edge lengths, V/(abc), it says how flat the cell is: 1 for
    /// perpendicular edges, 0 for edges in one plane. This is the volume where the edges have the
    /// length 1.
    ///
    /// ```
    /// use symcrys::lattices::{CellParameters, PlaneCellParameters};
    ///
    /// // Hexagonal axes: V = a²c·√3/2; the rhombus of the plane: a²·√3/2.
    /// let cell = CellParameters { a: 2.0, b: 2.0, c: 3.0, alpha: 90.0, beta: 90.0, gamma: 120.0 };
    /// assert!((cell.lattice_basis()?.volume()? - 6.0 * 3.0_f64.sqrt()).abs() < 1e-14);
    /// let plane = PlaneCellParameters { a: 2.0, b: 2.0, gamma: 120.0 };
    /// assert!((plane.lattice_basis()?.volume()? - 2.0 * 3.0_f64.sqrt()).abs() < 1e-14);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for a volume too large for an `f64`, or so small that an `f64` rounds
    /// it to zero.
    // V = |det A| = √det G, the metric tensor G = AᵀA (ITA 2016 § 1.3.2.3, p. 24).
    pub fn volume(&self) -> Result<f64> {
        crate::error::named("LatticeBasis::volume", || {
            let a = self.ext_basis();
            leibniz(N, |r, c| a[r][c]).abs().to_f64(OPERATION)
        })
    }

    /// The reciprocal basis: its vectors a*, b*, c*, the columns of a Cartesian matrix, with
    /// aᵢ · a*ⱼ = 1 for i = j and 0 otherwise, without the factor 2π.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for an entry beyond the range of `f64`.
    pub fn reciprocal(&self) -> Result<Matrix<f64, N>> {
        crate::error::named("LatticeBasis::reciprocal", || {
            self.basis
                .inverse()
                .map(|inverse| inverse.transpose())
                .map_err(|e| match e {
                    Error::OutOfRange { .. } => Error::OutOfRange {
                        operation: OPERATION,
                    },
                    other => other,
                })
        })
    }

    /// The Cartesian unit vector along a direction `[uvw]`.
    ///
    /// The direction is a [`Uvw`](crate::Uvw) or a vector by its coefficients in the basis, exact
    /// or in floating point ([`DirectVector`]).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coefficient in floating point that is not finite;
    /// [`Error::ZeroVector`] for the zero vector.
    // The coefficients are taken as `f64`, an index or a fraction correctly rounded (an index
    // exactly below 2⁵³ in magnitude).
    pub fn direction<U: DirectVector<N>>(&self, uvw: U) -> Result<Vector<f64, N>> {
        crate::error::named("LatticeBasis::direction", || {
            unit_ext(self.direction_image(uvw)?.0, OPERATION)
        })
    }

    /// The image A·uvw of a direction, not normalised, with the coefficients as numbers of a wide
    /// exponent.
    fn direction_image<U: DirectVector<N>>(&self, uvw: U) -> Result<([Ext; N], [Ext; N])> {
        let u = ext(&uvw.to_f64(), OPERATION)?;
        let a = self.ext_basis();
        Ok((std::array::from_fn(|i| dot_ext(&a[i], &u)), u))
    }

    /// The Cartesian unit vector normal to a face `(hkl)`, along h a* + k b* + l c*.
    ///
    /// The face is an [`Hkl`](crate::Hkl) or a vector by its coefficients in the reciprocal basis,
    /// exact or in floating point ([`ReciprocalVector`]).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coefficient in floating point that is not finite;
    /// [`Error::ZeroVector`] for the zero vector.
    // The normal is the cofactor matrix of A applied to `hkl`, whatever the scale of the basis.
    pub fn face_normal<H: ReciprocalVector<N>>(&self, hkl: H) -> Result<Vector<f64, N>> {
        crate::error::named("LatticeBasis::face_normal", || {
            unit_ext(self.face_image(hkl)?.0, OPERATION)
        })
    }

    /// The image cof(A)·hkl of a face, not normalised, on the side of A⁻ᵀ·hkl, with the
    /// coefficients as numbers of a wide exponent.
    fn face_image<H: ReciprocalVector<N>>(&self, hkl: H) -> Result<([Ext; N], [Ext; N])> {
        let h = ext(&hkl.to_f64(), OPERATION)?;
        let a = self.ext_basis();
        // A⁻ᵀ = cof(A) / det A: the cofactor matrix gives the direction without a division.
        let cofactor = |i: usize, j: usize| cofactor(N, i, j, |r, c| a[r][c]);
        let det = leibniz(N, |r, c| a[r][c]);
        let normal: [Ext; N] = std::array::from_fn(|i| {
            let sum = (0..N).fold(Ext::ZERO, |s, j| s.add(cofactor(i, j).mul(h[j])));
            // A positive factor keeps the side of the plane: divide by the sign of the
            // determinant.
            if det.is_negative() { sum.neg() } else { sum }
        });
        Ok((normal, h))
    }

    /// The coefficients u, v, w of a Cartesian vector in the basis, with the vector u a + v b + w c:
    /// the way back from [`direction`](Self::direction).
    ///
    /// They are those of the vector with its length, in general no integers: of the unit vector
    /// along `[110]` they are equal and the third is zero, but they are not 1. As a
    /// [`DirectVector`] they give the direction of the vector again, unless it is zero, and they
    /// are the coordinates of the point at the end of the vector from the origin. A coefficient
    /// that vanishes can be left as a rounding error.
    ///
    /// ```
    /// use symcrys::Vector;
    /// use symcrys::lattices::LatticeBasis;
    ///
    /// let basis = LatticeBasis::new([[2.0, 1.0, 0.0], [0.0, 4.0, 0.0], [0.0, 0.0, 5.0]])?;
    /// // (4, 4, 10) = 3/2 a + b + 2 c.
    /// let uvw = basis.direct_coefficients(Vector::new([4.0, 4.0, 10.0]))?;
    /// assert_eq!(uvw, Vector::new([1.5, 1.0, 2.0]));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component that is not finite; [`Error::OutOfRange`] for a
    /// coefficient beyond the range of `f64`, or one not zero that would round to zero.
    // A⁻¹v = cof(A)ᵀv / det A.
    pub fn direct_coefficients(&self, vector: Vector<f64, N>) -> Result<Vector<f64, N>> {
        crate::error::named("LatticeBasis::direct_coefficients", || {
            let v = ext(vector.components(), OPERATION)?;
            let a = self.ext_basis();
            let det = leibniz(N, |r, c| a[r][c]);
            let mut out = [0.0; N];
            for (j, o) in out.iter_mut().enumerate() {
                let sum = (0..N).fold(Ext::ZERO, |s, i| {
                    s.add(cofactor(N, i, j, |r, c| a[r][c]).mul(v[i]))
                });
                *o = sum.div(det).to_f64(OPERATION)?;
            }
            Ok(Vector::new(out))
        })
    }

    /// The coefficients h, k, l of a Cartesian vector in the reciprocal basis, with the vector
    /// h a* + k b* + l c*: the way back from [`face_normal`](Self::face_normal).
    ///
    /// They are the scalar products of the vector with a, b and c, in general no integers, as for
    /// [`direct_coefficients`](Self::direct_coefficients). As a [`ReciprocalVector`] they give the
    /// direction of the vector again, the normal of a face, unless it is zero.
    ///
    /// ```
    /// use symcrys::Vector;
    /// use symcrys::lattices::LatticeBasis;
    ///
    /// let basis = LatticeBasis::new([[2.0, 1.0, 0.0], [0.0, 4.0, 0.0], [0.0, 0.0, 5.0]])?;
    /// let hkl = basis.reciprocal_coefficients(Vector::new([0.5, 0.25, 0.0]))?;
    /// assert_eq!(hkl, Vector::new([1.0, 1.5, 0.0]));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`direct_coefficients`](Self::direct_coefficients).
    // Aᵀv, as aᵢ · a*ⱼ = δᵢⱼ.
    pub fn reciprocal_coefficients(&self, vector: Vector<f64, N>) -> Result<Vector<f64, N>> {
        crate::error::named("LatticeBasis::reciprocal_coefficients", || {
            let v = ext(vector.components(), OPERATION)?;
            let a = self.ext_basis();
            let mut out = [0.0; N];
            for (j, o) in out.iter_mut().enumerate() {
                let edge: [Ext; N] = std::array::from_fn(|i| a[i][j]);
                *o = dot_ext(&edge, &v).to_f64(OPERATION)?;
            }
            Ok(Vector::new(out))
        })
    }

    /// The angle between two directions in degrees, from 0° to 180°.
    ///
    /// Each is given as for [`direction`](Self::direction). An angle within the rounding error of a
    /// multiple of 30° or 45°, at most 3.7·10⁻⁶°, is that multiple exactly: 90, not
    /// 89.99999999999999. In a cell that is nearly flat, or with edges below about 10⁻³⁰⁹, it may
    /// stay as computed.
    ///
    /// ```
    /// use symcrys::Uvw;
    /// use symcrys::lattices::CellParameters;
    ///
    /// // Hexagonal axes: a + b and b − a are perpendicular, a and b at 120°.
    /// let cell = CellParameters { a: 4.76, b: 4.76, c: 12.99, alpha: 90.0, beta: 90.0, gamma: 120.0 };
    /// let basis = cell.lattice_basis()?;
    /// assert_eq!(basis.angle_between_directions(Uvw([1, 1, 0]), Uvw([-1, 1, 0]))?, 90.0);
    /// assert_eq!(basis.angle_between_directions(Uvw([1, 0, 0]), Uvw([0, 1, 0]))?, 120.0);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coefficient in floating point that is not finite;
    /// [`Error::ZeroVector`] for a zero vector.
    // The bound on the rounding error grows with the condition of each vector, the sum of the
    // lengths of its parts |uⱼ|·|aⱼ| over its length, large where the parts nearly cancel
    // (`docs/process/conventions.md`, "Bounds").
    pub fn angle_between_directions<U: DirectVector<N>, V: DirectVector<N>>(
        &self,
        u: U,
        v: V,
    ) -> Result<f64> {
        crate::error::named("LatticeBasis::angle_between_directions", || {
            let (angle, bound) = self.angle_of_directions(u, v)?;
            Ok(snapped_to_multiple(angle, bound))
        })
    }

    /// The angle between the normals of two faces in degrees, from 0° to 180°: 180° minus the
    /// interior angle between the faces.
    ///
    /// Each face is given as for [`face_normal`](Self::face_normal). Multiples of 30° and 45° are
    /// exact, as for [`angle_between_directions`](Self::angle_between_directions).
    ///
    /// ```
    /// use symcrys::Hkl;
    /// use symcrys::lattices::CellParameters;
    ///
    /// // Hexagonal axes: the faces (10-10) and (01-10) at 60°, (11-20) and (10-10) at 30°.
    /// let cell = CellParameters { a: 4.76, b: 4.76, c: 12.99, alpha: 90.0, beta: 90.0, gamma: 120.0 };
    /// let basis = cell.lattice_basis()?;
    /// assert_eq!(basis.angle_between_faces(Hkl([1, 0, 0]), Hkl([0, 1, 0]))?, 60.0);
    /// assert_eq!(basis.angle_between_faces(Hkl([1, 1, 0]), Hkl([1, 0, 0]))?, 30.0);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coefficient in floating point that is not finite;
    /// [`Error::ZeroVector`] for a zero vector.
    // The condition of a face is the sum of |hⱼ| times the product of the lengths of the other
    // edges over the length of its normal cof(A)·hkl.
    pub fn angle_between_faces<H1: ReciprocalVector<N>, H2: ReciprocalVector<N>>(
        &self,
        h1: H1,
        h2: H2,
    ) -> Result<f64> {
        crate::error::named("LatticeBasis::angle_between_faces", || {
            let (angle, bound) = self.angle_of_faces(h1, h2)?;
            Ok(snapped_to_multiple(angle, bound))
        })
    }

    /// The angle in degrees between the directions `u` and `v` in floating point, and the bound
    /// of its rounding error ([`angle_rounding_bound`]).
    fn angle_of_directions<U: DirectVector<N>, V: DirectVector<N>>(
        &self,
        u: U,
        v: V,
    ) -> Result<(f64, f64)> {
        let lengths = self.edge_lengths();
        let (u, condition_u) = unit_and_condition(self.direction_image(u)?, &lengths)?;
        let (v, condition_v) = unit_and_condition(self.direction_image(v)?, &lengths)?;
        Ok((
            angle(&u, &v),
            angle_rounding_bound(condition_u + condition_v),
        ))
    }

    /// The angle in degrees between the normals of the faces `h1` and `h2` in floating point,
    /// and the bound of its rounding error ([`angle_rounding_bound`]).
    fn angle_of_faces<H1: ReciprocalVector<N>, H2: ReciprocalVector<N>>(
        &self,
        h1: H1,
        h2: H2,
    ) -> Result<(f64, f64)> {
        let lengths = self.edge_lengths();
        // The column j of the cofactors has a length of at most the product of the lengths of the
        // other edges (Hadamard's inequality), so at most the product of their bounds.
        let products: [Ext; N] = std::array::from_fn(|j| {
            (0..N)
                .filter(|&k| k != j)
                .fold(Ext::ONE, |p, k| p.mul(lengths[k]))
        });
        let (h1, condition_1) = unit_and_condition(self.face_image(h1)?, &products)?;
        let (h2, condition_2) = unit_and_condition(self.face_image(h2)?, &products)?;
        Ok((
            angle(&h1, &h2),
            angle_rounding_bound(condition_1 + condition_2),
        ))
    }

    /// Of each edge the sum of the magnitudes of its entries, at least its length and at most √N
    /// times it: a bound of the length made without a root, which the bound of the rounding error
    /// of an angle takes in place of the length.
    fn edge_lengths(&self) -> [Ext; N] {
        let a = self.ext_basis();
        std::array::from_fn(|j| (0..N).fold(Ext::ZERO, |s, i| s.add(a[i][j].abs())))
    }

    /// The angle in degrees between the edges i and j, of the unit vectors of the edges made
    /// once: the angle in floating point, or the multiple of 30° or 45° within the bound on its
    /// rounding error, each edge its own image of condition 1.
    fn angles_between_edges(&self) -> impl Fn(usize, usize) -> f64 {
        let units: [Vector<f64, N>; N] = std::array::from_fn(|j| self.edge_unit(j));
        // The image of an edge is the edge itself, the sum of the lengths of its parts its length:
        // a condition of 1 each.
        let bound = angle_rounding_bound(2.0);
        move |i, j| snapped_to_multiple(angle(&units[i], &units[j]), bound)
    }

    /// The lattice basis of the entries `entries`, each rounded to `f64`.
    fn of_entries(entries: &[[Ext; N]; N], operation: &'static str) -> Result<Self> {
        let mut basis = [[0.0; N]; N];
        for (row, out) in entries.iter().zip(&mut basis) {
            for (x, o) in row.iter().zip(out.iter_mut()) {
                *o = x.to_f64(operation)?;
            }
        }
        Self::checked(Matrix::new(basis), operation)
    }

    /// Edge `j` as a vector.
    fn edge(&self, j: usize) -> Vector<f64, N> {
        self.basis.column(j)
    }

    /// The length of edge `j`.
    fn edge_length(&self, j: usize) -> f64 {
        self.edge(j)
            .norm()
            .expect("a lattice has edges of finite length (checked at construction)")
    }

    /// The Cartesian unit vector of edge `j`.
    fn edge_unit(&self, j: usize) -> Vector<f64, N> {
        self.edge(j)
            .normalised()
            .expect("a lattice has no zero edge (checked at construction)")
    }
}

/// The unit vector of an image ([`LatticeBasis::direction_image`], [`LatticeBasis::face_image`])
/// and its condition: the sum of the lengths of its parts, |xⱼ| times a bound of the length of
/// the part of a unit coefficient (`weights`: of the edge of a direction, of the column of the
/// cofactors of a face), over its length; at least 1, large where the parts cancel.
fn unit_and_condition<const N: usize>(
    (image, coefficients): ([Ext; N], [Ext; N]),
    weights: &[Ext; N],
) -> Result<(Vector<f64, N>, f64)> {
    let (unit, norm) = unit_and_norm_ext(image, OPERATION)?;
    let parts = coefficients
        .iter()
        .zip(weights)
        .fold(Ext::ZERO, |s, (x, w)| s.add(x.abs().mul(*w)));
    Ok((unit, parts.div(norm).to_f64_saturating()))
}

/// The angle in degrees between two unit vectors in floating point, from the arc tangent of the
/// length of their cross product (in the plane, its magnitude) and their dot product: exactly 0°
/// for equal vectors, 90° for orthogonal ones and 180° for opposite ones. The angles the crate
/// returns are this angle set onto a multiple of 30° or 45° within the bound on its rounding error
/// ([`angle_rounding_bound`]).
fn angle<const N: usize>(u: &Vector<f64, N>, v: &Vector<f64, N>) -> f64 {
    let (u, v) = (u.components(), v.components());
    let dot: f64 = (0..N).fold(0.0, |s, i| s + u[i] * v[i]);
    // |u × v|² = Σ_{i<j} (u_i v_j − u_j v_i)², in any dimension.
    let mut cross = 0.0_f64;
    for i in 0..N {
        for j in i + 1..N {
            let c = u[i] * v[j] - u[j] * v[i];
            cross += c * c;
        }
    }
    atan2_deg(cross.sqrt(), dot)
}

impl LatticeBasis<3> {
    /// The lattice basis of a cell, as [`CellParameters::lattice_basis`] gives it: a = (a, 0, 0),
    /// b = (b cos γ, b sin γ, 0), c = c (cos β, q, √(sin²β − q²)) with q = (cos α − cos β cos
    /// γ)/sin γ, whose z component is c·V/(abc)/sin γ. Where α = γ = 90°, c is c (cos β, 0, sin β)
    /// with the sine and cosine of β, and where α = β = 90° it is (0, 0, c), exactly.
    ///
    /// This is the Cartesian system of ITC Vol. B, 3rd ed. (2008), § 1.1.5.2, eqs.
    /// (1.1.5.12)–(1.1.5.14), p. 8, with the vector a of the direct lattice along e₁ and the vector
    /// c* of the reciprocal lattice along e₂: x = e₁, y = −e₃, z = e₂.
    ///
    /// # Errors
    ///
    /// As [`CellParameters::lattice_basis`].
    fn from_parameters(p: &CellParameters) -> Result<Self> {
        let operation = OPERATION;
        check_edges(&[p.a, p.b, p.c], operation)?;
        if !p.angles().is_cell()? {
            return Err(Error::InvalidInput {
                operation,
                reason: NO_CELL,
            });
        }
        let (ca, cb, cg) = (cos_deg(p.alpha), cos_deg(p.beta), cos_deg(p.gamma));
        let sg = sin_deg(p.gamma);
        // The direction of c: its y component q and its z component from the unit length,
        // sin²β − q² by a fused multiply-add, so that α = γ = 90° gives q = 0 and the z component
        // sin β, and α = β = 90° gives 1, exactly (the root of a rounded square is the number).
        let q = (ca - cb * cg) / sg;
        let sb = sin_deg(p.beta);
        let z = (-q).mul_add(q, sb * sb);
        if z.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return Err(Error::InvalidInput {
                operation,
                reason: NO_CELL,
            });
        }
        let (a, b, c) = (Ext::new(p.a), Ext::new(p.b), Ext::new(p.c));
        let e = Ext::new;
        let entries = [
            [a, b.mul(e(cg)), c.mul(e(cb))],
            [Ext::ZERO, b.mul(e(sg)), c.mul(e(q))],
            [Ext::ZERO, Ext::ZERO, c.mul(e(z.sqrt()))],
        ];
        Self::of_entries(&entries, operation)
    }

    /// The parameters of the cell of the basis, edge lengths and angles in degrees, whatever its
    /// orientation and handedness.
    ///
    /// Multiples of 30° and 45° are exact, as for
    /// [`angle_between_directions`](Self::angle_between_directions).
    #[must_use]
    pub fn parameters(&self) -> CellParameters {
        let angle = self.angles_between_edges();
        CellParameters {
            a: self.edge_length(0),
            b: self.edge_length(1),
            c: self.edge_length(2),
            alpha: angle(1, 2),
            beta: angle(0, 2),
            gamma: angle(0, 1),
        }
    }
}

impl LatticeBasis<2> {
    /// The lattice basis of a cell of the plane: a along x, b at the angle γ from it with y > 0;
    /// a = (a, 0), b = (b cos γ, b sin γ).
    ///
    /// # Errors
    ///
    /// As [`PlaneCellParameters::lattice_basis`].
    fn from_plane_parameters(p: &PlaneCellParameters) -> Result<Self> {
        let operation = OPERATION;
        check_edges(&[p.a, p.b], operation)?;
        if !p.gamma.is_finite() {
            return Err(Error::NotFinite { operation });
        }
        let sg = sin_deg(p.gamma);
        if !(p.gamma > 0.0 && p.gamma < 180.0 && sg > FLAT_CELL_RATIO) {
            return Err(Error::InvalidInput {
                operation,
                reason: "the angle gives no cell: γ must lie between 0° and 180°, and sin γ \
                         above 1e-6, at or below which a cell is degenerate; pass the angle of a \
                         cell that is not degenerate",
            });
        }
        let (a, b) = (Ext::new(p.a), Ext::new(p.b));
        let entries = [
            [a, b.mul(Ext::new(cos_deg(p.gamma)))],
            [Ext::ZERO, b.mul(Ext::new(sg))],
        ];
        Self::of_entries(&entries, operation)
    }

    /// The parameters of the cell of the basis, edge lengths and the angle in degrees, whatever its
    /// orientation and handedness.
    ///
    /// Multiples of 30° and 45° are exact, as for
    /// [`angle_between_directions`](Self::angle_between_directions).
    #[must_use]
    pub fn parameters(&self) -> PlaneCellParameters {
        PlaneCellParameters {
            a: self.edge_length(0),
            b: self.edge_length(1),
            gamma: self.angles_between_edges()(0, 1),
        }
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the values are exact
mod tests {
    use super::*;
    use crate::Rational;
    use crate::basis::{Hkl, Uvw};

    fn hexagonal() -> LatticeBasis<3> {
        CellParameters {
            a: 1.0,
            b: 1.0,
            c: 1.0,
            alpha: 90.0,
            beta: 90.0,
            gamma: 120.0,
        }
        .lattice_basis()
        .unwrap()
    }

    #[test]
    fn c_lies_exactly_where_two_of_its_angles_are_right_angles_and_keeps_its_length() {
        for gamma in [30.0, 45.0, 60.0, 90.0, 120.0, 135.0, 150.0, 37.3, 101.9] {
            for c in [1.0, 2.5, 1e-200, 1e200, f64::MAX, 5e-324] {
                let l = CellParameters {
                    a: 1.0,
                    b: 1.3,
                    c,
                    alpha: 90.0,
                    beta: 90.0,
                    gamma,
                }
                .lattice_basis()
                .unwrap();
                let rows = l.basis().rows();
                assert_eq!(
                    [rows[0][2], rows[1][2], rows[2][2]],
                    [0.0, 0.0, c],
                    "{gamma} {c}"
                );
            }
        }
        // The monoclinic setting with unique axis b: c = c (cos β, 0, sin β) exactly.
        for beta in [30.0, 45.0, 100.0, 120.0, 135.0, 150.0] {
            let l = CellParameters {
                a: 1.0,
                b: 1.3,
                c: 2.5,
                alpha: 90.0,
                beta,
                gamma: 90.0,
            }
            .lattice_basis()
            .unwrap();
            let rows = l.basis().rows();
            assert_eq!(
                [rows[0][2], rows[1][2], rows[2][2]],
                [2.5 * cos_deg(beta), 0.0, 2.5 * sin_deg(beta)],
                "{beta}"
            );
        }
        // The third edge has its length also in a nearly flat cell (γ near 0° and 180°).
        for (alpha, beta, gamma) in [(90.0, 90.0, 1e-3), (60.0, 60.5, 0.6), (120.0, 59.8, 179.5)] {
            let p = CellParameters {
                a: 1.0,
                b: 1.0,
                c: 3.0,
                alpha,
                beta,
                gamma,
            };
            let c = p.lattice_basis().unwrap().parameters().c;
            assert!(
                (c - 3.0).abs() <= 8.0 * f64::EPSILON * 3.0,
                "{alpha} {beta} {gamma}: {c}"
            );
        }
    }

    #[test]
    fn the_hexagonal_cell_has_its_exact_basis_metric_and_angles() {
        let h = hexagonal();
        let half_sqrt3 = 3.0_f64.sqrt() / 2.0;
        assert_eq!(
            h.basis(),
            &Matrix::new([[1.0, -0.5, 0.0], [0.0, half_sqrt3, 0.0], [0.0, 0.0, 1.0]])
        );
        let g = h.metric().unwrap();
        assert_eq!(g[(0, 1)], -0.5);
        assert_eq!(
            h.angle_between_directions(Uvw([1, 0, 0]), Uvw([1, 0, 0])),
            Ok(0.0)
        );
        assert_eq!(
            h.angle_between_directions(Uvw([1, 0, 0]), Uvw([0, 0, 1])),
            Ok(90.0)
        );
        assert_eq!(
            h.angle_between_directions(Uvw([1, 0, 0]), Uvw([0, 1, 0])),
            Ok(120.0)
        );
        assert_eq!(
            h.angle_between_faces(Hkl([1, 0, 0]), Hkl([0, 1, 0])),
            Ok(60.0)
        );
        let p = h.parameters();
        assert_eq!(
            (p.a, p.b, p.c, p.alpha, p.beta, p.gamma),
            (1.0, 1.0, 1.0, 90.0, 90.0, 120.0)
        );
    }

    #[test]
    fn directions_and_faces_are_the_same_as_indices_exact_vectors_and_floating_point_vectors() {
        let h = hexagonal();
        let r = |n: i64, d: i64| Rational::new(n, d).unwrap();
        let direction = h.direction(Uvw([2, 1, 0])).unwrap();
        // A·[210] = 2a + b = (3/2, √3/2, 0) = √3·(√3/2, 1/2, 0); [1, 1/2, 0] is half of it.
        let half_sqrt3 = 3.0_f64.sqrt() / 2.0;
        assert!((direction[0] - half_sqrt3).abs() <= 2.0 * f64::EPSILON);
        assert!((direction[1] - 0.5).abs() <= 2.0 * f64::EPSILON);
        assert_eq!(direction[2], 0.0);
        assert_eq!(
            h.direction(Vector::new([r(1, 1), r(1, 2), Rational::ZERO])),
            Ok(direction)
        );
        assert_eq!(h.direction(Vector::new([1.0, 0.5, 0.0])), Ok(direction));
        let normal = h.face_normal(Hkl([1, 0, 0])).unwrap();
        assert_eq!(
            h.face_normal(Vector::new([r(1, 4), Rational::ZERO, Rational::ZERO])),
            Ok(normal)
        );
        assert_eq!(h.face_normal(Vector::new([0.25, 0.0, 0.0])), Ok(normal));
        // The kinds mix: [100] and (0.5, 0, 0) a, the same direction.
        assert_eq!(
            h.angle_between_directions(Uvw([1, 0, 0]), Vector::new([0.5, 0.0, 0.0])),
            Ok(0.0)
        );
        assert_eq!(
            h.angle_between_faces(Hkl([0, 0, 1]), Vector::new([r(1, 2), r(1, 2), r(0, 1)])),
            Ok(90.0)
        );
        assert!(matches!(
            h.direction(Vector::new([f64::NAN, 0.0, 0.0])),
            Err(Error::NotFinite {
                operation: "LatticeBasis::direction"
            })
        ));
        assert!(matches!(
            h.face_normal(Hkl([0, 0, 0])),
            Err(Error::ZeroVector {
                operation: "LatticeBasis::face_normal"
            })
        ));
    }

    #[test]
    fn integer_cells_have_exact_metrics_and_extreme_cells_are_regular() {
        let l = LatticeBasis::new([[2.0, 1.0, 0.0], [0.0, 3.0, 1.0], [0.0, 0.0, 4.0]]).unwrap();
        assert_eq!(
            l.metric().unwrap(),
            Matrix::new([[4.0, 2.0, 0.0], [2.0, 10.0, 3.0], [0.0, 3.0, 17.0]])
        );
        let big =
            LatticeBasis::new([[1e200, 0.0, 0.0], [0.0, 1e200, 0.0], [0.0, 0.0, 1e200]]).unwrap();
        assert!(matches!(big.metric(), Err(Error::OutOfRange { .. })));
        assert_eq!(
            big.angle_between_directions(Uvw([1, 1, 0]), Uvw([1, 0, 0]))
                .map(|x| (x - 45.0).abs() < 1e-12),
            Ok(true)
        );
        let skew =
            LatticeBasis::new([[1e-200, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1e200]]).unwrap();
        assert_eq!(
            skew.face_normal(Hkl([0, 0, 1])),
            Ok(Vector::new([0.0, 0.0, 1.0]))
        );
        assert!(matches!(
            LatticeBasis::new([[1.0, 1.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]]),
            Err(Error::Singular { .. })
        ));
        assert!(matches!(
            LatticeBasis::new([[1.0, 0.0], [0.0, f64::NAN]]),
            Err(Error::NotFinite { .. })
        ));
    }

    #[test]
    fn the_volume_is_positive_in_every_dimension_and_handedness() {
        let volume = |l: LatticeBasis<3>| l.volume().unwrap();
        // The determinant of a triangular matrix; exchanging two edges changes its sign only.
        let l = LatticeBasis::new([[2.0, 1.0, 0.0], [0.0, 3.0, 1.0], [0.0, 0.0, 4.0]]).unwrap();
        let left = LatticeBasis::new([[1.0, 2.0, 0.0], [3.0, 0.0, 1.0], [0.0, 0.0, 4.0]]).unwrap();
        assert_eq!((volume(l), volume(left)), (24.0, 24.0));
        let plane = LatticeBasis::new([[2.0, 1.0], [0.0, 3.0]]).unwrap();
        assert_eq!(plane.volume(), Ok(6.0));
        assert_eq!(LatticeBasis::new([[-2.5]]).unwrap().volume(), Ok(2.5));
        // A primitive cell of the lattice cF has a quarter of the volume of the cube, one of cI half
        // (ITA 2016 Table 2.1.1.2: four and two lattice points in the cell).
        let cf = LatticeBasis::new([[0.0, 0.5, 0.5], [0.5, 0.0, 0.5], [0.5, 0.5, 0.0]]).unwrap();
        let ci = LatticeBasis::new([[-0.5, 0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, -0.5]]).unwrap();
        assert_eq!((volume(cf), volume(ci)), (0.25, 0.5));
    }

    #[test]
    fn a_volume_beyond_the_range_is_refused_and_one_within_it_given_whatever_the_edges() {
        let cube =
            |a: f64| LatticeBasis::new([[a, 0.0, 0.0], [0.0, a, 0.0], [0.0, 0.0, a]]).unwrap();
        let refused = Err(Error::OutOfRange {
            operation: "LatticeBasis::volume",
        });
        assert_eq!(cube(1e200).volume(), refused);
        assert_eq!(cube(1e-200).volume(), refused);
        // The product of two edges is beyond the range, the volume is not.
        let skew =
            LatticeBasis::new([[1e200, 0.0, 0.0], [0.0, 1e200, 0.0], [0.0, 0.0, 1e-200]]).unwrap();
        let v = skew.volume().unwrap();
        assert!((v / 1e200 - 1.0).abs() < 1e-15, "{v}");
    }

    #[test]
    fn coefficients_of_a_vector_are_given_within_the_range_and_refused_beyond_it() {
        let v = Vector::new;
        // Small multiples of the edges, whose products overflow and underflow on the way.
        let l = LatticeBasis::new([[1e200, 0.0, 0.0], [0.0, 1e200, 0.0], [0.0, 0.0, 1e-200]]);
        let l = l.unwrap();
        let near = |x: Vector<f64, 3>, y: [f64; 3]| {
            (0..3).all(|i| (x[i] - y[i]).abs() <= 2.0 * f64::EPSILON * y[i].abs())
        };
        let uvw = l.direct_coefficients(v([3e200, 0.0, 2e-200])).unwrap();
        assert!(near(uvw, [3.0, 0.0, 2.0]), "{uvw:?}");
        let hkl = l.reciprocal_coefficients(v([3e-200, 0.0, 2e200])).unwrap();
        assert!(near(hkl, [3.0, 0.0, 2.0]), "{hkl:?}");
        assert_eq!(l.direct_coefficients(v([0.0; 3])), Ok(v([0.0; 3])));
        let operation = "LatticeBasis::direct_coefficients";
        assert_eq!(
            l.direct_coefficients(v([0.0, f64::NAN, 0.0])),
            Err(Error::NotFinite { operation })
        );
        assert_eq!(
            l.direct_coefficients(v([0.0, 0.0, 1e200])),
            Err(Error::OutOfRange { operation })
        );
        let operation = "LatticeBasis::reciprocal_coefficients";
        assert_eq!(
            l.reciprocal_coefficients(v([1e200, 0.0, 0.0])),
            Err(Error::OutOfRange { operation })
        );
    }

    #[test]
    fn planes_of_a_basis_at_the_degenerate_bound_have_normals_and_angles() {
        // (#4) Edges a = (1, 0, 0), b = (0, 1, 0), c = (1, 1, ±δ), scaled by s: |det| = s³δ and
        // abc = s³√(2 + δ²), so that the ratio V/(abc) is δ/√2 to rounding and reaches the bound
        // 10⁻⁶ of a degenerate basis at δ = √2·10⁻⁶.
        let basis = |s: f64, sign: f64, delta: f64| {
            [[s, 0.0, s], [0.0, s, s], [0.0, 0.0, s * sign * delta]]
        };
        // The smallest δ a lattice is built for, by bisection between 1.4·10⁻⁶ and 1.5·10⁻⁶.
        let accepted = |delta: f64| LatticeBasis::new(basis(1.0, 1.0, delta)).is_ok();
        let (mut below, mut above) = (1.4e-6, 1.5e-6);
        assert!(!accepted(below) && accepted(above));
        loop {
            let mid = below + (above - below) / 2.0;
            if mid == below || mid == above {
                break;
            }
            if accepted(mid) {
                above = mid;
            } else {
                below = mid;
            }
        }
        assert_eq!(below.next_up(), above);
        // atan2 comes from the platform's library: the angle is compared within 10⁻¹².
        let relative = 1e-12;
        let big = 2.0_f64.powi(500);
        for delta in [above, 1.5e-6] {
            for s in [1.0, big, 1.0 / big] {
                for sign in [1.0, -1.0] {
                    let l = LatticeBasis::new(basis(s, sign, delta)).unwrap();
                    // The normal of (hkl) is the vector product of the two edges the plane holds,
                    // divided by det: (100) along (b × c)/det = (δ, 0, ∓1), (010) along
                    // (c × a)/det = (0, δ, ∓1), (001) along (a × b)/det = (0, 0, ±1); each
                    // divided by its length √(1 + δ²), compared within 4ε relative.
                    let case = format!("δ = {delta:e}, s = {s:e}, det {sign:+}");
                    let length = delta.mul_add(delta, 1.0).sqrt();
                    let close = |hkl: Hkl<3>, expected: [f64; 3]| {
                        let got = l.face_normal(hkl).unwrap();
                        got.components().iter().zip(expected).all(|(&g, e)| {
                            (g - e / length).abs() <= 4.0 * f64::EPSILON * (e / length).abs()
                        })
                    };
                    assert!(close(Hkl([1, 0, 0]), [delta, 0.0, -sign]), "{case}");
                    assert!(close(Hkl([0, 1, 0]), [0.0, delta, -sign]), "{case}");
                    assert_eq!(
                        l.face_normal(Hkl([0, 0, 1])),
                        Ok(Vector::new([0.0, 0.0, sign])),
                        "{case}"
                    );
                    // The angle between (100) and (010): |u × v| = δ·√(2 + δ²), u · v = 1, so
                    // atan(δ√2) to rounding.
                    let expected = (2.0_f64.sqrt() * delta).to_degrees();
                    let angle = l
                        .angle_between_faces(Hkl([1, 0, 0]), Hkl([0, 1, 0]))
                        .unwrap();
                    assert!(
                        ((angle - expected) / expected).abs() < relative,
                        "{case}: {angle} against {expected}"
                    );
                }
            }
        }
    }

    /// The cells of γ in steps of one unit in the last place, `WIDTH` steps on each side of a γ at
    /// which `lattice` turns from accepting the cell (at `accepted`) to refusing it (at
    /// `refused`), found by bisection. Each `lattice(γ)` is refused or gives a lattice that
    /// [`LatticeBasis::new`] rebuilds from its basis, the same basis, and that, with the feature
    /// `serde`, is read back from its JSON as the same lattice. The refusals of the sweep, each
    /// with its γ, and the number of lattices.
    fn sweep_across_the_bound<const N: usize>(
        accepted: f64,
        refused: f64,
        lattice: impl Fn(f64) -> Result<LatticeBasis<N>>,
    ) -> (Vec<(f64, Error)>, usize) {
        const WIDTH: usize = 2048;
        let step = |x: f64| {
            if accepted < refused {
                x.next_up()
            } else {
                x.next_down()
            }
        };
        let back = |x: f64| {
            if accepted < refused {
                x.next_down()
            } else {
                x.next_up()
            }
        };
        let (mut inside, mut outside) = (accepted, refused);
        assert!(lattice(inside).is_ok() && lattice(outside).is_err());
        loop {
            let mid = inside + (outside - inside) / 2.0;
            if mid == inside || mid == outside {
                break;
            }
            if lattice(mid).is_ok() {
                inside = mid;
            } else {
                outside = mid;
            }
        }
        let mut gamma = inside;
        for _ in 0..WIDTH {
            gamma = back(gamma);
        }
        let (mut refusals, mut lattices) = (Vec::new(), 0);
        for _ in 0..=2 * WIDTH {
            match lattice(gamma) {
                Err(e) => refusals.push((gamma, e)),
                Ok(l) => {
                    lattices += 1;
                    assert_eq!(LatticeBasis::new(*l.basis()), Ok(l), "γ = {gamma:?}");
                    #[cfg(feature = "serde")]
                    {
                        let json = serde_json::to_string(&l).expect("a lattice is written");
                        let read: LatticeBasis<N> = serde_json::from_str(&json)
                            .unwrap_or_else(|e| panic!("γ = {gamma:?}: {json} is not read: {e}"));
                        assert_eq!(read, l, "γ = {gamma:?}");
                    }
                }
            }
            gamma = step(gamma);
        }
        (refusals, lattices)
    }

    #[test]
    fn a_cell_at_the_degenerate_bound_is_refused_or_rebuilt_from_its_basis() {
        // (#242) a = 1, b = 2, c = 3, α = 1°, β = 60°: the cell is flat at γ = 61°, and degenerate
        // where V/(abc) is at most 10⁻⁶, near γ = 61° − 2.2·10⁻⁹°. The angles and the basis
        // computed from them decide the bound each with its own rounding, which in the radicand
        // cancels to a relative error of about 10⁻⁴: within a few dozen units in the last place
        // of γ the two disagree, and where the basis is the flatter one, the cell is refused as
        // `LatticeBasis::new` refuses its basis. Which γ these are depends on the `sin` and `cos` of
        // the platform.
        let parameters = |gamma| CellParameters {
            a: 1.0,
            b: 2.0,
            c: 3.0,
            alpha: 1.0,
            beta: 60.0,
            gamma,
        };
        let (refusals, lattices) =
            sweep_across_the_bound(61.0 - 1e-8, 61.0, |gamma| parameters(gamma).lattice_basis());
        assert!(lattices > 0 && !refusals.is_empty());
        let mut by_the_basis = 0;
        for (gamma, e) in &refusals {
            if parameters(*gamma).angles().is_cell() == Ok(true) {
                by_the_basis += 1;
                assert_eq!(
                    *e,
                    Error::Singular {
                        operation: "CellParameters::lattice_basis"
                    },
                    "γ = {gamma:?}"
                );
            } else {
                assert!(
                    matches!(
                        e,
                        Error::InvalidInput {
                            operation: "CellParameters::lattice_basis",
                            ..
                        }
                    ),
                    "γ = {gamma:?}: {e:?}"
                );
            }
        }
        assert!(
            by_the_basis > 0,
            "no cell of the sweep is refused by its basis"
        );
    }

    #[test]
    fn a_cell_of_the_plane_at_the_degenerate_bound_is_refused_or_rebuilt_from_its_basis() {
        // a = 1, b = 2: degenerate where sin γ is at most 10⁻⁶, near γ = 5.7·10⁻⁵° and
        // 180° − 5.7·10⁻⁵°.
        let lattice = |gamma| {
            PlaneCellParameters {
                a: 1.0,
                b: 2.0,
                gamma,
            }
            .lattice_basis()
        };
        for (accepted, refused) in [(1e-4, 1e-5), (180.0 - 1e-4, 180.0 - 1e-5)] {
            let (refusals, lattices) = sweep_across_the_bound(accepted, refused, lattice);
            assert!(lattices > 0 && !refusals.is_empty());
            for (gamma, e) in refusals {
                assert!(
                    matches!(
                        e,
                        Error::InvalidInput {
                            operation: "PlaneCellParameters::lattice_basis",
                            ..
                        } | Error::Singular {
                            operation: "PlaneCellParameters::lattice_basis"
                        }
                    ),
                    "γ = {gamma:?}: {e:?}"
                );
            }
        }
    }

    /// The cells of a subnormal edge e = n·2⁻¹⁰⁷⁴, n from 2¹⁶ to 2²³ in steps of 2¹⁰. Each
    /// `lattice(e)` is refused as `Singular`, or as `OutOfRange` where an entry of the basis
    /// rounds to zero, both named `operation`, or gives a lattice that [`LatticeBasis::new`] rebuilds
    /// from its basis. The numbers of refusals as `Singular` and of lattices.
    fn sweep_subnormal_edges<const N: usize>(
        operation: &'static str,
        lattice: impl Fn(f64) -> Result<LatticeBasis<N>>,
    ) -> (usize, usize) {
        let (mut singular, mut lattices) = (0, 0);
        for n in ((1_u64 << 16)..=(1 << 23)).step_by(1 << 10) {
            let e = f64::from_bits(n);
            match lattice(e) {
                Ok(l) => {
                    lattices += 1;
                    assert_eq!(LatticeBasis::new(*l.basis()), Ok(l), "e = {e:e}");
                }
                Err(Error::Singular { operation: o }) if o == operation => singular += 1,
                Err(Error::OutOfRange { operation: o }) if o == operation => {}
                Err(other) => panic!("e = {e:e}: {other:?}"),
            }
        }
        (singular, lattices)
    }

    #[test]
    fn a_cell_with_a_subnormal_edge_inside_the_degenerate_bound_is_refused_or_rebuilt_from_its_basis()
     {
        // V/(abc) = 1.1·10⁻⁶, a tenth inside the bound, with a subnormal edge: the entry of the
        // basis that carries the volume, e·1.1·10⁻⁶ (in space divided by sin γ), is a few
        // subnormal units, and its rounding to one of them makes the basis up to a third flatter
        // or less flat than the angles. Where it is flatter than the bound, the cell is refused
        // as `LatticeBasis::new` refuses its basis; where the entry rounds to zero, as out of range.
        // In the plane: a = 1, b = e, sin γ = 1.1·10⁻⁶.
        let gamma = 1.1e-6_f64.asin().to_degrees();
        let (singular, lattices) =
            sweep_subnormal_edges("PlaneCellParameters::lattice_basis", |b| {
                PlaneCellParameters { a: 1.0, b, gamma }.lattice_basis()
            });
        assert!(
            singular > 0 && lattices > 0,
            "{singular} singular, {lattices} lattices"
        );
        // In space: a = b = 1, c = e, α = 1°, β = 60°, γ below 61° where the radicand
        // (V/(abc))² is 1.21·10⁻¹², found by bisection.
        let angles = |gamma| CellAngles {
            alpha: 1.0,
            beta: 60.0,
            gamma,
        };
        let (mut inside, mut flat) = (60.99, 61.0);
        loop {
            let mid = inside + (flat - inside) / 2.0;
            if mid == inside || mid == flat {
                break;
            }
            if angles(mid).radicand() > 1.21e-12 {
                inside = mid;
            } else {
                flat = mid;
            }
        }
        assert_eq!(angles(inside).is_cell(), Ok(true));
        let (singular, lattices) = sweep_subnormal_edges("CellParameters::lattice_basis", |c| {
            CellParameters {
                a: 1.0,
                b: 1.0,
                c,
                alpha: 1.0,
                beta: 60.0,
                gamma: inside,
            }
            .lattice_basis()
        });
        assert!(
            singular > 0 && lattices > 0,
            "{singular} singular, {lattices} lattices"
        );
    }

    #[test]
    fn a_cell_of_edges_at_the_largest_number_is_refused_where_an_edge_of_its_basis_overflows() {
        // Edges of length f64::MAX: the length of an edge computed from the rounded entries of
        // the basis can lie above f64::MAX, where the cell is refused as `LatticeBasis::new` refuses
        // its basis; every other cell gives a lattice that its basis rebuilds, whose parameters
        // have finite lengths, each within the rounding of the entries below f64::MAX. Which
        // angles overflow depends on the `sin` and `cos` of the platform: in space a grid of
        // α, β and γ meets both. In the plane, b cos γ and b sin γ with b = f64::MAX round below
        // their exact values, so that the edge overflows only where cos²γ + sin²γ, rounded,
        // exceeds 1 by more than the rounding of f64::MAX; the plane is held to the same law
        // without a count.
        let max = f64::MAX;
        let near_max = |x: f64| x <= max && max - x <= 8.0 * f64::EPSILON * max;
        let angles = (0..20).map(|k| 40.0 + 4.6 * f64::from(k));
        let (mut refused, mut accepted) = (0, 0);
        for alpha in angles.clone() {
            for beta in angles.clone() {
                for gamma in angles.clone() {
                    let cell = CellParameters {
                        a: max,
                        b: max,
                        c: max,
                        alpha,
                        beta,
                        gamma,
                    };
                    let case = format!("α = {alpha:?}, β = {beta:?}, γ = {gamma:?}");
                    match cell.lattice_basis() {
                        Err(Error::InvalidInput { .. }) => {
                            assert_eq!(cell.angles().is_cell(), Ok(false), "{case}");
                        }
                        Err(e) => {
                            refused += 1;
                            assert_eq!(
                                e,
                                Error::OutOfRange {
                                    operation: "CellParameters::lattice_basis"
                                },
                                "{case}"
                            );
                        }
                        Ok(l) => {
                            accepted += 1;
                            assert_eq!(LatticeBasis::new(*l.basis()), Ok(l), "{case}");
                            let p = l.parameters();
                            assert_eq!(p.a, max, "{case}");
                            assert!(near_max(p.b) && near_max(p.c), "{case}: {p:?}");
                        }
                    }
                }
            }
        }
        assert!(
            refused > 0 && accepted > 0,
            "{refused} refused, {accepted} accepted"
        );
        for k in 1..1800 {
            let gamma = f64::from(k) / 10.0 + 0.003;
            let cell = PlaneCellParameters {
                a: max,
                b: max,
                gamma,
            };
            match cell.lattice_basis() {
                Err(e) => assert_eq!(
                    e,
                    Error::OutOfRange {
                        operation: "PlaneCellParameters::lattice_basis"
                    },
                    "γ = {gamma:?}"
                ),
                Ok(l) => {
                    assert_eq!(LatticeBasis::new(*l.basis()), Ok(l), "γ = {gamma:?}");
                    let p = l.parameters();
                    assert_eq!(p.a, max, "γ = {gamma:?}");
                    assert!(near_max(p.b), "γ = {gamma:?}: {}", p.b);
                }
            }
        }
    }

    /// The angles at the multiples of 30° and 45° in the hexagonal bases of the catalogue, exact.
    /// Hexagonal axes have a = b and γ = 120° (ITA 2016 Table 2.1.1.1, p. 143), the metric
    /// G = [[1, −1/2, 0], [−1/2, 1, 0], [0, 0, 1]] with edges 1 and the reciprocal metric
    /// G* = G⁻¹ = (4/3)·[[1, 1/2, 0], [1/2, 1, 0], [0, 0, 3/4]]; cos θ = u·Gv / √((u·Gu)(v·Gv)):
    /// - [100], [010]: a·b = −1/2, cos = −1/2, 120°, the angle γ of the parameters;
    /// - [110], [−110]: (a + b)·(b − a) = b² − a² = 0, 90°;
    /// - (100), (010): G*₁₂ = 2/3, G*₁₁ = G*₂₂ = 4/3, cos = 1/2, 60°: (10-10) and (01-10);
    /// - (110), (100): (1, 1)·G*·(1, 0) = 2, (1, 1)·G*·(1, 1) = 4, cos = 2/√(4·4/3) = √3/2,
    ///   30°: (11-20) and (10-10);
    /// - (111), (333): the one a multiple of the other, 0°;
    /// - in the plane, [10], [01] at 120° and (10), (01) at 60°, the section of the same metric.
    #[test]
    fn angles_in_a_hexagonal_basis_of_the_catalogue_are_exact_at_the_special_angles() {
        use crate::catalogue::{CrystalClass, PlanePointGroup};
        let space = CrystalClass::_32.standard_setting().lattice_basis::<3, _>();
        let plane = PlanePointGroup::_6
            .standard_setting()
            .lattice_basis::<2, _>();
        let cases = [
            (
                "directions [100], [010]",
                space.angle_between_directions(Uvw([1, 0, 0]), Uvw([0, 1, 0])),
                120.0,
            ),
            (
                "directions [110], [-110]",
                space.angle_between_directions(Uvw([1, 1, 0]), Uvw([-1, 1, 0])),
                90.0,
            ),
            (
                "faces (100), (010)",
                space.angle_between_faces(Hkl([1, 0, 0]), Hkl([0, 1, 0])),
                60.0,
            ),
            (
                "faces (110), (100)",
                space.angle_between_faces(Hkl([1, 1, 0]), Hkl([1, 0, 0])),
                30.0,
            ),
            (
                "faces (111), (333)",
                space.angle_between_faces(Hkl([1, 1, 1]), Hkl([3, 3, 3])),
                0.0,
            ),
            ("γ of the parameters", Ok(space.parameters().gamma), 120.0),
            (
                "directions [10], [01] of the plane",
                plane.angle_between_directions(Uvw([1, 0]), Uvw([0, 1])),
                120.0,
            ),
            (
                "faces (10), (01) of the plane",
                plane.angle_between_faces(Hkl([1, 0]), Hkl([0, 1])),
                60.0,
            ),
            (
                "γ of the parameters of the plane",
                Ok(plane.parameters().gamma),
                120.0,
            ),
        ];
        let wrong: Vec<_> = cases
            .iter()
            .filter(|(_, angle, expected)| *angle != Ok(*expected))
            .collect();
        assert!(
            wrong.is_empty(),
            "angles not exact at the special angles: {wrong:?}"
        );
    }

    use crate::math::exact::BigFraction;
    use crate::math::matrix::Ring as _;

    /// A metric, exact: G, or a positive multiple of it, row by row.
    type Metric<const N: usize> = [[BigFraction; N]; N];

    fn fraction(n: i64, d: i64) -> BigFraction {
        BigFraction::of(Rational::new(n, d).unwrap())
    }

    /// The metric of a cell whose angles have the cosines `cosines` (fractions n/2: α, β, γ in
    /// space, γ in the plane) and edges `edges`, exact in the binary values of the edges.
    fn cell_metric<const N: usize>(edges: [f64; N], halves: &[i64]) -> Metric<N> {
        std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let cos = if i == j {
                    fraction(1, 1)
                } else {
                    // The angle between edges i and j: γ for (0, 1), β for (0, 2), α for (1, 2),
                    // in the plane γ alone.
                    let k = if N == 2 { 0 } else { 3 - i - j };
                    fraction(halves[if N == 2 { 0 } else { k }], 2)
                };
                BigFraction::from_f64(edges[i])
                    .mul(&BigFraction::from_f64(edges[j]))
                    .mul(&cos)
            })
        })
    }

    /// The adjugate of a metric, a positive multiple of its inverse: the reciprocal metric up to
    /// a factor.
    fn adjugate<const N: usize>(g: &Metric<N>) -> Metric<N> {
        std::array::from_fn(|i| {
            std::array::from_fn(|j| crate::math::matrix::cofactor(N, j, i, |r, c| g[r][c].clone()))
        })
    }

    /// The multiple of 30° or 45° that the angle between `u` and `v` is in the metric `g`,
    /// decided exactly: cos²θ = (u·Gv)²/((u·Gu)(v·Gv)) is 0, 1/4, 1/2, 3/4 or 1 there, the angle
    /// on the side of the sign of u·Gv; none for another angle.
    fn exact_multiple<const N: usize>(g: &Metric<N>, u: &[i64; N], v: &[i64; N]) -> Option<f64> {
        let form = |x: &[i64; N], y: &[i64; N]| {
            let mut sum = BigFraction::zero();
            for i in 0..N {
                for j in 0..N {
                    if x[i] != 0 && y[j] != 0 {
                        let xy = fraction(x[i], 1).mul(&fraction(y[j], 1));
                        sum = sum.add(&g[i][j].mul(&xy));
                    }
                }
            }
            sum
        };
        let uv = form(u, v);
        let quarters = fraction(4, 1)
            .mul(&uv)
            .mul(&uv)
            .div(&form(u, u).mul(&form(v, v)))?
            .to_i64()?;
        let acute =
            [90.0, 60.0, 45.0, 30.0, 0.0][usize::try_from(quarters).ok().filter(|&q| q <= 4)?];
        Some(if uv.cmp_value(&BigFraction::zero()).is_lt() {
            180.0 - acute
        } else {
            acute
        })
    }

    /// The figures of a check of angles: of the pairs whose angle is a multiple of 30° or 45°,
    /// their number and the largest error of the angle in floating point over its bound; of the
    /// other pairs, the least distance of the angle in floating point from a multiple over its
    /// bound, and the number of them within the bound, not told apart from a multiple.
    #[derive(Debug, Default)]
    struct Figures {
        multiples: usize,
        largest_error: f64,
        others: usize,
        least_distance: f64,
        within: usize,
    }

    impl Figures {
        fn new() -> Self {
            Self {
                least_distance: f64::INFINITY,
                ..Self::default()
            }
        }

        fn add(&mut self, other: &Self) {
            self.multiples += other.multiples;
            self.largest_error = self.largest_error.max(other.largest_error);
            self.others += other.others;
            self.least_distance = self.least_distance.min(other.least_distance);
            self.within += other.within;
        }
    }

    use crate::math::trig::MULTIPLES;

    /// Every pair of `vectors` as directions and as faces in `basis` with the metric `g`: where
    /// the angle is a multiple of 30° or 45° (decided exactly), the multiple itself; otherwise
    /// the angle in floating point, the same bits, unless it lies within the rounding bound of a
    /// multiple. The angle in floating point is that of the computation before the bound, A·u and
    /// cof(A)·h normalised and the arc tangent of their cross and dot products.
    fn check_pairs<const N: usize>(
        basis: &LatticeBasis<N>,
        g: &Metric<N>,
        vectors: &[[i64; N]],
    ) -> Figures {
        let reciprocal = adjugate(g);
        let mut figures = Figures::new();
        for (k, u) in vectors.iter().enumerate() {
            for v in &vectors[k..] {
                for faces in [false, true] {
                    let (found, (plain, bound), metric) = if faces {
                        (
                            basis.angle_between_faces(Hkl(*u), Hkl(*v)).unwrap(),
                            basis.angle_of_faces(Hkl(*u), Hkl(*v)).unwrap(),
                            &reciprocal,
                        )
                    } else {
                        (
                            basis.angle_between_directions(Uvw(*u), Uvw(*v)).unwrap(),
                            basis.angle_of_directions(Uvw(*u), Uvw(*v)).unwrap(),
                            g,
                        )
                    };
                    let case = format!("{u:?} {v:?} faces {faces}: {found} ({plain} ± {bound})");
                    let distance = MULTIPLES
                        .iter()
                        .map(|m| (plain - m).abs())
                        .fold(f64::INFINITY, f64::min);
                    // The angle in floating point lies within far less than 10⁻⁶° of the exact
                    // one: an angle farther from every multiple is none.
                    let multiple = if distance < 1e-6 {
                        exact_multiple(metric, u, v)
                    } else {
                        None
                    };
                    if let Some(m) = multiple {
                        assert_eq!(found, m, "{case}");
                        figures.multiples += 1;
                        figures.largest_error =
                            figures.largest_error.max((plain - m).abs() / bound);
                    } else {
                        figures.others += 1;
                        figures.least_distance = figures.least_distance.min(distance / bound);
                        if distance > bound {
                            assert_eq!(found.to_bits(), plain.to_bits(), "{case}");
                        } else {
                            figures.within += 1;
                        }
                    }
                }
            }
        }
        figures
    }

    /// The vectors of indices from −`n` to `n`, not zero.
    fn indices<const N: usize>(n: i64) -> Vec<[i64; N]> {
        let mut all = vec![[0; N]];
        for i in 0..N {
            all = all
                .into_iter()
                .flat_map(|v| {
                    (-n..=n).map(move |x| {
                        let mut w = v;
                        w[i] = x;
                        w
                    })
                })
                .collect();
        }
        all.retain(|v| v.iter().any(|&x| x != 0));
        all
    }

    /// The metric of hexagonal axes of edges 1, G = [[1, −1/2, 0], [−1/2, 1, 0], [0, 0, 1]].
    fn hexagonal_metric() -> Metric<3> {
        cell_metric([1.0; 3], &[0, 0, -1])
    }

    /// Every pair of index vectors from −3 to 3, as directions and as faces, in the bases of the
    /// catalogue (orthonormal and hexagonal of the plane and of space, rhombohedral) and in cells
    /// of hexagonal axes, cubic, orthorhombic and with γ = 60° of other edges: the angle is the
    /// multiple of 30° or 45° where it is one, decided by the exact metric, and otherwise the
    /// angle in floating point, the same bits, none of them within the bound of a multiple; and
    /// `parameters()` gives the angles of the cell exactly.
    #[test]
    fn angles_at_the_multiples_of_30_and_45_degrees_are_exact_in_the_bases_of_the_catalogue_and_cells_of_other_edges()
     {
        use crate::basis::{LatticeCell, RhombohedralCell};
        use crate::catalogue::{CrystalClass, PlanePointGroup};
        let mut figures = Figures::new();
        // The catalogue.
        let space = |s: crate::Setting<CrystalClass>| s.lattice_basis::<3, _>();
        let identity: Metric<3> = cell_metric([1.0; 3], &[0, 0, 0]);
        figures.add(&check_pairs(
            &space(CrystalClass::MBar3M.standard_setting()),
            &identity,
            &indices(3),
        ));
        figures.add(&check_pairs(
            &space(CrystalClass::_32.standard_setting()),
            &hexagonal_metric(),
            &indices(3),
        ));
        let change = LatticeCell::HR(RhombohedralCell::default())
            .change_to(LatticeCell::HR(RhombohedralCell::Rhombohedral))
            .unwrap();
        let p = change
            .linear_part()
            .rows()
            .map(|row| row.map(BigFraction::of));
        let pt: Metric<3> = std::array::from_fn(|i| std::array::from_fn(|j| p[j][i].clone()));
        let rhombohedral =
            crate::math::exact::product(&crate::math::exact::product(&pt, &hexagonal_metric()), &p);
        let setting = CrystalClass::_32
            .setting_with(
                crate::SettingQuery::new().axes(crate::lattices::AxialSystem::Rhombohedral),
            )
            .unwrap();
        figures.add(&check_pairs(&space(setting), &rhombohedral, &indices(3)));
        let plane = |s: crate::Setting<PlanePointGroup>| s.lattice_basis::<2, _>();
        figures.add(&check_pairs(
            &plane(PlanePointGroup::_4Mm.standard_setting()),
            &cell_metric([1.0; 2], &[0]),
            &indices(3),
        ));
        figures.add(&check_pairs(
            &plane(PlanePointGroup::_6.standard_setting()),
            &cell_metric([1.0; 2], &[-1]),
            &indices(3),
        ));
        // Cells of other edges.
        let cells: [([f64; 3], [i64; 3]); 5] = [
            ([4.76, 4.76, 12.99], [0, 0, -1]),
            ([2.0, 2.0, 2.0], [0, 0, -1]),
            ([5.43, 5.43, 5.43], [0, 0, 0]),
            ([5.1, 6.2, 7.3], [0, 0, 0]),
            ([3.0, 3.0, 4.5], [0, 0, 1]),
        ];
        for (edges, halves) in cells {
            let angle = |h: i64| [90.0, 60.0, 120.0][usize::from(h != 0) + usize::from(h < 0)];
            let cell = CellParameters {
                a: edges[0],
                b: edges[1],
                c: edges[2],
                alpha: angle(halves[0]),
                beta: angle(halves[1]),
                gamma: angle(halves[2]),
            };
            let basis = cell.lattice_basis().unwrap();
            figures.add(&check_pairs(
                &basis,
                &cell_metric(edges, &halves),
                &indices(3),
            ));
            let p = basis.parameters();
            assert_eq!(
                (p.alpha, p.beta, p.gamma),
                (cell.alpha, cell.beta, cell.gamma),
                "{cell:?}"
            );
        }
        println!("{figures:?}");
        assert!(figures.largest_error <= 1.0 && figures.least_distance > 1.0);
        assert_eq!(figures.within, 0);
    }

    /// Cells of every combination of the angles 60°, 90° and 120° and of edges from 10⁻³⁰⁰ to
    /// 10³⁰⁰, in space and in the plane, with index vectors from −1 to 1 and large ones: the
    /// margin of the rounding bound, and `parameters()` exact.
    #[test]
    fn the_rounding_bound_of_angles_has_its_margin_in_cells_of_many_edges_and_angles() {
        let edge_sets: [[f64; 3]; 6] = [
            [1.0, 1.0, 1.0],
            [4.76, 4.76, 12.99],
            [1e-3, 1.0, 1e3],
            [7.3, 0.31, 2.9],
            [1.234_567_8e-300, 3.718_281_8e-300, 2.645_751_3e-300],
            [1.414_213_5e300, 7.071_067_8e299, 3.162_277_6e300],
        ];
        let angle = |h: i64| [90.0, 60.0, 120.0][usize::from(h != 0) + usize::from(h < 0)];
        let small = indices::<3>(1);
        let mut large = Vec::new();
        for n in [1000_i64, 1_000_000, 1_000_000_000_000, 1 << 52] {
            large.extend([
                [n, n, 0],
                [-n, n, 0],
                [n + 1, n, 0],
                [n, -n, 1],
                [n, n, n + 1],
            ]);
        }
        let mut large_figures = Figures::new();
        let mut figures = Figures::new();
        let mut cells = 0;
        for edges in edge_sets {
            for alpha in [-1, 0, 1] {
                for beta in [-1, 0, 1] {
                    for gamma in [-1, 0, 1] {
                        let halves = [alpha, beta, gamma];
                        let cell = CellParameters {
                            a: edges[0],
                            b: edges[1],
                            c: edges[2],
                            alpha: angle(alpha),
                            beta: angle(beta),
                            gamma: angle(gamma),
                        };
                        let Ok(basis) = cell.lattice_basis() else {
                            continue;
                        };
                        cells += 1;
                        let g = cell_metric(edges, &halves);
                        figures.add(&check_pairs(&basis, &g, &small));
                        large_figures.add(&check_pairs(&basis, &g, &large));
                        let p = basis.parameters();
                        assert_eq!(
                            (p.alpha, p.beta, p.gamma),
                            (cell.alpha, cell.beta, cell.gamma),
                            "{cell:?}"
                        );
                    }
                }
            }
            for gamma in [-1, 0, 1] {
                let cell = PlaneCellParameters {
                    a: edges[0],
                    b: edges[1],
                    gamma: angle(gamma),
                };
                let basis = cell.lattice_basis().unwrap();
                let g = cell_metric([edges[0], edges[1]], &[gamma]);
                figures.add(&check_pairs(&basis, &g, &indices(2)));
                let n = 1 << 52;
                large_figures.add(&check_pairs(&basis, &g, &[[n, n], [-n, n], [n + 1, n]]));
                assert_eq!(basis.parameters().gamma, cell.gamma);
            }
        }
        println!("{cells} cells of space; small indices: {figures:?}; large: {large_figures:?}");
        assert!(figures.largest_error <= 1.0 && figures.least_distance > 1.0);
        assert_eq!(figures.within, 0);
        // Large indices: the multiples exact; a pair one unit off a multiple, whose angle differs
        // from it by less than the rounding error, is not told apart from it.
        assert!(large_figures.largest_error <= 1.0);
    }

    /// A pair of directions one unit off a right angle, [n + 1, n, 0] and [−n, n, 0] in a cell of
    /// hexagonal axes, a = 4.76: its angle differs from 90° by about (√3/2)/n radians, told apart
    /// from 90° up to n = 10¹², not from 10¹⁴ on, where that is below the rounding error (about
    /// 10⁻¹²°); [n, n, 0] and [−n, n, 0] are at 90° for every n.
    #[test]
    fn a_pair_one_unit_off_a_right_angle_is_told_apart_where_it_differs_by_more_than_the_rounding_error()
     {
        let basis = CellParameters {
            a: 4.76,
            b: 4.76,
            c: 12.99,
            alpha: 90.0,
            beta: 90.0,
            gamma: 120.0,
        }
        .lattice_basis()
        .unwrap();
        for k in [3, 6, 9, 12, 14, 15, 16] {
            let n = 10_i64.pow(k);
            let right = basis.angle_between_directions(Uvw([n, n, 0]), Uvw([-n, n, 0]));
            assert_eq!(right, Ok(90.0), "{n}");
            let off = basis
                .angle_between_directions(Uvw([n + 1, n, 0]), Uvw([-n, n, 0]))
                .unwrap();
            let (plain, bound) = basis
                .angle_of_directions(Uvw([n + 1, n, 0]), Uvw([-n, n, 0]))
                .unwrap();
            println!("{n}: {off} ({plain} ± {bound})");
            if (plain - 90.0).abs() > bound {
                assert_eq!(off.to_bits(), plain.to_bits(), "{n}");
            } else {
                assert_eq!(off, 90.0, "{n}");
            }
        }
    }

    /// The pairs whose angle symmetry fixes in every rhombohedral cell (a = b = c, α = β = γ):
    /// a − b and b − c at 120°, a + b − 2c and a − b at 90°, and the faces of the same indices
    /// alike, as the reciprocal cell is rhombohedral too.
    const RHOMBOHEDRAL_PAIRS: [([i64; 3], [i64; 3], f64); 5] = [
        ([1, -1, 0], [0, 1, -1], 120.0),
        ([-1, 1, 0], [0, -1, 1], 120.0),
        ([1, -1, 0], [-1, 0, 1], 120.0),
        ([1, 1, -2], [1, -1, 0], 90.0),
        ([2, -1, -1], [0, 1, -1], 90.0),
    ];

    /// The pairs whose angle symmetry fixes in every cell with a = b and α = β (the exchange of a
    /// and b): a − b at 90° to a + b and to c, and the faces of the same indices alike.
    const EXCHANGE_PAIRS: [([i64; 3], [i64; 3], f64); 2] =
        [([1, -1, 0], [1, 1, 0], 90.0), ([1, -1, 0], [0, 0, 1], 90.0)];

    /// The pairs whose angle symmetry fixes in every cell with a = b and β = 180° − α (the
    /// twofold rotation a ↦ b, b ↦ a, c ↦ −c): a + b at 90° to a − b and to c, and the faces of
    /// the same indices alike.
    const ROTATION_PAIRS: [([i64; 3], [i64; 3], f64); 2] =
        [([1, 1, 0], [1, -1, 0], 90.0), ([1, 1, 0], [0, 0, 1], 90.0)];

    /// The pairs as directions and as faces in `basis`: the angle found, the angle in floating
    /// point and its bound, and the multiple symmetry fixes.
    fn symmetric_pairs(
        basis: &LatticeBasis<3>,
        pairs: &[([i64; 3], [i64; 3], f64)],
    ) -> Vec<(f64, (f64, f64), f64)> {
        pairs
            .iter()
            .flat_map(|&(u, v, m)| {
                [
                    (
                        basis.angle_between_directions(Uvw(u), Uvw(v)).unwrap(),
                        basis.angle_of_directions(Uvw(u), Uvw(v)).unwrap(),
                        m,
                    ),
                    (
                        basis.angle_between_faces(Hkl(u), Hkl(v)).unwrap(),
                        basis.angle_of_faces(Hkl(u), Hkl(v)).unwrap(),
                        m,
                    ),
                ]
            })
            .collect()
    }

    /// Rhombohedral cells with angles from 1.5° to near 120° (where they become flat), cells with
    /// a = b and α = β or β = 180° − α with angles from 1.5° to 178.5°, and cells made nearly flat
    /// by one angle,
    /// of edges from 10⁻⁷ to 10⁵: the angles that symmetry fixes are exact, directions and faces,
    /// and lie within the bound of the computation in floating point by the term of the condition
    /// of the images, which is large where the edges are nearly parallel. The largest error
    /// measured, over the bound, is 0.3 (at 1.5°).
    #[test]
    fn the_angles_symmetry_fixes_are_exact_in_cells_of_small_and_large_angles() {
        let mut worst: f64 = 0.0;
        let mut found_exact = 0;
        let mut check = |cell: CellParameters, pairs: &[([i64; 3], [i64; 3], f64)]| {
            let Ok(basis) = cell.lattice_basis() else {
                return;
            };
            for (found, (plain, bound), m) in symmetric_pairs(&basis, pairs) {
                assert_eq!(found, m, "{cell:?}: {plain} ± {bound}");
                worst = worst.max((plain - m).abs() / bound);
                found_exact += 1;
            }
        };
        let mut angles = vec![1.5_f64];
        while angles[angles.len() - 1] < 110.0 {
            angles.push(angles[angles.len() - 1] * 1.17);
        }
        angles.extend([119.0, 119.9, 119.99, 119.999, 119.9999]);
        for &t in &angles {
            for edge in [1.0, 4.76, 3.3e-7, 2.9e5] {
                let cell = CellParameters {
                    a: edge,
                    b: edge,
                    c: edge,
                    alpha: t,
                    beta: t,
                    gamma: t,
                };
                check(cell, &RHOMBOHEDRAL_PAIRS);
            }
        }
        let wide = [1.5, 3.0, 10.0, 33.3, 60.0, 77.7, 90.0, 103.3, 150.0, 178.5];
        for &alpha in &wide {
            for &gamma in &wide {
                for (a, c) in [(1.0, 1.0), (4.76, 12.99), (2.0, 0.01)] {
                    let cell = CellParameters {
                        a,
                        b: a,
                        c,
                        alpha,
                        beta: alpha,
                        gamma,
                    };
                    check(cell, &EXCHANGE_PAIRS);
                }
            }
        }
        for &alpha in &wide {
            for &gamma in &wide {
                for (a, c) in [(1.0, 1.0), (4.76, 12.99), (2.0, 0.01)] {
                    let cell = CellParameters {
                        a,
                        b: a,
                        c,
                        alpha,
                        beta: 180.0 - alpha,
                        gamma,
                    };
                    check(cell, &ROTATION_PAIRS);
                }
            }
        }
        for d in [1.0, 1e-2, 1e-4] {
            for gamma in [d, 180.0 - d] {
                let cell = CellParameters {
                    a: 4.76,
                    b: 4.76,
                    c: 12.99,
                    alpha: 90.0,
                    beta: 90.0,
                    gamma,
                };
                check(cell, &EXCHANGE_PAIRS);
            }
        }
        println!("{found_exact} angles, the largest error over the bound {worst}");
        assert!(found_exact > 1000);
    }

    /// Below the range in which the bound holds, an angle may stay as computed next to the
    /// multiple. In rhombohedral cells of 0.065° to 0.085°, needles, a + b − 2c and a − b are at 90° by
    /// symmetry; the entries of such a cell carry the cancellation of its parameters, so that in
    /// many of them (which ones depends on the platform's `cos`) the angle computed lies farther
    /// from 90° than the bound and stays as computed, and in each the angle is 90° or the angle
    /// computed. And so in a hexagonal cell of subnormal edges, whose sines and cosines are exact.
    #[test]
    fn below_the_measured_range_an_angle_may_stay_as_computed_next_to_the_multiple() {
        let (u, v) = (Uvw([1, 1, -2]), Uvw([1, -1, 0]));
        let mut stays = 0;
        for k in 0..21 {
            let t = 0.065 + 0.001 * f64::from(k);
            let needle = CellParameters {
                a: 1.0,
                b: 1.0,
                c: 1.0,
                alpha: t,
                beta: t,
                gamma: t,
            }
            .lattice_basis()
            .unwrap();
            let found = needle.angle_between_directions(u, v).unwrap();
            let (plain, bound) = needle.angle_of_directions(u, v).unwrap();
            assert!((plain - 90.0).abs() < 1e-7, "{t}: {plain}");
            if found == 90.0 {
                assert!((plain - 90.0).abs() <= bound, "{t}");
            } else {
                assert_eq!(found.to_bits(), plain.to_bits(), "{t}");
                assert!((plain - 90.0).abs() > bound, "{t}");
                stays += 1;
            }
        }
        println!("{stays} of 21 stay as computed");
        assert!(stays >= 5, "{stays} of 21");
        let tiny = CellParameters {
            a: 1e-312,
            b: 1e-312,
            c: 1e-312,
            alpha: 90.0,
            beta: 90.0,
            gamma: 120.0,
        }
        .lattice_basis()
        .unwrap();
        let found = tiny
            .angle_between_faces(Hkl([1, 0, 0]), Hkl([0, 1, 0]))
            .unwrap();
        assert_ne!(found, 60.0);
        assert!((found - 60.0).abs() < 1e-6, "{found}");
    }

    /// Each term of the bound covers the count derived for a basis right to rounding: the angle
    /// itself 23 roundings of 2⁻⁵³, each image 9 per unit of its condition.
    #[test]
    fn the_terms_of_the_bound_cover_their_derived_counts() {
        let u = f64::EPSILON / 2.0 * crate::math::trig::DEGREES;
        assert!(angle_rounding_bound(0.0) >= 23.0 * u);
        assert!(angle_rounding_bound(1.0) - angle_rounding_bound(0.0) >= 9.0 * u);
    }

    /// A rotation of space by the unit quaternion of the numbers `r`.
    fn rotation(r: [f64; 4]) -> [[f64; 3]; 3] {
        let n = r.iter().map(|x| x * x).sum::<f64>().sqrt();
        let [w, x, y, z] = r.map(|v| v / n);
        [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - w * z),
                2.0 * (x * z + w * y),
            ],
            [
                2.0 * (x * y + w * z),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - w * x),
            ],
            [
                2.0 * (x * z - w * y),
                2.0 * (y * z + w * x),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ]
    }

    /// The margin of the bound over every basis of the catalogue turned at random (`GUIDE.md` §4,
    /// "Bounds"): the basis R·B with each entry rounded, R a random rotation, and every pair of
    /// index vectors from −2 to 2 in space and from −3 to 3 in the plane, directions and faces:
    /// the multiples of 30° and 45°, decided exactly in the metric of B, which R keeps, are exact,
    /// the largest error of the angle in floating point at most its bound; every other angle is
    /// the angle in floating point, the same bits, farther than its bound from a multiple.
    #[test]
    fn the_rounding_bound_of_angles_has_its_margin_over_every_basis_of_the_catalogue_turned_at_random()
     {
        use crate::basis::{LatticeCell, RhombohedralCell};
        use crate::catalogue::{CrystalClass, PlanePointGroup};
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut random = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[allow(clippy::cast_precision_loss)]
            let x = (state >> 11) as f64 / (1_u64 << 53) as f64;
            2.0 * x - 1.0
        };
        let change = LatticeCell::HR(RhombohedralCell::default())
            .change_to(LatticeCell::HR(RhombohedralCell::Rhombohedral))
            .unwrap();
        let p = change
            .linear_part()
            .rows()
            .map(|row| row.map(BigFraction::of));
        let pt: Metric<3> = std::array::from_fn(|i| std::array::from_fn(|j| p[j][i].clone()));
        let rhombohedral =
            crate::math::exact::product(&crate::math::exact::product(&pt, &hexagonal_metric()), &p);
        let space = [
            (
                CrystalClass::MBar3M
                    .standard_setting()
                    .lattice_basis::<3, _>(),
                cell_metric([1.0; 3], &[0, 0, 0]),
            ),
            (
                CrystalClass::_32.standard_setting().lattice_basis::<3, _>(),
                hexagonal_metric(),
            ),
            (
                CrystalClass::_32
                    .setting_with(
                        crate::SettingQuery::new().axes(crate::lattices::AxialSystem::Rhombohedral),
                    )
                    .unwrap()
                    .lattice_basis::<3, _>(),
                rhombohedral,
            ),
        ];
        let mut figures = Figures::new();
        for (basis, metric) in &space {
            for _ in 0..12 {
                let r = rotation([random(), random(), random(), random()]);
                let b = basis.basis().rows();
                let turned: [[f64; 3]; 3] = std::array::from_fn(|i| {
                    std::array::from_fn(|j| (0..3).map(|k| r[i][k] * b[k][j]).sum())
                });
                let turned = LatticeBasis::new(turned).unwrap();
                figures.add(&check_pairs(&turned, metric, &indices(2)));
            }
        }
        let plane = [
            (
                PlanePointGroup::_4Mm
                    .standard_setting()
                    .lattice_basis::<2, _>(),
                cell_metric([1.0; 2], &[0]),
            ),
            (
                PlanePointGroup::_6
                    .standard_setting()
                    .lattice_basis::<2, _>(),
                cell_metric([1.0; 2], &[-1]),
            ),
        ];
        for (basis, metric) in &plane {
            for _ in 0..12 {
                let (s, c) = (std::f64::consts::PI * random()).sin_cos();
                let r = [[c, -s], [s, c]];
                let b = basis.basis().rows();
                let turned: [[f64; 2]; 2] = std::array::from_fn(|i| {
                    std::array::from_fn(|j| (0..2).map(|k| r[i][k] * b[k][j]).sum())
                });
                let turned = LatticeBasis::new(turned).unwrap();
                figures.add(&check_pairs(&turned, metric, &indices(3)));
            }
        }
        println!("{figures:?}");
        assert!(figures.largest_error <= 1.0 && figures.least_distance > 1.0);
        assert_eq!(figures.within, 0);
    }

    /// The largest bound, at the largest condition N^((N+1)/2) / `FLAT_CELL_RATIO` of every basis
    /// the crate accepts, is below 3.7·10⁻⁶°; in a basis at the bound of flatness, a direction
    /// whose parts nearly cancel has a condition of about 2·10⁶ and a bound below it.
    #[test]
    fn no_angle_is_moved_by_more_than_the_largest_bound() {
        let largest = 9.0 / FLAT_CELL_RATIO;
        assert!(angle_rounding_bound(2.0 * largest) < 3.7e-6);
        let flat =
            LatticeBasis::new([[1.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.5e-6]]).unwrap();
        let (_, bound) = flat
            .angle_of_directions(Uvw([1, 0, -1]), Uvw([0, 1, 0]))
            .unwrap();
        assert!(bound > 1e-7 && bound < 3.7e-6, "{bound}");
        assert_eq!(
            flat.angle_between_directions(Uvw([1, 0, -1]), Uvw([0, 1, 0])),
            Ok(90.0)
        );
    }

    #[test]
    fn cells_are_refused_where_the_angles_give_none() {
        let angles = |alpha, beta, gamma| CellAngles { alpha, beta, gamma };
        assert_eq!(angles(90.0, 90.0, 120.0).is_cell(), Ok(true));
        assert_eq!(angles(90.0, 90.0, 180.0).is_cell(), Ok(false));
        assert_eq!(angles(120.0, 120.0, 120.0).is_cell(), Ok(false));
        assert_eq!(angles(60.0, 60.0, 60.0).is_cell(), Ok(true));
        assert!(angles(f64::NAN, 90.0, 90.0).is_cell().is_err());
        let plane = PlaneCellParameters {
            a: 2.0,
            b: 3.0,
            gamma: 100.0,
        }
        .lattice_basis()
        .unwrap();
        let p = plane.parameters();
        // sin and cos of 100° come from the platform's library: b is 3 within their rounding.
        assert_eq!(p.a, 2.0);
        assert!((p.b - 3.0).abs() < 1e-15, "{}", p.b);
        assert!((p.gamma - 100.0).abs() < 1e-12);
        assert!(
            PlaneCellParameters {
                a: 2.0,
                b: 3.0,
                gamma: 180.0
            }
            .lattice_basis()
            .is_err()
        );
    }
}
