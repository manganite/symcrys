//! The restrictions on the parameters of the cell in each setting of the holohedries, of space
//! and of the plane, by the crystal system and the axes of the setting: the parameters to be
//! determined, the equal ones, the fixed angles and the angles taken non-acute.

use symcrys::lattices::{CellRestrictions, LatticeSystem, PlaneLatticeSystem};

/// The texts of a list, separated by `separator`.
fn joined<T: ToString>(items: impl IntoIterator<Item = T>, separator: &str) -> String {
    let texts: Vec<String> = items.into_iter().map(|x| x.to_string()).collect();
    texts.join(separator)
}

/// The restrictions in one line.
fn described(restrictions: &CellRestrictions) -> String {
    let mut parts = vec![joined(&restrictions.parameters, ", ")];
    parts.extend(
        restrictions
            .equal_parameters
            .iter()
            .map(|e| joined(e, " = ")),
    );
    let fixed = restrictions.fixed_angles.iter();
    parts.extend(fixed.map(|(angle, degrees)| format!("{angle} = {degrees:.1}°")));
    let non_acute = restrictions.non_acute_angles.iter();
    parts.extend(non_acute.map(|angle| format!("{angle} ≥ 90.0°")));
    parts.join("; ")
}

fn main() {
    for system in LatticeSystem::ALL {
        let holohedry = system.holohedry();
        for setting in holohedry.settings() {
            let frame = match (setting.axes(), setting.unique_axis()) {
                (Some(axes), _) => format!(", {axes}"),
                (None, Some(unique)) => format!(", unique axis {unique}"),
                (None, None) => String::new(),
            };
            let restrictions = described(&setting.cell_restrictions());
            let crystal_system = holohedry.crystal_system();
            println!("{setting} ({crystal_system}{frame}): {restrictions}");
        }
    }
    for plane in PlaneLatticeSystem::ALL {
        let holohedry = plane.holohedry();
        for setting in holohedry.settings() {
            let restrictions = described(&setting.cell_restrictions());
            let crystal_system = holohedry.crystal_system();
            println!("plane, {setting} ({crystal_system}): {restrictions}");
        }
    }
}
