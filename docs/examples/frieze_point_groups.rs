//! The point groups of the frieze groups: each a setting of a plane point group, the one whose
//! operations are the linear parts of the frieze group.

use symcrys::CatalogueKey;
use symcrys::frieze_groups::FriezeGroup;

fn main() {
    for &group in FriezeGroup::ALL {
        let point_group = group.standard_setting().point_group();
        let operations: Vec<String> = point_group
            .operations()
            .iter()
            .map(ToString::to_string)
            .collect();
        println!(
            "{group}: {}, setting {} ({point_group}): {}",
            point_group.key(),
            point_group.number(),
            operations.join(" ")
        );
    }
}
