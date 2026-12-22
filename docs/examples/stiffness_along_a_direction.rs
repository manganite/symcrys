//! The elastic stiffness of silicon along `[100]`, `[110]` and `[111]`, in 10^11 N/m^2: the
//! component 11 of its tensor in a frame with x along each direction.

use symcrys::{
    IntrinsicSymmetry, OrthogonalMatrix, Tensor, TensorKind, TensorRank, TensorSpec, Voigt,
    VoigtFactor,
};

fn main() -> Result<(), symcrys::Error> {
    let spec = TensorSpec::new(
        TensorRank::Four,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricPairsExchangeable,
    )?;
    let factors = [VoigtFactor::One, VoigtFactor::One];
    let (c11, c12, c44) = (1.66, 0.64, 0.80);
    let stiffnesses = Voigt::SixBySix([
        [c11, c12, c12, 0.0, 0.0, 0.0],
        [c12, c11, c12, 0.0, 0.0, 0.0],
        [c12, c12, c11, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, c44, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, c44, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, c44],
    ]);
    let silicon = Tensor::read_voigt(spec, &stiffnesses, &factors)?;
    let (r, s, t) = (
        0.5_f64.sqrt(),
        (1.0_f64 / 3.0).sqrt(),
        (1.0_f64 / 6.0).sqrt(),
    );
    // The rows are the new axes in the old frame.
    let frames = [
        ("[100]", [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        ("[110]", [[r, r, 0.0], [-r, r, 0.0], [0.0, 0.0, 1.0]]),
        ("[111]", [[s, s, s], [r, -r, 0.0], [t, t, -2.0 * t]]),
    ];
    for (direction, axes) in frames {
        let rotated = silicon.rotated(&OrthogonalMatrix::new(axes)?)?;
        let Voigt::SixBySix(c) = rotated.to_voigt(&factors)? else {
            panic!("a tensor of rank 4 with symmetric pairs is a 6 x 6 matrix");
        };
        println!("{direction}: {:.3}", c[0][0]);
    }
    Ok(())
}
