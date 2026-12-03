//! The Cartesian operations of the settings of the catalogue, R = B·W·B⁻¹ with the basis B of the
//! setting in the frame of symcrys (`docs/conventions.md`, "Cartesian frame"): x ∥ a, y ∥ b,
//! z ∥ c for every family but the hexagonal one, where x ∥ a, z ∥ c and b lies at 120° from a;
//! rhombohedral axes are the obverse ones of that hexagonal cell. Computed exactly in ℚ(√3) and
//! then converted.

use super::operation::CartesianOp;
use crate::catalogue::{
    Cache, CrystalClass, CrystalSystem, LatticeAxes, MagneticPointGroup, Setting,
};
use crate::lattice::rhombohedral_change;
use crate::math::{Matrix, Rational};
use crate::op::{Magnetic, PointOp, TimeReversal};

const SMALL: &str = "the operations of a point group have small entries";

/// A number a + b√3, a and b rational.
#[derive(Clone, Copy)]
struct Surd {
    a: Rational,
    b: Rational,
}

impl Surd {
    fn new(a: (i64, i64), b: (i64, i64)) -> Self {
        let r = |(n, d)| Rational::new(n, d).expect(SMALL);
        Self { a: r(a), b: r(b) }
    }

    fn add(self, o: Self) -> Self {
        Self {
            a: self.a.checked_add(o.a).expect(SMALL),
            b: self.b.checked_add(o.b).expect(SMALL),
        }
    }

    fn mul(self, o: Self) -> Self {
        let three = Rational::integer(3).expect(SMALL);
        let m = |x: Rational, y: Rational| x.checked_mul(y).expect(SMALL);
        Self {
            a: self
                .a
                .checked_mul(o.a)
                .expect(SMALL)
                .checked_add(m(m(self.b, o.b), three))
                .expect(SMALL),
            b: m(self.a, o.b).checked_add(m(self.b, o.a)).expect(SMALL),
        }
    }

    /// The value; the entries of a hexagonal rotation are rational or a rational multiple of √3.
    fn to_f64(self) -> f64 {
        let sqrt_3 = 3.0_f64.sqrt();
        match (self.a.is_zero(), self.b.is_zero()) {
            (_, true) => self.a.to_f64(),
            (true, false) => self.b.to_f64() * sqrt_3,
            (false, false) => self.a.to_f64() + self.b.to_f64() * sqrt_3,
        }
    }
}

/// A 3×3 matrix of numbers of ℚ(√3).
type SurdMatrix = [[Surd; 3]; 3];

fn product(p: &SurdMatrix, q: &SurdMatrix) -> SurdMatrix {
    let zero = Surd::new((0, 1), (0, 1));
    std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..3).fold(zero, |s, k| s.add(p[i][k].mul(q[k][j]))))
    })
}

/// The hexagonal basis B = [[1, −1/2, 0], [0, √3/2, 0], [0, 0, 1]], columns a, b, c.
fn hexagonal_basis() -> SurdMatrix {
    let zero = Surd::new((0, 1), (0, 1));
    let one = Surd::new((1, 1), (0, 1));
    [
        [one, Surd::new((-1, 2), (0, 1)), zero],
        [zero, Surd::new((0, 1), (1, 2)), zero],
        [zero, zero, one],
    ]
}

/// B·W·B⁻¹ for the hexagonal basis B, B⁻¹ = [[1, √3/3, 0], [0, 2√3/3, 0], [0, 0, 1]].
fn hexagonal(w: &[[i64; 3]; 3]) -> Matrix<f64, 3> {
    let zero = Surd::new((0, 1), (0, 1));
    let one = Surd::new((1, 1), (0, 1));
    let b = hexagonal_basis();
    let b_inverse = [
        [one, Surd::new((0, 1), (1, 3)), zero],
        [zero, Surd::new((0, 1), (2, 3)), zero],
        [zero, zero, one],
    ];
    let w = w.map(|row| row.map(|x| Surd::new((x, 1), (0, 1))));
    Matrix::new(product(&product(&b, &w), &b_inverse).map(|row| row.map(Surd::to_f64)))
}

/// The basis B of a setting with the given system and axes in the frame, columns a, b, c: the
/// identity, but the hexagonal basis for the hexagonal family and, with rhombohedral axes, the
/// obverse rhombohedral basis in that hexagonal cell, B·P with P the rhombohedral basis in the
/// hexagonal one (`a_R` = (2a + b + c)/3, `b_R` = (−a + b + c)/3, `c_R` = (−a − 2b + c)/3).
fn lattice_basis(system: CrystalSystem, axes: Option<LatticeAxes>) -> Matrix<f64, 3> {
    if !matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal) {
        return Matrix::identity();
    }
    let b = hexagonal_basis();
    let basis = if axes == Some(LatticeAxes::Rhombohedral) {
        let (_, p3) = rhombohedral_change();
        let p = p3.map(|row| row.map(|x| Surd::new((x, 3), (0, 1))));
        product(&b, &p)
    } else {
        b
    };
    Matrix::new(basis.map(|row| row.map(Surd::to_f64)))
}

