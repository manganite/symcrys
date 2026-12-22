//! The text of a change of coordinates (P, p), in the concise notation and in other spellings, its
//! matrix P and its origin shift p, and the same change made from the two.

use symcrys::CoordinateChange;

fn main() -> Result<(), symcrys::Error> {
    let change: CoordinateChange<3> = "(a - b, a + b, 2c; 0, 0, 1/2)".parse()?;
    println!("{change}");
    for row in change.linear_part().rows() {
        println!("  P: {}", row.map(|x| x.to_string()).join(" "));
    }
    let shift = change.origin_shift().components();
    println!("  p: {}", shift.map(|x| x.to_string()).join(" "));
    let made = CoordinateChange::new(*change.linear_part(), *change.origin_shift())?;
    assert_eq!(made, change);
    println!("made from P and p: {made}");
    for text in ["b, c, a", "1/2a+1/2b,-1/2a+1/2b,c", "(b, a, c̄)"] {
        let read: CoordinateChange<3> = text.parse()?;
        println!("{text} is {read}");
    }
    Ok(())
}
