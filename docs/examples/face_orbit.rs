//! The orbits of two faces of 321, each face of an orbit with the operations that map the given
//! face onto it: a face of the general position and one of the twofold axes.

use symcrys::Hkil;
use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    for text in ["(10-11)", "(11-20)"] {
        let orbit = setting.orbit(text.parse::<Hkil>()?.to_hkl())?;
        println!("{text}: {} faces", orbit.len());
        for entry in orbit {
            let operations: Vec<String> = entry
                .operations
                .iter()
                .map(|&k| setting.operations()[k].to_string())
                .collect();
            println!("  {} by {}", entry.image.to_hkil()?, operations.join(" "));
        }
    }
    Ok(())
}
