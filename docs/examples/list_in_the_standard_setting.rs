//! A point and a face of a list without a setting, m-3m in a primitive basis of the lattice F,
//! carried to the standard setting: the Wyckoff position of the one, and the faces equivalent to the
//! other in cubic axes (ITA 2016 p. 769).

use symcrys::crystal_classes::CrystalClass;
use symcrys::{AffineGroup, Hkl, Rational, Vector};

/// The components of a vector, separated by commas.
fn joined(x: &Vector<Rational, 3>) -> String {
    x.components().map(|c| c.to_string()).join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let group = AffineGroup::<3>::new(&[
        "z,x,y".parse()?,
        "x+y+z,-z,-x".parse()?,
        "-x,-y,-z".parse()?,
    ])?;
    let to_standard = group.point_group()?.change_from_standard().inverse()?;
    let standard = "m-3m".parse::<CrystalClass>()?.standard_setting();

    let x = Vector::new([Rational::new(1, 2)?, Rational::ZERO, Rational::ZERO]);
    let y = to_standard.point(x)?;
    let position = standard.wyckoff_position(y)?;
    println!("point 1/2,0,0 is {}", joined(&y));
    println!(
        "  position {}{} {}",
        position.multiplicity(),
        position.letter(),
        position.site_symmetry_symbol()
    );
    let multiplicity = group.site_symmetry(x)?.multiplicity;
    println!("  multiplicity {multiplicity} modulo the lattice of the list");

    let map = group.point_group_map();
    let site = map.site_symmetry(Hkl([1, 0, 0]))?;
    let faces = map
        .orbit(Hkl([1, 0, 0]))?
        .iter()
        .map(|entry| Ok(joined(&to_standard.face(entry.image)?)))
        .collect::<Result<Vec<String>, symcrys::Error>>()?;
    println!("face 1,0,0 is {}", faces[0]);
    println!(
        "  face symmetry {}, {} faces: {}",
        site.point_group()?.key(),
        faces.len(),
        faces.join("; ")
    );
    Ok(())
}
