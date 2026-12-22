//! The point group 32 from two rotation matrices written to six decimals, a threefold and a twofold
//! one, in three Cartesian frames: its setting where the frame is that of a setting, and else its
//! orientation.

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
    for (name, operations) in [
        ("3 along z, 2 along x", [three_z, two_x]),
        ("3 along z, 2 along y", [three_z, two_y]),
        ("3 along x, 2 along y", [three_x, two_y]),
    ] {
        let group = CartesianGroup::new(&operations)?;
        println!("{name}: {} operations", group.exact_operations().len());
        let found = group.point_group().expect("the group is crystallographic");
        if let Some(setting) = found.setting() {
            println!("  point group {}, setting {setting}", found.key());
        } else {
            let turned = found.orientation();
            println!("  point group {}, no setting", found.key());
            println!(
                "  its axis a along {}, its axis c along {}",
                vector(turned.column(0)),
                vector(turned.column(2))
            );
        }
    }

    let group = CartesianGroup::new(&[three_z])?;
    let entry = group.exact_operations()[1].matrix().rows()[1][0];
    println!("{S} made exact: {entry:.9}");
    let moved = group.operator_deviation();
    println!("a unit vector is moved by up to {moved:.7} from where it should be");
    Ok(())
}
