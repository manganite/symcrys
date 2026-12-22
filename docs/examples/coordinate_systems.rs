//! The class -3m on hexagonal and on rhombohedral axes: the restrictions on the parameters of the
//! cell of each setting and the symmetry directions along which its symbol reads.

use symcrys::DirectionElements;
use symcrys::crystal_classes::CrystalClass;

/// The texts of a list, separated by `separator`.
fn joined<T: ToString>(items: impl IntoIterator<Item = T>, separator: &str) -> String {
    let texts: Vec<String> = items.into_iter().map(|x| x.to_string()).collect();
    texts.join(separator)
}

fn main() -> Result<(), symcrys::Error> {
    let d3d: CrystalClass = "-3m".parse()?;
    for number in [1, 3] {
        let setting = d3d.setting(number)?;
        let restrictions = setting.cell_restrictions();
        let axes = setting.axes().expect("a setting of -3m has axes");
        println!("{}, {axes}:", setting.full_symbol());
        println!("  parameters {}", joined(&restrictions.parameters, ", "));
        for equal in &restrictions.equal_parameters {
            println!("  {}", joined(equal, " = "));
        }
        for (angle, degrees) in &restrictions.fixed_angles {
            println!("  {angle} = {degrees:.1}°");
        }
        for position in setting.symbol_positions() {
            let directions = position.directions.iter().map(DirectionElements::direction);
            let directions = joined(directions, ", ");
            let entry = position.symbol.expect("each position of -3m has an entry");
            println!("  position {}, {entry}: {directions}", position.position);
        }
    }
    Ok(())
}
