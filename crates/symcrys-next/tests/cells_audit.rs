//! Every cell of every Bravais lattice, all pairs: the basis vectors of a cell are vectors of its
//! lattice, a primitive cell spans the lattice, and the changes between cells compose, invert and
//! give the identity from a cell to itself.

use symcrys_next::lattice::{
    BodyCentredTetragonalCell, BravaisLattice, CellChoice, CentredCubicCell,
    CentredOrthorhombicCell, CoordinateChange, HexagonalCell, LatticeCell, MonoclinicCell,
    OrthorhombicSetting, PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis, cell_transformation,
};
use symcrys_next::math::Rational;

fn monoclinic() -> Vec<MonoclinicCell> {
    let mut out = Vec::new();
    for unique_axis in [UniqueAxis::A, UniqueAxis::B, UniqueAxis::C] {
        for cell_choice in [CellChoice::One, CellChoice::Two, CellChoice::Three] {
            out.push(MonoclinicCell {
                unique_axis,
                cell_choice,
            });
        }
    }
    out
}

fn centred_orthorhombic() -> Vec<CentredOrthorhombicCell> {
    OrthorhombicSetting::ALL
        .into_iter()
        .map(CentredOrthorhombicCell::Setting)
        .chain([CentredOrthorhombicCell::Primitive])
        .collect()
}

/// Every cell of a lattice.
fn cells(lattice: BravaisLattice) -> Vec<LatticeCell> {
    use BravaisLattice as L;
    match lattice {
        L::AP => vec![LatticeCell::AP],
        L::CP => vec![LatticeCell::CP],
        L::MP => monoclinic().into_iter().map(LatticeCell::MP).collect(),
        L::MS => monoclinic().into_iter().map(LatticeCell::MS).collect(),
        L::OP => OrthorhombicSetting::ALL.map(LatticeCell::OP).to_vec(),
        L::OS => OrthorhombicSetting::ALL.map(LatticeCell::OS).to_vec(),
        L::OI => centred_orthorhombic()
            .into_iter()
            .map(LatticeCell::OI)
            .collect(),
        L::OF => centred_orthorhombic()
            .into_iter()
            .map(LatticeCell::OF)
            .collect(),
        L::TP => [
            PrimitiveTetragonalCell::Conventional,
            PrimitiveTetragonalCell::C1,
            PrimitiveTetragonalCell::C2,
        ]
        .map(LatticeCell::TP)
        .to_vec(),
        L::TI => [
            BodyCentredTetragonalCell::Conventional,
            BodyCentredTetragonalCell::F1,
            BodyCentredTetragonalCell::F2,
            BodyCentredTetragonalCell::Primitive,
        ]
        .map(LatticeCell::TI)
        .to_vec(),
        L::HP => {
            use HexagonalCell as H;
            [
                H::Conventional,
                H::C1,
                H::C2,
                H::C3,
                H::H1,
                H::H2,
                H::H3,
                H::D1,
                H::D2,
            ]
            .map(LatticeCell::HP)
            .to_vec()
        }
        L::HR => {
            use RhombohedralCell as R;
            let mut out = vec![R::Rhombohedral];
            for r in [
                TripleHexagonalCell::R1,
                TripleHexagonalCell::R2,
                TripleHexagonalCell::R3,
            ] {
                for s in [RhombohedralSetting::Obverse, RhombohedralSetting::Reverse] {
                    out.push(R::Hexagonal(r, s));
                }
            }
            out.extend([R::C1, R::C2, R::C3, R::A1, R::A2, R::A3]);
            out.into_iter().map(LatticeCell::HR).collect()
        }
        L::CI => [CentredCubicCell::Conventional, CentredCubicCell::Primitive]
            .map(LatticeCell::CI)
            .to_vec(),
        L::CF => [CentredCubicCell::Conventional, CentredCubicCell::Primitive]
            .map(LatticeCell::CF)
            .to_vec(),
    }
}

