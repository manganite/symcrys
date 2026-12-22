//! The point group of a group with translations as the map (W, w) ↦ W: the linear part of each
//! operation, and the operations of the group that each operation of the point group comes from.

use symcrys::plane_groups::PlaneGroup;

fn main() -> Result<(), symcrys::Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let map = p4gm.point_group_map();
    println!("{p4gm} onto {}:", p4gm.point_group());
    for (op, &k) in p4gm.operations().iter().zip(map.correspondence()) {
        println!("  {op} -> {}", map.operations()[k]);
    }
    let c2mm = "c2mm".parse::<PlaneGroup>()?.standard_setting();
    let map = c2mm.point_group_map();
    println!("{c2mm} onto {}:", c2mm.point_group());
    for (k, w) in map.operations().iter().enumerate() {
        let coset: Vec<String> = map
            .coset(k)
            .map(|g| c2mm.operations()[g].to_string())
            .collect();
        println!("  {w} <- {}", coset.join("; "));
    }
    Ok(())
}
