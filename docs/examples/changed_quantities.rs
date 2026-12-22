//! Points, a direction, a face and a metric tensor in a new coordinate system: from the cubic cell
//! of germanium telluride at high temperature to the hexagonal axes of its ferroelectric phase.

use symcrys::{CoordinateChange, Hkl, Matrix, Rational, Uvw, Vector};

/// The components of a vector, separated by commas.
fn joined(vector: Vector<Rational, 3>) -> String {
    vector.components().map(|x| x.to_string()).join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let change: CoordinateChange<3> = "1/2(-a+b),1/2(-b+c),a+b+c;-1/4,-1/4,-1/4".parse()?;
    let ge = Vector::new([Rational::ZERO; 3]);
    println!("Ge at 0,0,0: {}", joined(change.point(ge)?));
    let te = Vector::new([Rational::new(1, 2)?; 3]);
    println!("Te at 1/2,1/2,1/2: {}", joined(change.point(te)?));
    let direction = Uvw([1, 1, 1]);
    let coefficients = change.direction(direction)?;
    println!("direction {direction}: {}", joined(coefficients));
    let face = Hkl([1, 1, 1]);
    println!("face {face}: {}", joined(change.face(face)?));
    // The metric tensor in units of the square of the cubic edge, to two decimals.
    let cubic = Matrix::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    println!("metric tensor:");
    for row in change.metric(&cubic)?.rows() {
        println!("  {}", row.map(|x| format!("{x:.2}")).join(" "));
    }
    Ok(())
}
