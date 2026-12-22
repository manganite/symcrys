//! Polar and nonpolar directions of 321: a direction is polar where its orbit does not hold the
//! opposite direction.

use symcrys::Uvw;
use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    for direction in [
        Uvw([1, 0, 0]),
        Uvw([0, 0, 1]),
        Uvw([1, 2, 0]),
        Uvw([1, 0, 1]),
    ] {
        let orbit = setting.orbit(direction)?;
        let opposite = Uvw(direction.0.map(|x| -x));
        let polar = if orbit.iter().any(|e| e.image == opposite) {
            "nonpolar"
        } else {
            "polar"
        };
        let images: Vec<String> = orbit.iter().map(|e| e.image.to_string()).collect();
        println!("{direction}: {polar}; orbit {}", images.join(" "));
    }
    Ok(())
}
