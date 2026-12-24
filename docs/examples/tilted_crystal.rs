//! The piezoelectric tensor of barium titanate, class 4mm, in pC/N, in a laboratory against which
//! the crystal is tilted by 0.2 degrees about y: from the form of the setting, turned; from the
//! components that are independent in the laboratory, rounded; and from a basis found with the
//! matrices of the group.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{
    CartesianGroup, CartesianOp, Error, Matrix, NonMagnetic, OrthogonalMatrix, Tensor,
    TensorProperty,
};

/// The sum of the rows of a basis, each times its value.
fn sum<R: AsRef<[f64]>>(values: &[f64], basis: &[R]) -> Vec<f64> {
    let component = |c: usize| {
        let terms = values.iter().zip(basis);
        terms.map(|(value, row)| value * row.as_ref()[c]).sum()
    };
    (0..27).map(component).collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// A number to three decimals.
fn rounded(x: f64) -> f64 {
    (x * 1e3).round() / 1e3
}

fn main() -> Result<(), Error> {
    let spec = TensorProperty::Piezoelectric.spec();
    let setting = "4mm".parse::<CrystalClass>()?.standard_setting();
    let form = setting.tensor_form(spec);

    // The independent components d_xxz = d15 / 2, d_zxx = d31 and d_zzz = d33 of the setting. The
    // columns of the matrix are the axes of the crystal in the laboratory.
    let crystal = Tensor::<3>::new(spec, sum(&[392.0 / 2.0, -34.5, 85.6], form.basis()))?;
    let (s, c) = 0.2_f64.to_radians().sin_cos();
    let tilt = Matrix::new([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]);
    let turned = crystal.rotated(&OrthogonalMatrix::new(tilt)?)?;
    let laboratory = turned.components();
    println!(
        "tensor of the setting {setting}, turned: d_zzz = {:.3}",
        laboratory[26]
    );

    // The form of the turned group, and the tensor from its independent components to three
    // decimals.
    let mut operations = Vec::new();
    for op in setting.cartesian_operations() {
        let matrix = tilt.checked_mul(op.matrix())?;
        let matrix = matrix.checked_mul(&tilt.transpose())?;
        operations.push(CartesianOp::new(matrix, NonMagnetic)?);
    }
    let group = CartesianGroup::new(&operations)?;
    let tilted = group.tensor_form(spec)?;
    let mut names = Vec::new();
    let mut kept = Vec::new();
    for indices in tilted.parameters() {
        let letters = indices.iter().map(|&i| ["x", "y", "z"][usize::from(i)]);
        names.push(letters.collect::<String>());
        let component = indices.iter().fold(0, |c, &i| 3 * c + usize::from(i));
        kept.push(rounded(laboratory[component]));
    }
    let entries = tilted.basis().iter().flatten();
    let largest = entries.fold(0.0_f64, |most, x| most.max(x.abs()));
    println!(
        "form of the turned group: {}, largest factor {:.0} million",
        names.join(" "),
        largest / 1e6
    );
    let rebuilt = sum(&kept, tilted.basis());
    println!("  from these to three decimals: d_zzz = {:.0}", rebuilt[26]);

    // From the matrices alone: the form of the setting, turned by the orientation of the group. Its
    // rows are orthogonal to each other for this form, so that a value is a projection.
    let found = group.point_group().expect("the group is crystallographic");
    let orientation = OrthogonalMatrix::new(*found.orientation())?;
    let mut basis = Vec::new();
    for row in found.key().standard_setting().tensor_form(spec).basis() {
        let row = Tensor::<3>::new(spec, row.clone())?.rotated(&orientation)?;
        basis.push(row.components().to_vec());
    }
    let values: Vec<f64> = basis
        .iter()
        .map(|row| rounded(dot(laboratory, row) / dot(row, row)))
        .collect();
    let written: Vec<String> = values.iter().map(|x| format!("{x:.3}")).collect();
    println!(
        "form of {}, turned: values {}",
        found.key(),
        written.join(" ")
    );
    println!(
        "  from these to three decimals: d_zzz = {:.3}",
        sum(&values, &basis)[26]
    );
    Ok(())
}
