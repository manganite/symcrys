//! The Wyckoff positions of a plane group and of a frieze group, the general position first: the
//! multiplicity, the letter, the oriented site-symmetry symbol and the coordinates of each.

use symcrys::WyckoffPosition;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::plane_groups::PlaneGroup;

/// Each position: its multiplicity and letter, its site-symmetry symbol and its coordinates.
fn show(positions: &[WyckoffPosition<2>]) {
    for position in positions {
        let coordinates: Vec<String> = position
            .coordinates()
            .iter()
            .map(ToString::to_string)
            .collect();
        println!(
            "  {}{} {} {}",
            position.multiplicity(),
            position.letter(),
            position.site_symmetry_symbol(),
            coordinates.join("; ")
        );
    }
}

fn main() -> Result<(), symcrys::Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    println!("{p4gm}:");
    show(p4gm.wyckoff_positions());
    let p2mg = "p2mg".parse::<FriezeGroup>()?.standard_setting();
    println!("frieze group {p2mg}:");
    show(p2mg.wyckoff_positions());
    Ok(())
}
