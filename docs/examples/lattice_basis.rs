//! The basis of a lattice made from the parameters of a hexagonal cell: its metric, the angles
//! between directions and between faces, its parameters read back, and the operations of 6/mmm
//! that its Bravais group holds, beside those that a cell with a ≠ b keeps; and a basis given by
//! its matrix, a primitive cell of the lattice cF.

use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::{CellParameters, LatticeBasis};
use symcrys::{Hkl, Uvw};

fn main() -> Result<(), symcrys::Error> {
    let cell = CellParameters {
        a: 4.0,
        b: 4.0,
        c: 6.0,
        alpha: 90.0,
        beta: 90.0,
        gamma: 120.0,
    };
    let hexagonal = cell.lattice_basis()?;
    for row in hexagonal.metric()?.rows() {
        // Adding 0.0 writes a zero as 0.0 whatever its sign.
        let entries: Vec<String> = row.iter().map(|x| format!("{:.1}", x + 0.0)).collect();
        println!("metric {}", entries.join(" "));
    }
    let directions = hexagonal.angle_between_directions(Uvw([1, 0, 0]), Uvw([1, 1, 0]))?;
    println!("angle [100] [110]: {directions:.1}°");
    let faces = hexagonal.angle_between_faces(Hkl([1, 0, 0]), Hkl([0, 1, 0]))?;
    println!("angle (100) (010): {faces:.1}°");
    let p = hexagonal.parameters();
    println!(
        "a {:.4}, b {:.4}, c {:.4}, α {:.1}°, β {:.1}°, γ {:.1}°",
        p.a, p.b, p.c, p.alpha, p.beta, p.gamma
    );

    let operations = CrystalClass::_6OverMmm.standard_setting().operations();
    let kept = hexagonal.operations_in_bravais_group(operations)?;
    let count = operations.len();
    println!(
        "6/mmm in the hexagonal cell: {} of {count} operations",
        kept.len()
    );
    let other = CellParameters { b: 4.2, ..cell }.lattice_basis()?;
    let kept: Vec<String> = other
        .operations_in_bravais_group(operations)?
        .into_iter()
        .map(|i| operations[i].to_string())
        .collect();
    println!("6/mmm in a cell with a ≠ b: {}", kept.join("; "));

    let cf = LatticeBasis::new([[0.0, 0.5, 0.5], [0.5, 0.0, 0.5], [0.5, 0.5, 0.0]])?;
    let p = cf.parameters();
    println!(
        "primitive cell of cF: a {:.4}, b {:.4}, c {:.4}, α {:.1}°",
        p.a, p.b, p.c, p.alpha
    );
    println!("  volume {:.4}", cf.volume()?);
    Ok(())
}
