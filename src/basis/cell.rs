//! Lattice bases, and cells given by their parameters.
//!
//! A basis has its edge vectors a, b, c (in the plane a, b) as the columns of a Cartesian matrix.
//! The metric is `G = AᵀA`, the reciprocal basis `A⁻ᵀ` with `a_i · a*_j = δ_ij` (no factor 2π). Every
//! computation runs on numbers of a wide exponent, so that a cell of edges near either end of the
//! range of `f64` keeps the digits of the plain formulas.

use crate::basis::metric::{ExactMetric, exact_metric_of, special_angle};
use crate::basis::{DirectVector, ReciprocalVector};
use crate::error::{Error, Result};
use crate::math::exact::BigFraction;
use crate::math::matrix::assert_small;
use crate::math::matrix::{cofactor, leibniz};
use crate::math::trig::{atan2_deg, cos_deg, sin_deg};
use crate::math::{Ext, Matrix, Rational, Vector, dot_ext, ext, unit_ext};
use crate::tolerances::{FLAT_CELL_RADICAND, FLAT_CELL_RATIO};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "lattice basis";

/// A basis of a lattice: `N` edge vectors, the columns of a Cartesian matrix, of finite entries and
/// not degenerate (the ratio of the determinant to the product of the edge lengths, V/(abc), above
/// [`FLAT_CELL_RATIO`], as for a cell given by its parameters). A lattice of two or three
/// dimensions has infinitely many bases (ITA 2016 § 1.3.2.1, p. 22); the value holds one of them,
/// and its questions (the metric, directions, faces, the Bravais group) are asked in that basis.
/// `N` is 1, 2 or 3; another `N` is refused when the program is built:
///
/// ```compile_fail
/// use symcrys::Matrix;
/// use symcrys::lattices::LatticeBasis;
/// let _ = LatticeBasis::new(Matrix::<f64, 4>::identity());
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatticeBasis<const N: usize> {
    basis: Matrix<f64, N>,
}

/// The angles of a cell in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[allow(clippy::struct_field_names)]
pub struct CellAngles {
    /// The angle between b and c.
    pub alpha: f64,
    /// The angle between a and c.
    pub beta: f64,
    /// The angle between a and b.
    pub gamma: f64,
}

/// The parameters of a cell: edge lengths and angles in degrees.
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
    /// The angle between b and c.
    pub alpha: f64,
    /// The angle between a and c.
    pub beta: f64,
    /// The angle between a and b.
    pub gamma: f64,
}

/// The parameters of a cell of the plane: edge lengths and the angle in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct PlaneCellParameters {
    /// The length of a.
    pub a: f64,
    /// The length of b.
    pub b: f64,
    /// The angle between a and b.
    pub gamma: f64,
}

impl PlaneCellParameters {
    /// The lattice basis of the cell of the plane: a along x, b at the angle γ from it with y > 0;
    /// a = (a, 0), b = (b cos γ, b sin γ): the section z = 0 of the frame of a cell of space
    /// with α = β = 90° ([`CellParameters::lattice_basis`]).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a parameter that is not finite; [`Error::InvalidInput`] for an
    /// edge length that is not positive or a γ outside (0°, 180°) or with sin γ at most
    /// [`FLAT_CELL_RATIO`]; [`Error::OutOfRange`] for an entry or an edge length of the basis
    /// beyond the range of `f64`; [`Error::Singular`] for a basis that [`LatticeBasis::new`] refuses as
    /// degenerate, which a γ can give near the bound, or farther inside it where an entry of the
    /// basis is subnormal, wherever the rounding of the entries makes the basis flatter than the
    /// angle.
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

