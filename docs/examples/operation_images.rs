//! The images of a point, of a direction and of a face under the screw rotation 3₁ about c, with
//! hexagonal axes.

use symcrys::{AffineOp, Hkl, Rational, Uvw, Vector};

fn main() -> Result<(), symcrys::Error> {
    let screw: AffineOp<3> = "-y,x-y,z+1/3".parse()?;
    let point = Vector::new([Rational::new(1, 2)?, Rational::ZERO, Rational::ZERO]);
    let image = screw.point(point)?.components().map(|x| x.to_string());
    println!("point 1/2,0,0 to {}", image.join(","));
    let direction = Uvw([1, 0, 0]);
    println!("direction {direction} to {}", screw.direction(direction)?);
    let face = Hkl([1, 0, 0]);
    println!("face {face} to {}", screw.face(face)?);
    Ok(())
}
