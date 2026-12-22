//! The plane group of a pattern described with a mirror line along a through the origin: p2mg in
//! other axes and with another origin than in its standard setting, the change of coordinates
//! between the two, and the Wyckoff positions of points of the pattern.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{AffineGroup, Rational, Vector};

/// The coordinates of a point, separated by commas.
fn point(x: &Vector<Rational, 2>) -> String {
    let coordinates = x.components().map(|c| c.to_string());
    coordinates.join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let pattern = AffineGroup::<2>::new(&[
        "x,y".parse()?,
        "x,-y".parse()?,
        "-x,-y+1/2".parse()?,
        "-x,y+1/2".parse()?,
    ])?;
    let found = pattern.space_group()?;
    let named = match found.setting() {
        None => "no setting".to_owned(),
        Some(setting) => format!("setting {setting}"),
    };
    let change = found.change_from_standard();
    println!("{}, {named}, change {change}", found.key());
    let standard = "p2mg".parse::<PlaneGroup>()?.standard_setting();
    let operations = pattern.reduced_operations();
    for (op, &k) in operations.iter().zip(found.correspondence()) {
        println!("  {op} from {}", standard.operations()[k]);
    }

    let to_standard = change.inverse()?;
    for x in [
        Vector::new([Rational::new(1, 3)?, Rational::ZERO]),
        Vector::new([Rational::ZERO, Rational::new(1, 4)?]),
    ] {
        let y = to_standard.point(x)?;
        let position = standard.wyckoff_position(y)?;
        println!(
            "{} is {} of p2mg: position {}{} {}",
            point(&x),
            point(&y),
            position.multiplicity(),
            position.letter(),
            position.site_symmetry_symbol()
        );
    }
    Ok(())
}
