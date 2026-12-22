//! The operations of the magnetic point group -3'm', each by its Seitz symbol and by its text form:
//! the image of the point x,y,z and that of the magnetic moment [u,v,w].

use symcrys::magnetic_point_groups::MagneticPointGroup;

fn main() -> Result<(), symcrys::Error> {
    let setting = "-3'm'".parse::<MagneticPointGroup>()?.standard_setting();
    println!("{setting}");
    let operations = setting.operations();
    for (operation, description) in operations.iter().zip(setting.describe_operations()) {
        println!("  {description}: {operation}");
    }
    let reversing = operations.iter().filter(|op| op.has_time_reversal());
    println!("with time reversal: {}", reversing.count());
    Ok(())
}
