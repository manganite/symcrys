//! The Cartesian operations of the settings of the catalogue, R = B·W·B⁻¹ with the basis B of the
//! setting in the Cartesian frame of the crate (`docs/conventions.md`, "Cartesian frame"):
//! x ∥ a, y ∥ b, z ∥ c for every family but the hexagonal one, where x ∥ a, z ∥ c and b lies at
//! 120° from a; rhombohedral axes are the obverse ones of that hexagonal cell. Computed exactly in
//! ℚ(√3) and then converted.

use super::operation::CartesianOp;
use crate::catalogue::{
    Cache, CrystalClass, CrystalSystem, LatticeAxes, MagneticPointGroup, Setting,
};
use crate::lattice::rhombohedral_change;
use crate::math::exact::BigFraction;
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

    /// The value. The entries of a hexagonal rotation and of the hexagonal and rhombohedral bases
    /// are rational or a rational multiple b√3 of √3, and these are correctly rounded: b√3 as the
    /// square root of 3b², computed exactly, with the sign of b.
    fn to_f64(self) -> f64 {
        match (self.a.is_zero(), self.b.is_zero()) {
            (_, true) => self.a.to_f64(),
            (true, false) => {
                let b = BigFraction::of(self.b);
                let three = BigFraction::of(Rational::integer(3).expect(SMALL));
                let magnitude = b.mul(&b).mul(&three).sqrt_to_f64();
                if self.b < Rational::ZERO {
                    -magnitude
                } else {
                    magnitude
                }
            }
            (false, false) => self.a.to_f64() + self.b.to_f64() * 3.0_f64.sqrt(),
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
) -> Box<[CartesianOp<3, T>]> {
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

/// The Cartesian operations of each setting of a group.
type Settings<T> = Box<[Box<[CartesianOp<3, T>]>]>;

static CLASSES: Cache<CrystalClass, Settings<crate::op::NonMagnetic>> = Cache::new();

static MAGNETIC: Cache<MagneticPointGroup, Settings<Magnetic>> = Cache::new();

impl Setting<CrystalClass> {
    /// The operations as Cartesian matrices R = B·W·B⁻¹ in the Cartesian frame of the crate, in the
    /// order of [`operations`](Self::operations): x ∥ a, y ∥ b, z ∥ c, but for hexagonal axes b
    /// at 120° from a in the plane z = 0, and rhombohedral axes the obverse ones of that hexagonal
    /// cell, whose Cartesian operations they share (`docs/conventions.md`, "Cartesian frame").
    #[must_use]
    pub fn cartesian_operations(self) -> &'static [CartesianOp<3>] {
        let all = CLASSES.get(self.key(), |class| {
            class
                .settings()
                .iter()
                .map(|s| cartesian(s.operations(), class.crystal_system(), s.axes()))
                .collect()
        });
        &all[self.index() - 1]
    }

    /// The lattice basis B of the setting in the Cartesian frame of the crate, its columns the
    /// basis vectors a, b, c, so that R = B·W·B⁻¹ for every operation (`docs/conventions.md`,
    /// "Cartesian frame"). It is the identity, but for hexagonal axes the hexagonal basis
    /// [[1, −1/2, 0], [0, √3/2, 0], [0, 0, 1]] of the cell of edges a = c = 1, and for rhombohedral
    /// axes the obverse basis of that hexagonal cell (ITA 2016 Table 1.5.1.1, p. 78), its columns
    /// `a_R` = (2a + b + c)/3, `b_R` = (−a + b + c)/3 and `c_R` = (−a − 2b + c)/3 of length 2/3.
    /// For the monoclinic and triclinic classes it is the basis in which their operations are
    /// taken, a, b, c along x, y, z; the basis of a crystal's own cell is
    /// [`CellParameters::lattice`](crate::lattice::CellParameters::lattice). Computed exactly in
    /// ℚ(√3); each entry is the correctly rounded value of the exact one.
    ///
    /// ```
    /// use symcrys_next::crystal_classes::{CrystalClass, LatticeAxes};
    ///
    /// let b = CrystalClass::_3.setting_with_axes(LatticeAxes::Hexagonal)?.lattice_basis();
    /// assert_eq!(b.rows()[0], [1.0, -0.5, 0.0]);
    /// assert_eq!(b.rows()[1][1], 3.0_f64.sqrt() / 2.0);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// It is asked of a setting of a class; a crystal family has none, so the call does not
    /// compile:
    ///
    /// ```compile_fail
    /// use symcrys_next::crystal_classes::CrystalFamily;
    /// let _ = CrystalFamily::Hexagonal.lattice_basis();
    /// ```
    #[must_use]
    pub fn lattice_basis(self) -> Matrix<f64, 3> {
        lattice_basis(self.key().crystal_system(), self.axes())
    }
}

impl Setting<MagneticPointGroup> {
    /// The operations as Cartesian matrices, as for the crystal classes, with their time reversal.
    #[must_use]
    pub fn cartesian_operations(self) -> &'static [CartesianOp<3, Magnetic>] {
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
        self.class_setting().lattice_basis()
    }
}

