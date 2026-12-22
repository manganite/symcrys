//! Points under the space group P4₂/mnm, given by its generators: the site symmetry of points of
//! its positions 2a, 4d and 4f (ITA 2006 p. 469), with the multiplicity and the point group, and
//! their orbits.

use symcrys::{AffineGroup, Rational, Vector};

/// The coordinates of a point, separated by commas.
fn point(x: &Vector<Rational, 3>) -> String {
    let coordinates = x.components().map(|c| c.to_string());
    coordinates.join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let group = AffineGroup::new(&[
        "-x,-y,z".parse()?,
        "-y+1/2,x+1/2,z+1/2".parse()?,
        "-x+1/2,y+1/2,-z+1/2".parse()?,
        "-x,-y,-z".parse()?,
    ])?;
    let zero = Rational::ZERO;
    let x = Rational::new(3, 10)?;
    for x in [
        Vector::new([zero, zero, zero]),
        Vector::new([zero, Rational::new(1, 2)?, Rational::new(1, 4)?]),
        Vector::new([x, x, zero]),
    ] {
        let site = group.site_symmetry(x)?;
        println!(
            "{}: multiplicity {}, point group {}",
            point(&site.site),
            site.multiplicity,
            site.point_group()?.key()
        );
        let fixing: Vec<String> = site.group.iter().map(ToString::to_string).collect();
        println!("  fixed by {}", fixing.join("; "));
        let orbit = group.orbit(x)?;
        let images: Vec<String> = orbit.iter().map(|entry| point(&entry.image)).collect();
        println!("  orbit {}", images.join("; "));
    }
    Ok(())
}