    /// Whether the angles belong to a cell: each between 0° and 180°, and the axes not in one plane
    /// (V/(abc) above [`FLAT_CELL_RATIO`]). The angles alone decide it: a cell whose angles lie
    /// near the bound, or farther inside it where an entry of the basis is subnormal, can still be
    /// refused by [`CellParameters::lattice_basis`], where the rounding of the entries of the basis
    /// computed from them makes it flatter than the angles and [`LatticeBasis::new`] refuses it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an angle that is not finite.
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
    /// The lattice basis of the cell: a along x, b in the xy plane (y > 0), c towards +z, so that
    /// z ∥ c*; a = (a, 0, 0), b = (b cos γ, b sin γ, 0), c = c (cos β, q, √(sin²β − q²)) with
    /// q = (cos α − cos β cos γ)/sin γ, whose z component is c·V/(abc)/sin γ. Where α = γ = 90°,
    /// c is c (cos β, 0, sin β) with the sine and cosine of β, and where α = β = 90° it is
    /// (0, 0, c), exactly.
    ///
    /// This is the Cartesian system of ITC Vol. B, 3rd ed. (2008), § 1.1.5.2, eqs.
    /// (1.1.5.12)–(1.1.5.14), p. 8, with the vector a of the direct lattice along e₁ and the
    /// vector c* of the reciprocal lattice along e₂: x = e₁, y = −e₃, z = e₂.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a parameter that is not finite; [`Error::InvalidInput`] for an
    /// edge length that is not positive or angles that give no cell ([`CellAngles::is_cell`]);
    /// [`Error::OutOfRange`] for an entry or an edge length of the basis beyond the range of
    /// `f64`; [`Error::Singular`] for a basis that [`LatticeBasis::new`] refuses as degenerate, which
    /// angles can give near the bound, or farther inside it where an entry of the basis is
    /// subnormal, wherever the rounding of the entries makes the basis flatter than the angles.
    pub fn lattice_basis(&self) -> Result<LatticeBasis<3>> {
        crate::error::named("CellParameters::lattice_basis", || {
            LatticeBasis::<3>::from_parameters(self)
        })
    }

    /// The angles.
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
    /// The lattice basis whose columns are the edge vectors.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] for an edge
    /// longer than `f64::MAX`; [`Error::Singular`] for a degenerate basis, whose ratio of the
    /// determinant to the product of the edge lengths is at most [`FLAT_CELL_RATIO`].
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

    /// The basis, the edge vectors as columns.
    #[must_use]
    pub const fn basis(&self) -> &Matrix<f64, N> {
        &self.basis
    }

    fn ext_basis(&self) -> [[Ext; N]; N] {
        self.basis.rows().map(|row| row.map(Ext::new))
    }

    /// The metric tensor `G = AᵀA`, `g_ij = a_i · a_j`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] for an entry beyond `f64::MAX`, or the square of an edge length below
    /// the smallest subnormal number.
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

    /// The reciprocal basis `A⁻ᵀ`, its edge vectors `a*_j` as columns with `a_i · a*_j = δ_ij`.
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

    /// The Cartesian unit vector of the direction `uvw`, A·uvw normalised: of a lattice direction
    /// [`Uvw`](crate::Uvw), or of a vector by its coefficients in the basis, exact or in floating
    /// point ([`DirectVector`]). The coefficients are taken as `f64`, an index or a fraction
    /// correctly rounded (an index exactly below 2⁵³ in magnitude).
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coefficient in floating point that is not finite;
    /// [`Error::ZeroVector`] for the zero vector.
    pub fn direction<U: DirectVector<N>>(&self, uvw: U) -> Result<Vector<f64, N>> {
        crate::error::named("LatticeBasis::direction", || {
            let operation = OPERATION;
            let u = ext(&uvw.to_f64(), operation)?;
            let a = self.ext_basis();
            unit_ext(std::array::from_fn(|i| dot_ext(&a[i], &u)), operation)
        })
    }

    /// The Cartesian unit normal of the face `hkl`, A⁻ᵀ·hkl normalised: of the Miller indices of a
    /// face [`Hkl`](crate::Hkl), or of a vector by its coefficients in the reciprocal basis, exact
    /// or in floating point ([`ReciprocalVector`]), taken as `f64` as by
    /// [`direction`](Self::direction). Its direction is the cofactor matrix of A applied to `hkl`,
    /// whatever the scale of the basis.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coefficient in floating point that is not finite;
    /// [`Error::ZeroVector`] for the zero vector.
    pub fn face_normal<H: ReciprocalVector<N>>(&self, hkl: H) -> Result<Vector<f64, N>> {
        crate::error::named("LatticeBasis::face_normal", || {
            let operation = OPERATION;
            let h = ext(&hkl.to_f64(), operation)?;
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
            unit_ext(normal, operation)
        })
    }

