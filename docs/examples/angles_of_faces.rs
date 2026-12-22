//! Angles between faces and between directions of 321, in degrees, in the lattice basis of the
//! setting: the hexagonal basis, whose angle between a and b is 120°.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Hkil, Uvw};

// Each angle is printed to one decimal, as the page shows it.
fn main() -> Result<(), symcrys::Error> {
    let basis = "32"
        .parse::<CrystalClass>()?
        .standard_setting()
        .lattice_basis();
    for (first, second) in [("(10-10)", "(01-10)"), ("(10-10)", "(0001)")] {
        let h1 = first.parse::<Hkil>()?.to_hkl();
        let h2 = second.parse::<Hkil>()?.to_hkl();
        let angle = basis.angle_between_faces(h1, h2)?;
        println!("{first} and {second}: {angle:.1}");
    }
    let (a, b) = (Uvw([1, 0, 0]), Uvw([0, 1, 0]));
    println!("{a} and {b}: {:.1}", basis.angle_between_directions(a, b)?);
    Ok(())
}
