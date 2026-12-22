//! The Wyckoff position of a point given in fractions, which decide it exactly, and in
//! floating-point numbers, which are compared within a tolerance: under the plane group p3, whose
//! position b is the point 1/3,2/3.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{Error, Rational, Vector};

fn main() -> Result<(), Error> {
    let p3 = "p3".parse::<PlaneGroup>()?.standard_setting();
    for exact in [
        [Rational::new(1, 3)?, Rational::new(2, 3)?],
        [Rational::new(333, 1000)?, Rational::new(667, 1000)?],
    ] {
        let position = p3.wyckoff_position(Vector::new(exact))?;
        let point = exact.map(|x| x.to_string()).join(",");
        println!("{point}: position {}", position.letter());
    }
    for floating in [[0.333_333, 0.666_667], [0.333, 0.667]] {
        let position = p3.wyckoff_position(Vector::new(floating))?;
        let site = p3.site_symmetry(Vector::new(floating))?.site;
        let point = floating.map(|x| format!("{x:.6}")).join(",");
        println!("{point}: position {}", position.letter());
        let taken = site.components().map(|x| format!("{x:.10}")).join(",");
        println!("  taken as {taken}");
    }
    Ok(())
}
