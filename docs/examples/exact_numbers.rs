//! Exact numbers: the image of a point of fractions, in lowest terms, and an image whose fraction
//! does not fit, which is refused and not rounded.

use symcrys::{AffineOp, Error, Rational, Vector};

fn main() -> Result<(), Error> {
    let glide: AffineOp<2> = "-x+1/2,y+1/2".parse()?;
    let image = glide.point(Vector::new([Rational::new(1, 3)?, Rational::new(2, 14)?]))?;
    let text = image.components().map(|x| x.to_string()).join(",");
    println!("{glide} maps 1/3,2/14 to {text}");
    let y = image[1];
    println!("numerator {}, denominator {}", y.numer(), y.denom());
    // The denominators 2⁴⁰ and 2⁴⁰ − 1 have no common factor: that of the sum is their product.
    let shift: AffineOp<1> = "x+1/1099511627776".parse()?;
    match shift.point(Vector::new([Rational::new(1, 1_099_511_627_775)?])) {
        Err(Error::Overflow { .. }) => {
            println!("denominators 2^40 and 2^40-1: the sum does not fit");
        }
        other => panic!("the denominator of the sum is about 2^80, not {other:?}"),
    }
    Ok(())
}
