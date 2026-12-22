//! Cells of the Bravais lattices hR, hP and cI and the changes of basis between them, as the new
//! basis vectors in the old ones and the origin.

use symcrys::lattices::{
    BravaisLattice, CentredCubicCell, HexagonalCell, LatticeCell, RhombohedralCell,
    RhombohedralSetting, TripleHexagonalCell,
};

fn main() -> Result<(), symcrys::Error> {
    let primitive = LatticeCell::HR(RhombohedralCell::Rhombohedral);
    for setting in RhombohedralSetting::ALL {
        let triple = RhombohedralCell::Hexagonal(TripleHexagonalCell::R1, setting);
        let change = primitive.change_to(LatticeCell::HR(triple))?;
        let r1 = TripleHexagonalCell::R1;
        println!("hR, primitive rhombohedral cell to {r1} {setting}: {change}");
    }
    let conventional = BravaisLattice::HP.conventional_cell();
    for cell in [HexagonalCell::C1, HexagonalCell::H1] {
        let change = conventional.change_to(LatticeCell::HP(cell))?;
        println!("hP, conventional cell to {cell}: {change}");
    }
    let body = LatticeCell::CI(CentredCubicCell::Conventional);
    let change = body.change_to(LatticeCell::CI(CentredCubicCell::Primitive))?;
    println!("cI, conventional cell to primitive: {change}");
    Ok(())
}
