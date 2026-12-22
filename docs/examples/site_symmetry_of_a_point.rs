//! The site symmetry of exact points under a plane group: each operation that fixes the point with
//! the lattice translation that makes it fix it, the multiplicity, the point group of the site and
//! the Wyckoff position.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{Rational, Vector};

/// The coordinates of a point, separated by commas.
fn point(x: &Vector<Rational, 2>) -> String {
    let coordinates = x.components().map(|c| c.to_string());
    coordinates.join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let half = Rational::new(1, 2)?;
    for x in [
        Vector::new([Rational::ZERO, Rational::ZERO]),
        Vector::new([half, Rational::ZERO]),
        Vector::new([Rational::new(1, 4)?, Rational::new(3, 4)?]),
    ] {
        let site = p4gm.site_symmetry(x)?;
        let position = p4gm.wyckoff_position(x)?;
        println!(
            "{}: multiplicity {}, point group {}, position {}",
            point(&site.site),
            site.multiplicity,
            site.point_group()?.key(),
            position.letter()
        );
        for ((&k, t), fixing) in site
            .operations
            .iter()
            .zip(&site.translations)
            .zip(&site.group)
        {
            let [t1, t2] = *t.components();
            println!("  {} with ({t1},{t2}): {fixing}", p4gm.operations()[k]);
        }
    }
    Ok(())
}
