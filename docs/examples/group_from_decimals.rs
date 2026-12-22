//! The operations of P3₁21 (ITA 2006 p. 511) as another program writes them: integer matrices with
//! translations in floating point, and triplets with rounded decimals. Each list is the whole group.

use symcrys::{AffineGroup, AffineOp, Error, Matrix, NonMagnetic, Vector};

const THIRD: f64 = 0.333_333_333_333_333_3;
const TWO_THIRDS: f64 = 0.666_666_666_666_666_6;
const MATRICES: [([[i64; 3]; 3], [f64; 3]); 6] = [
    ([[1, 0, 0], [0, 1, 0], [0, 0, 1]], [0.0, 0.0, 0.0]),
    ([[0, -1, 0], [1, -1, 0], [0, 0, 1]], [0.0, 0.0, THIRD]),
    ([[-1, 1, 0], [-1, 0, 0], [0, 0, 1]], [0.0, 0.0, TWO_THIRDS]),
    ([[0, 1, 0], [1, 0, 0], [0, 0, -1]], [0.0, 0.0, 0.0]),
    ([[1, -1, 0], [0, -1, 0], [0, 0, -1]], [0.0, 0.0, TWO_THIRDS]),
    ([[-1, 0, 0], [-1, 1, 0], [0, 0, -1]], [0.0, 0.0, THIRD]),
];
const TRIPLETS: &str =
    "x,y,z -y,x-y,z+0.333 -x+y,-x,z+0.667 y,x,-z x-y,-y,-z+0.667 -x,-x+y,-z+0.333";

/// The operation of an integer matrix and a translation in floating point.
fn read(linear: [[i64; 3]; 3], translation: [f64; 3]) -> Result<AffineOp<3>, Error> {
    AffineOp::read(Matrix::new(linear), Vector::new(translation), NonMagnetic)
}

fn main() -> Result<(), Error> {
    let matrices = MATRICES.map(|(linear, translation)| read(linear, translation));
    let triplets = TRIPLETS.split(' ').map(str::parse);
    for (name, operations) in [
        (
            "matrices",
            matrices.into_iter().collect::<Result<Vec<_>, _>>()?,
        ),
        ("triplets", triplets.collect::<Result<Vec<_>, _>>()?),
    ] {
        let group = AffineGroup::new(&operations)?;
        let complete = if group.is_complete() {
            "complete"
        } else {
            "not complete"
        };
        let elements = group.reduced_operations().iter();
        let elements: Vec<String> = elements.map(ToString::to_string).collect();
        println!("{name}: {}", elements.join("; "));
        let point_group = group.point_group()?;
        let setting = point_group.setting().expect("the axes are those of ITA");
        let key = point_group.key();
        println!("  {complete}, point group {key}, setting {setting}");
    }

    for z in [0.33, 0.337] {
        match read(MATRICES[1].0, [0.0, 0.0, z]) {
            Err(Error::NotWrittenTranslation { value, .. }) => println!("{value} is refused"),
            other => panic!("the decimal stands for no fraction, not {other:?}"),
        }
    }
    Ok(())
}