/// The lattice points of the conventional cell of the standard setting, in sixths: the origin and
/// the centring vectors, the standard mS and oS cells C centred, hR with hexagonal axes obverse.
fn centrings(lattice: BravaisLattice) -> Vec<[i64; 3]> {
    use BravaisLattice as L;
    let mut points = vec![[0, 0, 0]];
    match lattice {
        L::MS | L::OS => points.push([3, 3, 0]),
        L::OI | L::TI | L::CI => points.push([3, 3, 3]),
        L::OF | L::CF => points.extend([[0, 3, 3], [3, 0, 3], [3, 3, 0]]),
        L::HR => points.extend([[4, 2, 2], [2, 4, 4]]),
        _ => {}
    }
    points
}

/// Whether a vector (in the conventional basis) is a vector of the lattice.
fn in_lattice(lattice: BravaisLattice, v: [Rational; 3]) -> bool {
    let sixths: Vec<i64> = v
        .iter()
        .map(|x| {
            let s = x.checked_mul(Rational::integer(6).unwrap()).unwrap();
            assert!(s.is_integer(), "{v:?}");
            s.numer()
        })
        .collect();
    centrings(lattice)
        .iter()
        .any(|c| (0..3).all(|i| (sixths[i] - c[i]).rem_euclid(6) == 0))
}

#[test]
fn the_basis_vectors_of_every_cell_are_vectors_of_its_lattice() {
    for lattice in BravaisLattice::ALL {
        for cell in cells(lattice) {
            assert_eq!(cell.lattice(), lattice);
            let b = cell.basis();
            for j in 0..3 {
                let column = std::array::from_fn(|i| b.get(i, j).unwrap());
                assert!(in_lattice(lattice, column), "{cell:?}, column {j}");
            }
            // A cell of the lattice holds a whole number of lattice points: n·|det B| is an integer
            // for the n points of the conventional cell, and 1 for a primitive cell.
            let n = i64::try_from(centrings(lattice).len()).unwrap();
            let points = b
                .det()
                .unwrap()
                .abs()
                .checked_mul(Rational::integer(n).unwrap())
                .unwrap();
            assert!(
                points.is_integer() && points.numer() >= 1,
                "{cell:?}: {points:?}"
            );
            let primitive = matches!(
                cell,
                LatticeCell::OI(CentredOrthorhombicCell::Primitive)
                    | LatticeCell::OF(CentredOrthorhombicCell::Primitive)
                    | LatticeCell::TI(BodyCentredTetragonalCell::Primitive)
                    | LatticeCell::CI(CentredCubicCell::Primitive)
                    | LatticeCell::CF(CentredCubicCell::Primitive)
                    | LatticeCell::HR(RhombohedralCell::Rhombohedral)
            );
            if primitive {
                assert_eq!(points, Rational::ONE, "{cell:?}");
            }
        }
    }
}

#[test]
fn the_changes_between_all_cells_compose_and_invert() {
    for lattice in BravaisLattice::ALL {
        let all = cells(lattice);
        assert_eq!(
            lattice.conventional_cell().basis(),
            symcrys_next::math::Matrix::identity()
        );
        for &a in &all {
            assert_eq!(
                cell_transformation(a, a).unwrap(),
                CoordinateChange::identity()
            );
            for &b in &all {
                let ab = cell_transformation(a, b).unwrap();
                assert_eq!(ab.inverse().unwrap(), cell_transformation(b, a).unwrap());
                for &c in &all {
                    let ac = cell_transformation(a, c).unwrap();
                    assert_eq!(ab.then(&cell_transformation(b, c).unwrap()).unwrap(), ac);
                }
            }
        }
    }
}

#[test]
fn every_cell_is_its_own_and_no_other_lattice() {
    for a in BravaisLattice::ALL {
        for b in BravaisLattice::ALL {
            let r = cell_transformation(a.conventional_cell(), b.conventional_cell());
            assert_eq!(r.is_ok(), a == b, "{a} {b}");
        }
    }
}
