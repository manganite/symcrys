//! The piezoelectric tensor of right-handed quartz from its two independent coefficients in pC/N,
//! d11 = 2.27 and d14 = -0.67: every component by the form of 321, and the matrix in Voigt's
//! notation.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Tensor, TensorProperty, Voigt, VoigtFactor};

fn main() -> Result<(), symcrys::Error> {
    let spec = TensorProperty::Piezoelectric.spec();
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    let form = setting.tensor_form(spec);
    // The independent components of the form: d_xxx = d11 and d_xyz = d14 / 2.
    let values = [2.27, -0.67 / 2.0];
    let components: Vec<f64> = (0..27)
        .map(|c| values[0] * form.basis()[0][c] + values[1] * form.basis()[1][c])
        .collect();
    let tensor = Tensor::<3>::new(spec, components)?;
    let voigt = tensor.to_voigt(&[VoigtFactor::Two])?;
    let Voigt::ThreeBySix(rows) = voigt else {
        panic!("a tensor of rank 3 symmetric in its last pair is a 3 x 6 matrix");
    };
    for row in rows {
        println!("{}", row.map(|x| format!("{x:5.2}")).join(" "));
    }
    let read = Tensor::read_voigt(spec, &voigt, &[VoigtFactor::Two])?;
    let same = if read == tensor {
        "the same"
    } else {
        "another"
    };
    println!("read back: {same} tensor");
    Ok(())
}
