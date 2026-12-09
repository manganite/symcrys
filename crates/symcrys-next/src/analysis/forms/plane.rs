//! The edge forms of the ten plane point groups (ITA 2016 Table 3.2.3.1, pp. 742–744), the crystal
//! forms of a two-dimensional crystal, computed from the operations of a setting and its Wyckoff
//! positions: per position its basic form, then a limiting form where there is one. The edges of a
//! form and the operations that fix an edge are those of the orbits of faces of every point group
//! ([`Setting::orbit`], [`Setting::site_symmetry`]); the first edge of a position and the
//! indices as ITA writes them are those of its Wyckoff position.
//!
//! The rules are those of `docs/conventions.md`, "Crystal forms":
//!
//! - The basic form of a position is the form of its first edge.
//! - The kind of a form follows from its number n of edges and whether a rotation of the lattice
//!   through 360°/n permutes them ([`PlaneCrystalFormType`]).
//! - A limiting form of the general position is the form of an edge fixed by no operation of the
//!   group but by a mirror of the lattice, where its kind differs from that of the general form
//!   (ITA 2016 § 3.2.1.2.2, p. 723); its first edge is, of the edges of the form with h ≥ 0 and
//!   k ≥ 0, the one with the greatest h (`1,0` before `0,1`).

use super::CrystalForm;
use crate::analysis::classification::classify;
use crate::analysis::orbits;
use crate::analysis::wyckoff::WyckoffPosition;
use crate::analysis::wyckoff::faces::{faced, format_face, with_values};
use crate::catalogue::{Cache, PlaneCrystalFormType, PlaneCrystalSystem, PlanePointGroup, Setting};
use crate::lattice::Hkl;
use crate::lattice::indices::SymbolicIndices;
use crate::math::Vector;
use crate::op::PointOp;

/// The operations of a plane point group have small entries: no image of a small edge overflows.
const SMALL: &str = "the operations and edges of a plane point group have small entries";

/// Values of h and k so general that only the identity fixes the edge (h k) in any plane point
/// group.
const GENERAL_EDGE: [i64; 2] = [5, 2];

/// The largest magnitude of an index among the edges searched for a limiting edge: every mirror
/// line of a plane lattice is normal to an edge with indices of at most 2.
const CANDIDATE_BOUND: i64 = 2;

/// The primitive edges with indices of at most [`CANDIDATE_BOUND`], h then k ascending.
fn candidate_edges() -> Vec<[i64; 2]> {
    let range = -CANDIDATE_BOUND..=CANDIDATE_BOUND;
    range
        .clone()
        .flat_map(|h| range.clone().map(move |k| [h, k]))
        .filter(|&[h, k]| {
            crate::math::integer::gcd_u128(
                u128::from(h.unsigned_abs()),
                u128::from(k.unsigned_abs()),
            ) == 1
        })
        .collect()
}

/// The edges of the form of an edge, each once, in the order the operations reach them.
fn edge_orbit<const N: usize>(ops: &[PointOp<N>], edge: [i64; N]) -> Vec<[i64; N]> {
    let orbit = orbits::orbit(ops, Hkl(edge)).expect(SMALL);
    orbit.into_iter().map(|entry| entry.image.0).collect()
}

/// Whether an operation other than the identity fixes the edge.
fn is_special<const N: usize>(ops: &[PointOp<N>], edge: [i64; N]) -> bool {
    !orbits::site_symmetry(ops, Hkl(edge)).expect(SMALL).general
}

/// The kind of the form of an edge: its number n of edges, and whether a rotation of the holohedry
/// through 360°/n permutes them.
fn form_type(ops: &[PointOp<2>], holohedry: &[PointOp<2>], edge: [i64; 2]) -> PlaneCrystalFormType {
    let orbit = edge_orbit(ops, edge);
    let n = orbit.len();
    let regular = holohedry.iter().any(|w| {
        w.linear_part().det() == Ok(1)
            && classify(w.linear_part()).ok().map(|c| usize::from(c.n)) == Some(n)
            && orbit
                .iter()
                .all(|&e| orbit.contains(w.face(&Vector::new(e)).expect(SMALL).components()))
    });
    PlaneCrystalFormType::of(n, regular).expect("every form of a plane point group has a kind")
}