#[cfg(test)]
mod tests {
    use super::{LatticeAxes, Surd, hexagonal_basis, product};
    use crate::catalogue::CrystalClass;
    use crate::math::Rational;
    use crate::math::exact::BigFraction;
    use std::cmp::Ordering;

    #[test]
    fn every_entry_of_a_basis_is_rational_or_a_multiple_of_root_3_correctly_rounded() {
        let (_, p3) = crate::lattice::rhombohedral_change();
        let p = p3.map(|row| row.map(|x| Surd::new((x, 3), (0, 1))));
        let mut checked = 0;
        for basis in [hexagonal_basis(), product(&hexagonal_basis(), &p)] {
            for entry in basis.iter().flatten() {
                assert!(entry.a.is_zero() || entry.b.is_zero());
                if entry.b.is_zero() {
                    continue;
                }
                // |v| is the correctly rounded √(3b²) where 3b² lies between the squares of the
                // midpoints between |v| and its neighbours, exactly.
                let v = entry.to_f64();
                assert_eq!(v < 0.0, entry.b < Rational::ZERO);
                let b = BigFraction::of(entry.b);
                let x = b
                    .mul(&b)
                    .mul(&BigFraction::of(Rational::integer(3).unwrap()));
                let m = v.abs();
                let half = BigFraction::of(Rational::new(1, 2).unwrap());
                let mid = |n: f64| {
                    BigFraction::from_f64(m)
                        .add(&BigFraction::from_f64(n))
                        .mul(&half)
                };
                let (low, high) = (mid(m.next_down()), mid(m.next_up()));
                assert_ne!(low.mul(&low).cmp_value(&x), Ordering::Greater, "{v}");
                assert_ne!(x.cmp_value(&high.mul(&high)), Ordering::Greater, "{v}");
                checked += 1;
            }
        }
        assert_eq!(checked, 1 + 3);
        let b = CrystalClass::_3
            .setting_with_axes(LatticeAxes::Rhombohedral)
            .unwrap()
            .lattice_basis();
        assert_eq!(b.rows()[1][2], -(3.0_f64.sqrt() / 3.0));
    }

    #[test]
    #[allow(clippy::needless_range_loop)] // rows and columns of matrices
    fn the_basis_carries_the_lattice_operations_onto_the_cartesian_ones() {
        use crate::catalogue::{CatalogueKey, MagneticPointGroup};
        // B·W = R·B for every operation of every setting.
        let check = |b: &crate::math::Matrix<f64, 3>, w: &[[i64; 3]; 3], r: &[[f64; 3]; 3]| {
            for (i, b_row) in b.rows().iter().enumerate() {
                for j in 0..3 {
                    #[allow(clippy::cast_precision_loss)]
                    let bw: f64 = (0..3).map(|k| b_row[k] * w[k][j] as f64).sum();
                    let rb: f64 = (0..3).map(|k| r[i][k] * b.rows()[k][j]).sum();
                    assert!((bw - rb).abs() < 1e-14);
                }
            }
        };
        let mut settings = 0;
        for &c in CrystalClass::ALL {
            for s in c.settings() {
                for (op, r) in s.operations().iter().zip(s.cartesian_operations()) {
                    check(
                        &s.lattice_basis(),
                        op.linear_part().rows(),
                        r.matrix().rows(),
                    );
                }
                settings += 1;
            }
        }
        for &g in MagneticPointGroup::ALL {
            for s in g.settings() {
                assert_eq!(s.lattice_basis(), s.class_setting().lattice_basis());
                for (op, r) in s.operations().iter().zip(s.cartesian_operations()) {
                    check(
                        &s.lattice_basis(),
                        op.linear_part().rows(),
                        r.matrix().rows(),
                    );
                }
                settings += 1;
            }
        }
        assert_eq!(settings, 50 + 206);
    }
}
