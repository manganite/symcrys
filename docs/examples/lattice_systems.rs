//! The lattice systems of space and of the plane, each with its Bravais lattices and its
//! holohedry, and which Bravais lattices are centred.

use symcrys::lattices::{LatticeSystem, PlaneLatticeSystem};

/// A Bravais lattice, marked where it is centred.
fn marked(symbol: impl std::fmt::Display, centred: bool) -> String {
    if centred {
        format!("{symbol} (centred)")
    } else {
        symbol.to_string()
    }
}

fn main() {
    for system in LatticeSystem::ALL {
        let lattices: Vec<String> = system
            .bravais_lattices()
            .iter()
            .map(|l| marked(l, l.is_centred()))
            .collect();
        let holohedry = system.holohedry();
        println!("{system}: {}; holohedry {holohedry}", lattices.join(", "));
    }
    for plane in PlaneLatticeSystem::ALL {
        let lattices: Vec<String> = plane
            .bravais_lattices()
            .iter()
            .map(|l| marked(l, l.is_centred()))
            .collect();
        let holohedry = plane.holohedry();
        println!(
            "plane, {plane}: {}; holohedry {holohedry}",
            lattices.join(", ")
        );
    }
}
