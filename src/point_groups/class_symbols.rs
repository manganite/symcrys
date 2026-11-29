//! Computed short and full Hermann–Mauguin symbols of the settings of the 32 crystal classes.

use std::collections::HashSet;

use crate::error::Result;
use crate::lattice::{CrystalFamily, crystal_family};
use crate::linalg::{Vec3, apply, normalize};
use crate::point_groups::class_data::{
    class_data, setting_basis, setting_cartesian_operations, setting_symmetry_directions,
};
use crate::point_groups::keys::PointGroupKey;
use crate::point_groups::rotations::{ElementsAlong, OperationKind, element_of, elements_along};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ClassSymbols {
    pub short: String,
    pub full: String,
}

fn position_symbol(el: ElementsAlong) -> String {
    if el.mirror && el.rotation.is_multiple_of(2) {
        format!("{}/m", el.rotation)
    } else if el.mirror && el.rotation == 3 {
        "-6".to_string()
    } else if el.mirror {
        "m".to_string()
    } else if el.rotoinversion == 3 || el.rotoinversion == 4 {
        format!("-{}", el.rotoinversion)
    } else {
        el.rotation.to_string()
    }
}

/// Computes the ITC short and full Hermann–Mauguin symbols of `(key, index)` from its symmetry
/// elements along the symmetry directions of ITA Table 2.1.3.1.
#[allow(clippy::cast_precision_loss)]
pub(crate) fn class_setting_symbols(key: PointGroupKey, index: usize) -> Result<ClassSymbols> {
    let family = crystal_family(class_data(key).crystal_system);
    let cart_ops = setting_cartesian_operations(key, index)?;
    let mut elements = Vec::with_capacity(cart_ops.len());
    for m in cart_ops {
        let el = element_of(m)?;
        elements.push((el.kind, el.n, el.axis));
    }

    let mut positions: Vec<String> = if family == CrystalFamily::Triclinic {
        let has_inv = elements
            .iter()
            .any(|(kind, _, _)| *kind == OperationKind::Inversion);
        vec![if has_inv { "-1" } else { "1" }.to_string()]
    } else {
        let basis = setting_basis(key, index)?;
        let dirs = setting_symmetry_directions(key, index)?;
        let mut pos = Vec::with_capacity(dirs.len());
        for dir_list in dirs {
            let mut seen = HashSet::new();
            let mut chosen = None;
            for &uvw in *dir_list {
                let v: Vec3 = [uvw[0] as f64, uvw[1] as f64, uvw[2] as f64];
                let sym = position_symbol(elements_along(&elements, normalize(apply(basis, v))));
                if seen.insert(sym.clone()) {
                    chosen = Some(sym);
                }
            }
            assert_eq!(
                seen.len(),
                1,
                "inconsistent symmetry direction symbol for {key} setting {index}"
            );
            pos.push(chosen.expect("at least one direction per position"));
        }
        if family == CrystalFamily::Cubic && pos.last().is_some_and(|p| p == "1") {
            pos.pop();
        } else if family != CrystalFamily::Monoclinic && pos[1..].iter().all(|p| p == "1") {
            pos.truncate(1);
        }
        pos
    };

    let full = positions.join(" ");
    let short: String = positions
        .drain(..)
        .filter(|p| family != CrystalFamily::Monoclinic || p != "1")
        .map(|p| {
            if (p == "2/m" && family != CrystalFamily::Monoclinic)
                || (p == "4/m" && family == CrystalFamily::Cubic)
            {
                "m".to_string()
            } else {
                p
            }
        })
        .collect();

    Ok(ClassSymbols { short, full })
}
