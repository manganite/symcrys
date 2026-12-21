//! The change of basis of the point group of a caller's operations leads to the cell ITA prints for
//! a centred lattice: a crystal class in a primitive basis of the lattices I and F, and in the
//! primitive rhombohedral cell, has the conventional cell of ITA Table 1.5.1.1 (rows 7, 8 and 16,
//! pp. 77–78) as its smallest cell of the form of the standard setting; the operations of `31m`,
//! whose standard setting is `3m1`, have the change to the triple hexagonal cell H₁ (row 25, p. 79),
//! and in another basis of their lattice a triple hexagonal cell as the smallest cell.

mod common;

use common::markdown::{Document, Table};
use symcrys::crystal_classes::CrystalClass;
use symcrys::{AffineGroup, AffineOp, CoordinateChange, Matrix, NonMagnetic, Rational, Vector};

/// The first table of a transcription.
fn table(path: &str) -> Table {
    Document::parse(&common::read(path))
        .tables()
        .unwrap()
        .remove(0)
}

/// A matrix printed as "2/3 -1/3 -1/3; 1/3 1/3 -2/3; 1/3 1/3 1/3".
fn printed_matrix(cell: &str) -> Matrix<Rational, 3> {
    let rows: Vec<Vec<Rational>> = cell
        .split("; ")
        .map(|row| {
            row.split(' ')
                .map(|x| {
                    let (n, d) = x.split_once('/').unwrap_or((x, "1"));
                    Rational::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
                })
                .collect()
        })
        .collect();
    Matrix::new(std::array::from_fn(|i| std::array::from_fn(|j| rows[i][j])))
}

/// The columns of `a` and of `b` span one lattice: a⁻¹·b is an integer matrix of determinant ±1.
fn same_lattice(a: &Matrix<Rational, 3>, b: &Matrix<Rational, 3>) -> bool {
    a.inverse()
        .unwrap()
        .checked_mul(b)
        .unwrap()
        .to_integer()
        .is_ok_and(|m| m.is_unimodular())
}

#[test]
fn a_crystal_class_in_a_primitive_cell_of_a_centred_lattice_has_the_conventional_cell() {
    let t = table("references/itc/vol-a-2016-table-1.5.1.1.md");
    let row = |n: &str| t.rows.iter().find(|r| r[0] == n).expect("a printed row");
    let (p, q) = (t.column("P").unwrap(), t.column("Q").unwrap());
    // (row, class, the change of the conventional cell to the primitive one, the columns of the
    // conventional basis vectors in the primitive basis). Rows 7 and 8 lead from the conventional
    // cell to the primitive one, row 16 from the primitive rhombohedral cell to the hexagonal one.
    let cases = [
        (
            "7",
            CrystalClass::MBar3M,
            printed_matrix(&row("7")[p]),
            printed_matrix(&row("7")[q]),
        ),
        (
            "8",
            CrystalClass::MBar3M,
            printed_matrix(&row("8")[p]),
            printed_matrix(&row("8")[q]),
        ),
        (
            "16",
            CrystalClass::Bar3M,
            printed_matrix(&row("16")[q]),
            printed_matrix(&row("16")[p]),
        ),
        (
            "7",
            CrystalClass::_4OverMmm,
            printed_matrix(&row("7")[p]),
            printed_matrix(&row("7")[q]),
        ),
        (
            "8",
            CrystalClass::Mmm,
            printed_matrix(&row("8")[p]),
            printed_matrix(&row("8")[q]),
        ),
    ];
    for (number, class, primitive, conventional) in cases {
        let change = CoordinateChange::from_linear(primitive).unwrap();
        let ops: Vec<AffineOp<3>> = class
            .standard_setting()
            .operations()
            .iter()
            .map(|op| {
                let w = *op.transformed(&change).unwrap().linear_part();
                AffineOp::new(w, Vector::zero(), NonMagnetic).unwrap()
            })
            .collect();
        let found = AffineGroup::new(&ops).unwrap().point_group().unwrap();
        assert_eq!(found.key(), class, "row {number}");
        let cell = found.change_from_standard().inverse_linear_part();
        assert!(same_lattice(cell, &conventional), "row {number}: {cell:?}");
        assert_eq!(
            cell.det().unwrap(),
            conventional.det().unwrap().abs(),
            "row {number}"
        );
        for op in class.standard_setting().operations() {
            let carried = *op
                .transformed(found.change_from_standard())
                .unwrap()
                .linear_part();
            assert!(
                ops.iter().any(|o| *o.linear_part() == carried),
                "row {number}"
            );
        }
    }
}

#[test]
fn the_setting_31m_is_the_standard_setting_3m1_in_the_triple_hexagonal_cell() {
    let t = table("references/itc/vol-a-2016-table-1.5.1.1.md");
    let row = t.rows.iter().find(|r| r[0] == "25").expect("row 25");
    // Row 25: the hexagonal cell P → the triple hexagonal cell H₁; the columns of P are the basis
    // vectors of H₁ in the hexagonal basis.
    let h = printed_matrix(&row[t.column("P").unwrap()]);
    let class = CrystalClass::_3M;
    assert_eq!(class.standard_setting().symbol(), "3m1");
    let setting = class
        .settings()
        .iter()
        .find(|s| s.symbol() == "31m")
        .expect("the setting 31m");
    let linear = |change: &CoordinateChange<3>| -> Vec<AffineOp<3>> {
        setting
            .operations()
            .iter()
            .map(|op| {
                let w = *op.transformed(change).unwrap().linear_part();
                AffineOp::new(w, Vector::zero(), NonMagnetic).unwrap()
            })
            .collect()
    };
    // The operations of 31m themselves: the setting, with the change H₁ from 3m1.
    let found = AffineGroup::new(&linear(&CoordinateChange::identity()))
        .unwrap()
        .point_group()
        .unwrap();
    assert_eq!(found.setting(), Some(*setting));
    assert_eq!(found.change_from_standard().linear_part(), &h);
    assert_eq!(setting.change_from_standard(), found.change_from_standard());
    // 31m in another basis of its lattice, (a, a + b, c): no setting, and the smallest cell of the
    // form of 3m1 in that lattice, a triple hexagonal cell of three lattice points: the lattice of
    // H, the basis of 3m1 in that of 31m (rows 25 to 27 span one lattice), written in the skewed
    // basis.
    let skew = Matrix::new([[1, 1, 0], [0, 1, 0], [0, 0, 1]])
        .to_rational()
        .unwrap();
    let skewed = CoordinateChange::from_linear(skew).unwrap();
    let found = AffineGroup::new(&linear(&skewed))
        .unwrap()
        .point_group()
        .unwrap();
    assert_eq!(found.setting(), None);
    let cell = found.change_from_standard().inverse_linear_part();
    assert!(cell.to_integer().is_ok(), "{cell:?}");
    assert_eq!(cell.det().unwrap(), Rational::from(3));
    let h_skewed = skewed.inverse_linear_part().checked_mul(&h).unwrap();
    assert!(same_lattice(cell, &h_skewed), "{cell:?}");
}
