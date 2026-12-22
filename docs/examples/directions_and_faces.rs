//! Lattice directions and faces read from their text and written in three and in four indices
//! (hexagonal axes), carried by an operation, and the zone axis of two faces.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Hkil, Hkl, Uvw};

fn main() -> Result<(), symcrys::Error> {
    let a: Uvw<3> = "[100]".parse()?;
    println!("{a} = {}", a.to_uvtw()?);
    let prism: Hkl<3> = "(100)".parse()?;
    println!("{prism} = {}", prism.to_hkil()?);
    let rhombohedron: Hkil = "(10-11)".parse()?;
    println!("{rhombohedron} = {}", rhombohedron.to_hkl());

    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    let op = &setting.operations()[1];
    let (image, face) = (op.direction(a)?, op.face(prism)?);
    println!(
        "{op} maps {a} onto {image} and {prism} onto {face} = {}",
        face.to_hkil()?
    );

    let other = Hkl([0, 1, 0]);
    let axis = prism
        .zone_axis(other)?
        .expect("two faces that are not parallel have a zone axis");
    println!("zone axis of {prism} and {other}: {axis}");
    Ok(())
}