/// The edge that stands for a set of edges: of those with h ≥ 0 and k ≥ 0 the first with the
/// greatest h (`1,0` before `0,1`).
fn first_edge(edges: &[[i64; 2]]) -> [i64; 2] {
    let mut first: Option<[i64; 2]> = None;
    for &e in edges.iter().filter(|e| e[0] >= 0 && e[1] >= 0) {
        if first.is_none_or(|f| e[0] > f[0]) {
            first = Some(e);
        }
    }
    first.expect("a set of edges closed under a plane point group has one with h, k ≥ 0")
}

/// A crystal form of the plane.
fn form(
    position: &WyckoffPosition<2>,
    basic: bool,
    form_type: PlaneCrystalFormType,
    miller_indices: SymbolicIndices<2>,
) -> CrystalForm<2> {
    CrystalForm {
        letter: position.letter(),
        multiplicity: position.multiplicity(),
        site_symmetry: position.site_symmetry().into(),
        basic,
        form_type,
        miller_indices,
        condition: None,
    }
}

/// The forms of a setting, by its positions: general position first, then by descending letter.
fn forms(setting: Setting<PlanePointGroup>) -> Box<[CrystalForm<2>]> {
    let ops = setting.operations();
    let system = setting.key().crystal_system();
    let holohedry = system.holohedry().default_setting().operations();
    let hexagonal = system == PlaneCrystalSystem::Hexagonal;
    // The origin `o` is no position of edges.
    let positions: Vec<_> = faced(setting.wyckoff_positions()).collect();
    let (general, general_face) = positions[0];
    let general_type = form_type(ops, holohedry, GENERAL_EDGE);
    let mut forms = vec![form(general, true, general_type, general_face)];
    // Limiting forms: one per orbit of the candidate edges fixed by a mirror of the lattice only.
    let mut seen: Vec<[i64; 2]> = Vec::new();
    for e in candidate_edges() {
        if seen.contains(&e) || is_special(ops, e) || !is_special(holohedry, e) {
            continue;
        }
        let orbit = edge_orbit(ops, e);
        seen.extend(&orbit);
        let kind = form_type(ops, holohedry, e);
        if kind != general_type {
            // The first edge is primitive with h, k ≥ 0, so that it is the edge with its first
            // non-zero index positive that the notation of a face writes.
            let indices = format_face(&[first_edge(&orbit)], hexagonal)
                .parse()
                .expect("indices written by the crate read back");
            forms.push(form(general, false, kind, indices));
        }
    }
    for &(position, face) in &positions[1..] {
        let edge = with_values(&face);
        let kind = form_type(ops, holohedry, edge);
        assert_eq!(
            kind.edges(),
            position.multiplicity(),
            "the form of the first edge of a position has its multiplicity"
        );
        forms.push(form(position, true, kind, face));
    }
    forms.into()
}

static FORMS: Cache<PlanePointGroup, Box<[Box<[CrystalForm<2>]>]>> = Cache::new();

impl Setting<PlanePointGroup> {
    /// The edge forms, the crystal forms of a two-dimensional crystal, as ITA 2016 Table 3.2.3.1
    /// (pp. 742–744) prints them: per Wyckoff position, in the order of
    /// [`wyckoff_positions`](Self::wyckoff_positions), the basic form, then a limiting form where
    /// there is one, each with its kind and first edge (`h,k`, `1,0`; `h,k,i`, `1,1,-2` with
    /// hexagonal axes).
    ///
    /// ```
    /// use symcrys_next::plane_point_groups::{PlaneCrystalFormType, PlanePointGroup};
    ///
    /// let forms = PlanePointGroup::_3M.default_setting().crystal_forms();
    /// let kinds: Vec<_> = forms.iter().map(|f| f.form_type()).collect();
    /// assert_eq!(
    ///     kinds,
    ///     [
    ///         PlaneCrystalFormType::Ditrigon,
    ///         PlaneCrystalFormType::Hexagon,
    ///         PlaneCrystalFormType::Trigon
    ///     ]
    /// );
    /// assert_eq!(forms[1].miller_indices().to_string(), "1,1,-2");
    /// ```
    #[must_use]
    pub fn crystal_forms(self) -> &'static [CrystalForm<2>] {
        let all = FORMS.get(self.key(), |group| {
            group.settings().iter().map(|&s| forms(s)).collect()
        });
        &all[self.index() - 1]
    }
}

#[cfg(test)]
mod tests;
