//! The symmetry elements of -3m1, the Laue class of 32: each with its kind, its n, its axis (of a
//! mirror its normal), its location through the origin, and the inversion point of the
//! rotoinversion axis.

use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let setting = "-3m".parse::<CrystalClass>()?.standard_setting();
    println!("{setting}:");
    for element in setting.symmetry_elements() {
        let axis = element.axis.map_or("-".to_string(), |a| a.to_string());
        let point = element.inversion_point.map_or(String::new(), |p| {
            let coordinates = p.components().map(|x| x.to_string());
            format!(", inversion point {}", coordinates.join(" "))
        });
        println!(
            "  {} {}, axis {axis}, at {}{point}",
            element.kind, element.n, element.location
        );
    }
    Ok(())
}
