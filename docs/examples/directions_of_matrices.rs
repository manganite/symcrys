//! Cartesian directions under the groups 32 and 3m given by matrices: whether the group is polar or
//! enantiomorphic, the site symmetry of the directions x, y and z with their orbits, and a
//! direction near z within two tolerances.

use symcrys::{CartesianGroup, CartesianOp, EPSILON, NonMagnetic, Tolerance, Vector};

/// The components of a vector to four decimals, separated by commas, without a negative zero.
fn vector(v: &Vector<f64, 3>) -> String {
    let components = v
        .components()
        .map(|x| format!("{:.4}", (x * 1e4).round() / 1e4 + 0.0));
    components.join(",")
}

/// The name of a property, with "not" where it does not hold.
fn told(holds: bool, name: &str) -> String {
    if holds {
        name.to_owned()
    } else {
        format!("not {name}")
    }
}

const S: f64 = 0.866_025;

fn main() -> Result<(), symcrys::Error> {
    let three_z = CartesianOp::new(
        [[-0.5, -S, 0.0], [S, -0.5, 0.0], [0.0, 0.0, 1.0]],
        NonMagnetic,
    )?;
    let two_x = CartesianOp::new(
        [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]],
        NonMagnetic,
    )?;
    let mirror_x = CartesianOp::new(
        [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        NonMagnetic,
    )?;
    let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for (operations, directions) in [([three_z, two_x], [x, z]), ([three_z, mirror_x], [y, z])] {
        let group = CartesianGroup::new(&operations)?;
        let found = group.point_group().expect("the group is crystallographic");
        println!(
            "{}: {}, {}",
            found.key(),
            told(group.is_polar(), "polar"),
            told(group.is_enantiomorphic(), "enantiomorphic")
        );
        for direction in directions {
            let direction = Vector::new(direction);
            let point_group = group
                .site_symmetry(direction)?
                .point_group()?
                .expect("a subgroup of a crystallographic group is one");
            let orbit = group.orbit(direction)?;
            let orbit: Vec<String> = orbit.iter().map(|entry| vector(&entry.image)).collect();
            println!(
                "  {}: site symmetry {}, orbit {}",
                orbit[0],
                point_group.key(),
                orbit.join("; ")
            );
        }
    }

    let group = CartesianGroup::new(&[three_z, two_x])?;
    for (name, tolerance) in [("default tolerance", EPSILON), ("tolerance 0.01", 0.01)] {
        let near_z = Vector::new([0.001, 0.0, 1.0]);
        let site = group.site_symmetry_with(near_z, Tolerance::new(tolerance)?)?;
        println!(
            "0.001,0,1, {name}: {}, multiplicity {}",
            vector(&site.site),
            site.multiplicity
        );
    }
    Ok(())
}
