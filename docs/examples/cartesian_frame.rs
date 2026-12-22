//! The Cartesian frame of a setting: the basis of its lattice in the frame, its generators as
//! Cartesian matrices, and the orbit of a Cartesian direction.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Matrix, Vector};

/// Prints the rows of a matrix, each entry to three decimals.
fn print_rows(matrix: &Matrix<f64, 3>) {
    for row in matrix.rows() {
        println!("  {}", row.map(|x| format!("{x:.3}")).join(" "));
    }
}

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    println!("{setting}: a, b, c as columns");
    print_rows(setting.lattice_basis().basis());
    let generators = setting.generators().iter();
    for (op, cartesian) in generators.zip(setting.cartesian_generators()) {
        println!("generator {op}");
        print_rows(cartesian.matrix());
    }
    let count = setting.cartesian_operations().len();
    println!("{count} Cartesian operations");
    let orbit = setting
        .cartesian_group()
        .orbit(Vector::new([1.0, 0.0, 0.0]))?;
    println!("{} directions equivalent to the x axis", orbit.len());
    Ok(())
}
