//! A lattice direction of a group with translations, a question of its point group: the
//! operations of the point group that keep the direction, the operations of the group they come
//! from, and the orbit of the direction.

use symcrys::Uvw;
use symcrys::plane_groups::PlaneGroup;

fn main() -> Result<(), symcrys::Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let map = p4gm.point_group_map();
    let site = map.site_symmetry(Uvw([1, 1]))?;
    for &k in &site.operations {
        let coset: Vec<String> = map
            .coset(k)
            .map(|g| p4gm.operations()[g].to_string())
            .collect();
        println!(
            "[11] kept by {} <- {}",
            map.operations()[k],
            coset.join("; ")
        );
    }
    let orbit: Vec<String> = map
        .orbit(Uvw([1, 1]))?
        .iter()
        .map(|entry| entry.image.to_string())
        .collect();
    println!("orbit of [11]: {}", orbit.join(" "));
    Ok(())
}