    /// The angle in degrees between the directions `u` and `v`, each a lattice direction or a
    /// vector by its coefficients in the basis ([`DirectVector`]), as
    /// [`direction`](Self::direction) takes them.
    ///
    /// In a basis of the catalogue, the basis of a setting
    /// ([`Setting::lattice_basis`](crate::Setting::lattice_basis)) or one equal to it entry by
    /// entry, whose metric G is rational, the angle between two exact vectors (lattice directions
    /// or vectors of rational coefficients) is exact where it is a multiple of 30° or 45°: there
    /// cos²θ = (u·Gv)²/((u·Gu)(v·Gv)), computed exactly, is 0, 1/4, 1/2, 3/4 or 1. Elsewhere it is
    /// computed in floating point.
    ///
    /// ```
    /// use symcrys::Uvw;
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// // Hexagonal axes: a + b and b − a are perpendicular, a and b at 120°.
    /// let hexagonal = CrystalClass::_32.standard_setting().lattice_basis();
    /// assert_eq!(hexagonal.angle_between_directions(Uvw([1, 1, 0]), Uvw([-1, 1, 0])), Ok(90.0));
    /// assert_eq!(hexagonal.angle_between_directions(Uvw([1, 0, 0]), Uvw([0, 1, 0])), Ok(120.0));
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coefficient in floating point that is not finite;
    /// [`Error::ZeroVector`] for a zero vector.
    pub fn angle_between_directions<U: DirectVector<N>, V: DirectVector<N>>(
        &self,
        u: U,
        v: V,
    ) -> Result<f64> {
        crate::error::named("LatticeBasis::angle_between_directions", || {
            if let Some(angle) = self.exact_angle(
                ExactMetric::direct,
                || u.exact().map(|x| x.0),
                || v.exact().map(|x| x.0),
            ) {
                return Ok(angle);
            }
            Ok(angle(&self.direction(u)?, &self.direction(v)?))
        })
    }

    /// The angle in degrees between the normals of the faces `h1` and `h2`, each the Miller
    /// indices of a face or a vector by its coefficients in the reciprocal basis
    /// ([`ReciprocalVector`]), as [`face_normal`](Self::face_normal) takes them: 180° minus the
    /// interior dihedral angle of two faces.
    ///
    /// In a basis of the catalogue, whose reciprocal metric G⁻¹ is rational, the angle between two
    /// exact vectors (Miller indices or vectors of rational coefficients) is exact where it is a
    /// multiple of 30° or 45°, as for [`angle_between_directions`](Self::angle_between_directions).
    ///
    /// ```
    /// use symcrys::Hkl;
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// // Hexagonal axes: the faces (10-10) and (01-10) at 60°, (11-20) and (10-10) at 30°.
    /// let hexagonal = CrystalClass::_32.standard_setting().lattice_basis();
    /// assert_eq!(hexagonal.angle_between_faces(Hkl([1, 0, 0]), Hkl([0, 1, 0])), Ok(60.0));
    /// assert_eq!(hexagonal.angle_between_faces(Hkl([1, 1, 0]), Hkl([1, 0, 0])), Ok(30.0));
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coefficient in floating point that is not finite;
    /// [`Error::ZeroVector`] for a zero vector.
    pub fn angle_between_faces<H1: ReciprocalVector<N>, H2: ReciprocalVector<N>>(
        &self,
        h1: H1,
        h2: H2,
    ) -> Result<f64> {
        crate::error::named("LatticeBasis::angle_between_faces", || {
            if let Some(angle) = self.exact_angle(
                ExactMetric::reciprocal,
                || h1.exact().map(|x| x.0),
                || h2.exact().map(|x| x.0),
            ) {
                return Ok(angle);
            }
            Ok(angle(&self.face_normal(h1)?, &self.face_normal(h2)?))
        })
    }

    /// The angle in degrees between `u` and `v` in the exact metric that `metric` takes of the
    /// basis, where the basis is one of the catalogue and has it ([`exact_metric_of`]), `u` and `v`
    /// are exact, and the angle is a multiple of 30° or 45° ([`special_angle`]); none otherwise,
    /// where the angle is computed in floating point. A fast path of the kind `GUIDE.md` §4 ("No
    /// duplicates") calls a lookup: the test
    /// `angles_in_the_bases_of_the_catalogue_are_those_of_floating_point_or_exact` holds it equal
    /// to the computation in floating point within its rounding, and the same bits where it does
    /// not apply.
    fn exact_angle(
        &self,
        metric: fn(&ExactMetric) -> &[BigFraction],
        u: impl FnOnce() -> Option<[BigFraction; N]>,
        v: impl FnOnce() -> Option<[BigFraction; N]>,
    ) -> Option<f64> {
        // The lookup first: a basis of a caller is answered by it without making the vectors exact.
        let exact = exact_metric_of(&self.basis)?;
        special_angle(metric(exact), &u()?, &v()?)
    }

