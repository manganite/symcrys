//! The operations of the crystal class -42m, each with its Seitz symbol, and its kind, the n of the
//! symbol, its sense and its axis or normal.

use symcrys::OperationKind;
use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let setting = "-42m".parse::<CrystalClass>()?.standard_setting();
    let operations = setting.operations().iter();
    for (op, d) in operations.zip(setting.describe_operations()) {
        let mut parts = vec![format!("{}, n = {}", d.kind, d.n)];
        if let Some(sense) = d.sense {
            parts.push(format!("{sense} sense"));
        }
        if let Some(axis) = d.axis {
            let reflection = d.kind == OperationKind::Reflection;
            let name = if reflection { "normal" } else { "axis" };
            parts.push(format!("{name} {axis}"));
        }
        println!("{op}: {d}: {}", parts.join(", "));
    }
    Ok(())
}
