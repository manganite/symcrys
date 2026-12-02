//! The restrictions on the conventional cell of each crystal system of the plane, computed from
//! its holohedry.

use super::{PlaneCrystalSystem, PlanePointGroup};
use crate::catalogue::CatalogueKey;
use crate::lattice::{CellAngle, CellParameter, CellRestrictions};
use crate::math::normal_form::nullspace;

impl PlaneCrystalSystem {
    /// The holohedry: the point group of the lattices of the system, of its plane point groups the
    /// one of the highest order (`2`, `2mm`, `4mm`, `6mm`; ITA 2016 Table 2.1.1.1, p. 143, the
    /// groups in full boxes).
    pub(crate) fn holohedry(self) -> PlanePointGroup {
        PlanePointGroup::ALL
            .iter()
            .copied()
            .filter(|g| g.crystal_system() == self)
            .max_by_key(|g| g.order())
            .expect("every crystal system of the plane has a plane point group")
    }

    /// The restrictions on the parameters a, b, γ of the conventional cell (ITA 2016 Table
    /// 2.1.1.1, p. 143): oblique none, rectangular γ = 90°, square a = b and γ = 90°, hexagonal
    /// a = b and γ = 120°.
    ///
    /// They are computed from the holohedry: the metric tensors G = [[a², ab cos γ], [ab cos γ,
    /// b²]] that every operation W of the holohedry keeps (`WᵀGW = G`) form a linear space. a = b
    /// where g₁₁ = g₂₂ throughout it; γ is fixed where cos γ is the same for every G of it, which
    /// for the four holohedries of the plane is where g₁₂ = 0 throughout (90°) or a = b and the
    /// space is a line (cos γ = g₁₂/g₁₁, 120° for the hexagonal system); the parameters to be
    /// determined are the others. Convention data:
    /// an angle that the holohedry leaves free, γ of the oblique system, is taken non-acute
    /// (ITA 2016 Table 2.1.1.1, p. 143, footnote §).
    pub fn cell_restrictions(self) -> CellRestrictions {
        use CellParameter::{A, B};
        // One row per entry g₁₁, g₁₂, g₂₂ of WᵀGW − G, linear in (g₁₁, g₁₂, g₂₂).
        let mut rows = Vec::new();
        for op in self.holohedry().default_setting().operations() {
            let w = op.linear_part().rows();
            for (i, j) in [(0, 0), (0, 1), (1, 1)] {
                let mut row = [0; 3];
                for (k, w_k) in w.iter().enumerate() {
                    for (l, w_l) in w.iter().enumerate() {
                        row[slot(k, l)] += w_k[i] * w_l[j];
                    }
                }
                row[slot(i, j)] -= 1;
                rows.push(row);
            }
        }
        // What is read off is a property of the space, not of its basis.
        let space = nullspace(&rows);
        let equal = space.iter().all(|g| g[0] == g[2]);
        let gamma = if space.iter().all(|g| g[1] == 0) {
            Some(90.0)
        } else if let [g] = space[..]
            && equal
        {
            Some(angle_of_cosine(g[1], g[0]))
        } else {
            None
        };
        let mut parameters = vec![A];
        if !equal {
            parameters.push(B);
        }
        if gamma.is_none() {
            parameters.push(CellParameter::Gamma);
        }
        CellRestrictions {
            parameters,
            equal: if equal { vec![vec![A, B]] } else { Vec::new() },
            fixed_angles: gamma
                .map(|angle| (CellAngle::Gamma, angle))
                .into_iter()
                .collect(),
            non_acute: if gamma.is_none() {
                vec![CellAngle::Gamma]
            } else {
                Vec::new()
            },
        }
    }
}

/// The index of the entry (k, l) of G among (g₁₁, g₁₂, g₂₂).
const fn slot(k: usize, l: usize) -> usize {
    k + l
}

/// The angle in degrees whose cosine is g₁₂/g₁₁, exactly.
///
/// # Panics
///
/// Where the cosine is not 0 or ±1/2, the cosines a holohedry of the plane fixes: a fault of the
/// crate's data.
fn angle_of_cosine(g12: i64, g11: i64) -> f64 {
    if g12 == 0 {
        90.0
    } else if 2 * g12 == -g11 {
        120.0
    } else if 2 * g12 == g11 {
        60.0
    } else {
        unreachable!("a holohedry of the plane fixes cos γ to 0 or ±1/2, not {g12}/{g11}")
    }
}
