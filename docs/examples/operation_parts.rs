//! A symmetry operation read from its text, its linear part W and its translation part w, and the
//! same operation made from the two.

use symcrys::{AffineOp, NonMagnetic};

fn main() -> Result<(), symcrys::Error> {
    // The screw rotation 3₁ about c, with hexagonal axes.
    let screw: AffineOp<3> = "-y,x-y,z+1/3".parse()?;
    println!("{screw}");
    for row in screw.linear_part().rows() {
        println!("  W: {}", row.map(|x| x.to_string()).join(" "));
    }
    let translation = screw.translation_part().components();
    println!("  w: {}", translation.map(|x| x.to_string()).join(" "));
    let made = AffineOp::new(*screw.linear_part(), *screw.translation_part(), NonMagnetic)?;
    assert_eq!(made, screw);
    println!("made from W and w: {made}");
    println!("the identity: {}", AffineOp::<3>::identity());
    Ok(())
}