/// The Cartesian operations of a setting with the given system and axes.
fn cartesian<T: TimeReversal>(
    operations: &[PointOp<3, T>],
    system: CrystalSystem,
    axes: Option<LatticeAxes>,
) -> Box<[CartesianOp<T>]> {
    let hexagonal_family = matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal);
    let change = (axes == Some(LatticeAxes::Rhombohedral)).then(rhombohedral_change);
    operations
        .iter()
        .map(|op| {
            let w = *op.linear_part().rows();
            let matrix = match (hexagonal_family, change) {
                (false, _) => Matrix::new(w.map(|row| {
                    row.map(|x| {
                        #[allow(clippy::cast_precision_loss)]
                        let v = x as f64;
                        v
                    })
                })),
                (true, None) => hexagonal(&w),
                (true, Some((q, p3))) => {
                    // W in the hexagonal basis: P·W·Q = (3P·W·Q)/3.
                    let m = Matrix::new(p3)
                        .checked_mul(&Matrix::new(w))
                        .and_then(|m| m.checked_mul(&Matrix::new(q)))
                        .expect(SMALL);
                    hexagonal(&m.rows().map(|row| {
                        row.map(|x| {
                            assert_eq!(x % 3, 0, "the operations keep the hexagonal lattice");
                            x / 3
                        })
                    }))
                }
            };
            CartesianOp::new(matrix, op.time_reversal()).expect("the entries are finite")
        })
        .collect()
}

static CLASSES: Cache<CrystalClass, Settings<crate::op::NonMagnetic>> = Cache::new();
/// The Cartesian operations of each setting of a group.
type Settings<T> = Box<[Box<[CartesianOp<T>]>]>;

static MAGNETIC: Cache<MagneticPointGroup, Settings<Magnetic>> = Cache::new();

impl Setting<CrystalClass> {
    /// The operations as Cartesian matrices R = B·W·B⁻¹ in the frame of symcrys, in the order of
    /// [`operations`](Self::operations): x ∥ a, y ∥ b, z ∥ c, but for hexagonal axes b at 120°
    /// from a in the plane z = 0, and rhombohedral axes the obverse ones of that hexagonal cell,
    /// whose Cartesian operations they share (symcrys `docs/conventions.md`, "Cartesian frame").
    #[must_use]
    pub fn cartesian_operations(self) -> &'static [CartesianOp] {
        let all = CLASSES.get(self.key(), |class| {
            class
                .settings()
                .iter()
                .map(|s| cartesian(s.operations(), class.crystal_system(), s.axes()))
                .collect()
        });
        &all[self.index() - 1]
    }

    /// The lattice basis B of the setting in the frame of symcrys, its columns the basis vectors a,
    /// b, c of the cell of unit edges a = c = 1, so that R = B·W·B⁻¹ for every operation (symcrys
    /// `docs/conventions.md`, "Cartesian frame"): the identity, but for hexagonal axes [[1, −1/2,
    /// 0], [0, √3/2, 0], [0, 0, 1]] and for rhombohedral axes the obverse basis `a_R` = (2a + b +
    /// c)/3, `b_R` = (−a + b + c)/3, `c_R` = (−a − 2b + c)/3 of that hexagonal cell (ITA 2016 Table
    /// 1.5.1.1, p. 78). For the monoclinic and triclinic classes it is the basis in which their
    /// operations are taken, a, b, c along x, y, z; the basis of a crystal's own cell is
    /// [`CellParameters::lattice`](crate::lattice::CellParameters::lattice). Computed exactly in
    /// ℚ(√3), each entry rounded once.
    ///
    /// ```
    /// use symcrys_next::catalogue::{CrystalClass, LatticeAxes};
    ///
    /// let b = CrystalClass::_3.setting_with_axes(LatticeAxes::Hexagonal)?.lattice_basis();
    /// assert_eq!(b.rows()[0], [1.0, -0.5, 0.0]);
    /// assert_eq!(b.rows()[1][1], 3.0_f64.sqrt() / 2.0);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    #[must_use]
    pub fn lattice_basis(self) -> Matrix<f64, 3> {
        lattice_basis(self.key().crystal_system(), self.axes())
    }
}

impl Setting<MagneticPointGroup> {
    /// The operations as Cartesian matrices, as for the crystal classes, with their time reversal.
    #[must_use]
    pub fn cartesian_operations(self) -> &'static [CartesianOp<Magnetic>] {
        let all = MAGNETIC.get(self.key(), |group| {
            group
                .settings()
                .iter()
                .map(|s| cartesian(s.operations(), group.crystal_system(), s.axes()))
                .collect()
        });
        &all[self.index() - 1]
    }

    /// The lattice basis B of the setting, that of the crystal class in its setting
    /// ([`Setting::<CrystalClass>::lattice_basis`](crate::catalogue::Setting::lattice_basis)).
    #[must_use]
    pub fn lattice_basis(self) -> Matrix<f64, 3> {
        lattice_basis(self.key().crystal_system(), self.axes())
    }
}
