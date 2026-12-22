//! The Patterson symmetry of each plane group and each frieze group: the symmorphic group of its
//! lattice whose point group is its Laue class.

use symcrys::CatalogueKey;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::plane_groups::PlaneGroup;

fn main() {
    let plane: Vec<String> = PlaneGroup::ALL
        .iter()
        .map(|g| format!("{g} {}", g.patterson_symmetry()))
        .collect();
    println!("plane groups: {}", plane.join(", "));
    let frieze: Vec<String> = FriezeGroup::ALL
        .iter()
        .map(|g| format!("{g} {}", g.patterson_symmetry()))
        .collect();
    println!("frieze groups: {}", frieze.join(", "));
}
