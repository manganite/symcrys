//! The settings 321 and 312 of the class 32: one crystal system and one coordinate system, with
//! the twofold axes along the second or along the third set of its symmetry directions.

use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let d3: CrystalClass = "32".parse()?;
    for setting in &d3.settings()[..2] {
        let axes = setting.axes().expect("a setting of 32 has axes");
        println!("{setting}: {}, {axes}", d3.crystal_system());
        for position in setting.symbol_positions() {
            let twofold: Vec<String> = position
                .directions
                .iter()
                .filter(|d| d.rotation() == Some(2))
                .map(|d| d.direction().to_string())
                .collect();
            if !twofold.is_empty() {
                let at = position.position;
                println!("  twofold axes along {}: position {at}", twofold.join(", "));
            }
        }
    }
    Ok(())
}