    /// The angle in degrees between the edges `i` and `j`, exact where the metric is
    /// ([`exact_angle`](Self::exact_angle)).
    fn angle_between_edges(&self, i: usize, j: usize) -> f64 {
        let edge = |k: usize| {
            move || {
                Some(std::array::from_fn(|l| {
                    BigFraction::of(if l == k {
                        Rational::ONE
                    } else {
                        Rational::ZERO
                    })
                }))
            }
        };
        self.exact_angle(ExactMetric::direct, edge(i), edge(j))
            .unwrap_or_else(|| angle(&self.edge_unit(i), &self.edge_unit(j)))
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

/// The angle in degrees between two unit vectors, from the arc tangent of the length of their
/// cross product (in the plane, its magnitude) and their dot product: exactly 0° for equal
/// vectors, 90° for orthogonal ones and 180° for opposite ones.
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
    /// The lattice basis of a cell, as [`CellParameters::lattice_basis`] gives it.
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
        let mut basis = [[0.0; 3]; 3];
        for (row, out) in entries.iter().zip(&mut basis) {
            for (x, o) in row.iter().zip(out.iter_mut()) {
                *o = x.to_f64(operation)?;
            }
        }
        Self::checked(Matrix::new(basis), operation)
    }

    /// The parameters of the cell: edge lengths and angles in degrees, independent of the
    /// orientation and the handedness of the basis. The angles are those between the directions of
    /// the edges, exact at the multiples of 30° and 45° in a basis of the catalogue
    /// ([`angle_between_directions`](Self::angle_between_directions)).
    #[must_use]
    pub fn parameters(&self) -> CellParameters {
        CellParameters {
            a: self.edge_length(0),
            b: self.edge_length(1),
            c: self.edge_length(2),
            alpha: self.angle_between_edges(1, 2),
            beta: self.angle_between_edges(0, 2),
            gamma: self.angle_between_edges(0, 1),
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
        let mut basis = [[0.0; 2]; 2];
        for (row, out) in entries.iter().zip(&mut basis) {
            for (x, o) in row.iter().zip(out.iter_mut()) {
                *o = x.to_f64(operation)?;
            }
        }
        Self::checked(Matrix::new(basis), operation)
    }

    /// The parameters of the cell: edge lengths and the angle in degrees. The angle is that
    /// between the directions of the edges, exact at the multiples of 30° and 45° in a basis of
    /// the catalogue ([`angle_between_directions`](Self::angle_between_directions)).
    #[must_use]
    pub fn parameters(&self) -> PlaneCellParameters {
        PlaneCellParameters {
            a: self.edge_length(0),
            b: self.edge_length(1),
            gamma: self.angle_between_edges(0, 1),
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
        // The cell of edges 1 has the basis of the hexagonal settings of the catalogue, entry by
        // entry, and with it their exact metric: its angles at 120° and 60° are exact.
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

    /// The vectors of indices from −3 to 3, not zero.
    fn indices<const N: usize>() -> Vec<[i64; N]> {
        let mut all = vec![[0; N]];
        for i in 0..N {
            all = all
                .into_iter()
                .flat_map(|v| {
                    (-3..=3).map(move |x| {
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

    /// The angles between directions and between faces of indices from −3 to 3 in a basis, on
    /// both sides of the switch to the exact path: each is the angle computed in floating point,
    /// the same bits, or a multiple of 30° or 45° within 10⁻¹² of it, the rounding of the
    /// computation in floating point; and an angle of floating point within 10⁻⁹ of a multiple of
    /// 30° or 45° is that multiple, exactly, where the metric is exact, so that no such angle is
    /// missed. Exact vectors of fractions, the halves of the indices, give the same angles;
    /// vectors in floating point the angle of floating point. The number of exact angles.
    fn check_angles<const N: usize>(basis: &LatticeBasis<N>, exact: bool) -> usize {
        const SPECIAL: [f64; 9] = [0.0, 30.0, 45.0, 60.0, 90.0, 120.0, 135.0, 150.0, 180.0];
        let half = |v: [i64; N]| Vector::new(v.map(|x| Rational::new(x, 2).unwrap()));
        #[allow(clippy::cast_precision_loss)] // indices from −3 to 3, exact
        let float = |v: [i64; N]| Vector::new(v.map(|x| x as f64));
        let all = indices::<N>();
        let mut exact_angles = 0;
        for (k, &u) in all.iter().enumerate() {
            for &v in &all[k..] {
                for faces in [false, true] {
                    let (found, of_halves, of_floats, plain) = if faces {
                        (
                            basis.angle_between_faces(Hkl(u), Hkl(v)).unwrap(),
                            basis.angle_between_faces(half(u), half(v)).unwrap(),
                            basis.angle_between_faces(float(u), float(v)).unwrap(),
                            angle(
                                &basis.face_normal(Hkl(u)).unwrap(),
                                &basis.face_normal(Hkl(v)).unwrap(),
                            ),
                        )
                    } else {
                        (
                            basis.angle_between_directions(Uvw(u), Uvw(v)).unwrap(),
                            basis.angle_between_directions(half(u), half(v)).unwrap(),
                            basis.angle_between_directions(float(u), float(v)).unwrap(),
                            angle(
                                &basis.direction(Uvw(u)).unwrap(),
                                &basis.direction(Uvw(v)).unwrap(),
                            ),
                        )
                    };
                    let case = format!("{u:?} {v:?} faces {faces}: {found} against {plain}");
                    assert_eq!(found.to_bits(), of_halves.to_bits(), "{case}");
                    assert_eq!(of_floats.to_bits(), plain.to_bits(), "{case}");
                    let near = SPECIAL.iter().find(|&&s| (plain - s).abs() <= 1e-9);
                    if found.to_bits() == plain.to_bits() {
                        // Not changed: where the metric is exact, no special angle is missed.
                        assert!(!exact || near.is_none_or(|&s| s == plain), "{case}");
                    } else {
                        assert!(exact, "{case}");
                        assert!(SPECIAL.contains(&found), "{case}");
                        assert!((found - plain).abs() <= 1e-12, "{case}");
                        exact_angles += 1;
                    }
                    if exact && near.is_some() {
                        assert_eq!(Some(&found), near, "{case}");
                    }
                }
            }
        }
        exact_angles
    }

    /// Every pair of vectors of indices from −3 to 3 in each basis of the catalogue (the
    /// orthonormal bases of one, two and three dimensions, the hexagonal bases of two and three
    /// and the rhombohedral one), and in bases of a caller that are none of them, whose angles
    /// are those of floating point.
    #[test]
    fn angles_in_the_bases_of_the_catalogue_are_those_of_floating_point_or_exact() {
        use crate::catalogue::{CrystalClass, LinePointGroup, PlanePointGroup, PointGroupKey};
        fn bases<K: PointGroupKey + crate::cartesian::CartesianFamily<N, T>, const N: usize, T>()
        -> Vec<LatticeBasis<N>>
        where
            T: crate::op::TimeReversal,
        {
            let mut bases: Vec<LatticeBasis<N>> = Vec::new();
            for &key in K::ALL {
                for &s in K::settings_of(key) {
                    let b = s.lattice_basis::<N, T>();
                    if !bases.contains(&b) {
                        bases.push(b);
                    }
                }
            }
            bases
        }
        let space = bases::<CrystalClass, 3, _>();
        let plane = bases::<PlanePointGroup, 2, _>();
        let line = bases::<LinePointGroup, 1, _>();
        assert_eq!((space.len(), plane.len(), line.len()), (3, 2, 1));
        let mut exact = 0;
        for b in &space {
            assert!(exact_metric_of(b.basis()).is_some());
            exact += check_angles(b, true);
        }
        for b in &plane {
            assert!(exact_metric_of(b.basis()).is_some());
            exact += check_angles(b, true);
        }
        for b in &line {
            exact += check_angles(b, true);
        }
        assert!(exact > 0);
        // The hexagonal cell of other edges, and a cell of space nearly hexagonal: no exact metric,
        // the angles of floating point.
        let scaled = CellParameters {
            a: 2.0,
            b: 2.0,
            c: 3.0,
            alpha: 90.0,
            beta: 90.0,
            gamma: 120.0,
        }
        .lattice_basis()
        .unwrap();
        assert!(exact_metric_of(scaled.basis()).is_none());
        assert_eq!(check_angles(&scaled, false), 0);
        let plane_scaled = PlaneCellParameters {
            a: 3.0,
            b: 3.0,
            gamma: 120.0,
        }
        .lattice_basis()
        .unwrap();
        assert!(exact_metric_of(plane_scaled.basis()).is_none());
        assert_eq!(check_angles(&plane_scaled, false), 0);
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
