//! The crystal systems of space and of the plane, each with its classes, its crystal family and
//! the lattice systems on whose lattices its classes act.

use symcrys::CatalogueKey;
use symcrys::crystal_classes::{CrystalClass, CrystalSystem};
use symcrys::plane_point_groups::{PlaneCrystalSystem, PlanePointGroup};

/// The texts of a list, separated by commas.
fn joined<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    let texts: Vec<String> = items.into_iter().map(|x| x.to_string()).collect();
    texts.join(", ")
}

fn main() {
    for system in CrystalSystem::ALL {
        let classes = CrystalClass::ALL
            .iter()
            .filter(|c| c.crystal_system() == system);
        let family = system.crystal_family();
        let lattices = joined(system.lattice_systems());
        println!(
            "{system}: {}; crystal family {family} ({}); lattice systems {lattices}",
            joined(classes),
            family.symbol()
        );
    }
    for plane in PlaneCrystalSystem::ALL {
        let groups = PlanePointGroup::ALL
            .iter()
            .filter(|g| g.crystal_system() == plane);
        let family = plane.crystal_family();
        let lattices = joined(plane.lattice_systems());
        println!(
            "plane, {plane}: {}; crystal family {family} ({}); lattice systems {lattices}",
            joined(groups),
            family.symbol()
        );
    }
}
