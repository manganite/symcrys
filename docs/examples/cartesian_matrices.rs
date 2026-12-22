//! The point group 32 from two rotation matrices written to six decimals, a threefold and a twofold
//! one, in three Cartesian frames: its setting where the frame is that of a setting, its
//! orientation against the standard setting, and which operations of that setting the two are.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{CartesianGroup, CartesianOp, NonMagnetic, Vector};

/// The components of a vector to four decimals, separated by commas, without a negative zero.
fn vector(v: Vector<f64, 3>) -> String {
    let components = v
        .components()
        .map(|x| format!("{:.4}", (x * 1e4).round() / 1e4 + 0.0));
    components.join(",")
}

const S: f64 = 0.866_025;

fn main() -> Result<(), symcrys::Error> {
    let three_z = CartesianOp::new(
        [[-0.5, -S, 0.0], [S, -0.5, 0.0], [0.0, 0.0, 1.0]],
        NonMagnetic,
    )?;
    let three_x = CartesianOp::new(
        [[1.0, 0.0, 0.0], [0.0, -0.5, -S], [0.0, S, -0.5]],
        NonMagnetic,
    )?;
    let two_x = CartesianOp::new(
        [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]],
        NonMagnetic,
    )?;
    let two_y = CartesianOp::new(
        [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]],
        NonMagnetic,
    )?;
    let standard = "32"
        .parse::<CrystalClass>()?
        .standard_setting()
        .operations();
    for (name, operations) in [
        ("3 along z, 2 along x", [three_z, two_x]),
        ("3 along z, 2 along y", [three_z, two_y]),
        ("3 along x, 2 along y", [three_x, two_y]),
    ] {
        let group = CartesianGroup::new(&operations)?;
        println!("{name}: {} operations", group.exact_operations().len());
        let found = group.point_group().expect("the group is crystallographic");
        let named = match found.setting() {
            None => "no setting".to_owned(),
            Some(setting) => format!("setting {setting}"),
        };
        println!("  point group {}, {named}", found.key());
        let turned = found.orientation();
        let (a, c) = (vector(turned.column(0)), vector(turned.column(2)));
        println!("  a along {a}, c along {c}");
        let given = found.correspondence().iter();
        let given: Vec<String> = given.map(|&k| standard[k].to_string()).collect();
        println!("  given {} of the standard setting", given.join(" and "));
    }

    let group = CartesianGroup::new(&[three_z])?;
    let entry = group.exact_operations()[1].matrix().rows()[1][0];
    println!("{S} made exact: {entry:.9}");
    let moved = group.operator_deviation();
    println!("a unit vector is moved by up to {moved:.7} from where it should be");
    Ok(())
}
