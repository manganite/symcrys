//! The positions of the full symbol of a setting along its symmetry directions, with the highest
//! rotation about each direction: the twofold axes of 321 and of 312.

use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let d3: CrystalClass = "32".parse()?;
    for setting in &d3.settings()[..2] {
        println!("{setting}:");
        for position in setting.symbol_positions() {
            let directions: Vec<String> = position
                .directions
                .iter()
                .map(|d| format!("{} rotation {}", d.direction(), d.rotation().unwrap_or(1)))
                .collect();
            let entry = position.symbol.unwrap_or("-");
            println!(
                "  {}: {entry}; {}",
                position.position,
                directions.join(", ")
            );
        }
    }
    Ok(())
}
