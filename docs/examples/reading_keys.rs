//! The spellings of a symbol that a key is read from, and a symbol of no group of the family.

use symcrys::Error;
use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), Error> {
    // The short and the full symbol, the printed cubic spelling, the overbar as a minus sign, as a
    // combining overline and in LaTeX, and the Schoenflies symbol.
    for text in [
        "m-3m",
        "4/m -3 2/m",
        "m3m",
        "m\u{2212}3m",
        "m3\u{305}m",
        r"m\bar{3}m",
        "Oh",
    ] {
        let class: CrystalClass = text.parse()?;
        println!("{text} reads as {class}");
    }
    match "5m".parse::<CrystalClass>() {
        Err(Error::Parse { input, .. }) => println!("refused: {input}"),
        other => panic!("5m is refused as a text of no crystal class, not {other:?}"),
    }
    Ok(())
}
