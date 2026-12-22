//! A point in floating point under a plane group: within the default tolerance it lies in the
//! general position; within a wider one it is set onto the special position it lies near, and its
//! site symmetry, Wyckoff position and orbit are those of the point there.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{Tolerance, Vector};

/// The coordinates of a point to four decimals, separated by commas.
fn point(x: &Vector<f64, 2>) -> String {
    let coordinates = x.components().map(|c| format!("{c:.4}"));
    coordinates.join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let x = Vector::new([0.2501, 0.7499]);
    let site = p4gm.site_symmetry(x)?;
    let position = p4gm.wyckoff_position(x)?;
    println!(
        "default tolerance: {}, multiplicity {}, position {}",
        point(&site.site),
        site.multiplicity,
        position.letter()
    );
    let tolerance = Tolerance::new(1e-3)?;
    let site = p4gm.site_symmetry_with(x, tolerance)?;
    let position = p4gm.wyckoff_position_with(x, tolerance)?;
    println!(
        "tolerance 1e-3: {}, multiplicity {}, position {}",
        point(&site.site),
        site.multiplicity,
        position.letter()
    );
    let orbit: Vec<String> = p4gm
        .orbit_with(x, tolerance)?
        .iter()
        .map(|entry| point(&entry.image))
        .collect();
    println!("  orbit {}", orbit.join("; "));
    Ok(())
}
