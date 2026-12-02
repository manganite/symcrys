//! The Wyckoff positions and edge forms of the ten plane point groups (ITA 2016 Table 3.2.3.1,
//! pp. 742–744), computed from the operations of a setting: the positions of the directions of the
//! plane with their coordinate doublets, and per position its edge forms, the crystal forms of a
//! two-dimensional crystal, basic form first, then a limiting form where there is one.
//!
//! The rules are those of symcrys `docs/conventions.md`, "Positions and edge forms of the plane
//! point groups":
//!
//! - The positions are those of the symmorphic plane group of the setting (`p3m1` for `3m1`) that
//!   consist of lines through the origin, with their doublets and oriented symbols and in their
//!   order, the letters counted again from a. The point at the origin and the point forms are left
//!   out, as for the crystal classes.
//! - The first edge of a special position is fixed by the stabiliser of one of its directions; of
//!   the edges with such a stabiliser it is the one with h ≥ 0, k ≥ 0 and the greatest h (`1,0`
//!   before `0,1`). The general position has `h,k` (`h,k,i` with hexagonal axes).
//! - The kind of a form follows from its number n of edges and whether a rotation of the lattice
//!   through 360°/n permutes them ([`PlaneCrystalFormType`]).
//! - A limiting form of the general position is the form of an edge fixed by no operation of the
//!   group but by a mirror of the lattice, where its kind differs from that of the general form
//!   (ITA 2016 § 3.2.1.2.2, p. 723).

use super::CrystalForm;
use crate::analysis::orbits::Direction;
use crate::analysis::wyckoff::WyckoffPosition;
use crate::catalogue::{Cache, PlaneCrystalFormType, PlaneCrystalSystem, PlanePointGroup, Setting};
use crate::error::Result;
use crate::lattice::indices::SymbolicIndices;
use crate::math::{Matrix, Vector};
use crate::op::PointOp;

/// The operations of a plane point group have small entries: no image of a small edge overflows.
const SMALL: &str = "the operations and edges of a plane point group have small entries";

/// Values of h and k so general that only the identity fixes the edge (h k) in any plane point
/// group.
const GENERAL_EDGE: [i64; 2] = [5, 2];

/// The largest magnitude of an index among the edges searched for a first or a limiting edge:
/// every mirror line of a plane lattice is normal to an edge with indices of at most 2.
const CANDIDATE_BOUND: i64 = 2;

/// The positions and forms of one setting.
struct Rows {
    positions: Box<[WyckoffPosition<2>]>,
    forms: Box<[CrystalForm<2>]>,
}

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

/// The image of the edge under an operation, (hk)·W⁻¹.
fn image(op: &PointOp<2>, edge: [i64; 2]) -> [i64; 2] {
    *op.face(&Vector::new(edge)).expect(SMALL).components()
}

/// The edges of the form of an edge, each once, in the order the operations reach them.
fn edge_orbit(ops: &[PointOp<2>], edge: [i64; 2]) -> Vec<[i64; 2]> {
    let mut orbit: Vec<[i64; 2]> = Vec::new();
    for op in ops {
        let e = image(op, edge);
        if !orbit.contains(&e) {
            orbit.push(e);
        }
    }
    orbit
}

/// The indices of the operations that fix an edge.
fn stabiliser(ops: &[PointOp<2>], edge: [i64; 2]) -> Vec<usize> {
    (0..ops.len())
        .filter(|&i| image(&ops[i], edge) == edge)
        .collect()
}

/// The order of a rotation of the plane (det 1) from its trace, 2 cos(360°/n).
fn rotation_order(w: &Matrix<i64, 2>) -> Option<usize> {
    match w.trace().expect(SMALL) {
        2 => Some(1),
        -2 => Some(2),
        0 => Some(4),
        -1 => Some(3),
        1 => Some(6),
        _ => None,
    }
}

/// The kind of the form of an edge: its number n of edges, and whether a rotation of the holohedry
/// through 360°/n permutes them.
fn form_type(ops: &[PointOp<2>], holohedry: &[PointOp<2>], edge: [i64; 2]) -> PlaneCrystalFormType {
    let orbit = edge_orbit(ops, edge);
    let n = orbit.len();
    let regular = holohedry.iter().any(|w| {
        w.linear_part().det() == Ok(1)
            && rotation_order(w.linear_part()) == Some(n)
            && orbit.iter().all(|&e| orbit.contains(&image(w, e)))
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

/// Miller indices of an edge as ITA writes them: (hk), or (hki) with i = −(h + k) for hexagonal
/// axes.
fn notation(edge: [i64; 2], hexagonal: bool) -> SymbolicIndices<2> {
    let [h, k] = edge;
    let text = if hexagonal {
        format!("{h},{k},{}", -(h + k))
    } else {
        format!("{h},{k}")
    };
    text.parse()
        .expect("indices written by the crate read back")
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

/// The positions and forms of a setting, general position first, then by descending letter.
fn rows(setting: Setting<PlanePointGroup>) -> Rows {
    let ops = setting.operations();
    let system = setting.key().crystal_system();
    let holohedry = system.holohedry().default_setting().operations();
    let hexagonal = system == PlaneCrystalSystem::Hexagonal;
    let plane = setting
        .symmorphic_plane_group()
        .default_setting()
        .wyckoff_positions();
    // The special positions of the plane group that are lines through the origin, letter a first.
    let lines: Vec<_> = plane[1..]
        .iter()
        .rev()
        .filter(|p| {
            let first = &p.coordinates()[0];
            !first.linear.is_zero() && first.constant.is_zero()
        })
        .collect();
    let candidates = candidate_edges();
    let general_type = form_type(ops, holohedry, GENERAL_EDGE);
    let general = &plane[0];
    let letter =
        |i: usize| char::from(b'a' + u8::try_from(i).expect("at most two special positions"));
    let general_position = WyckoffPosition {
        letter: letter(lines.len()),
        multiplicity: general.multiplicity(),
        site_symmetry: general.site_symmetry().into(),
        coordinates: general.coordinates().into(),
        miller_indices: (if hexagonal { "h,k,i" } else { "h,k" })
            .parse()
            .expect("indices written by the crate read back"),
        site_symmetry_operations: Box::new([0]),
    };
    let mut forms = vec![form(
        &general_position,
        true,
        general_type,
        general_position.miller_indices,
    )];
    // Limiting forms: one per orbit of the candidate edges fixed by a mirror of the lattice only.
    let mut seen: Vec<[i64; 2]> = Vec::new();
    for &e in &candidates {
        if seen.contains(&e) || stabiliser(ops, e).len() != 1 || stabiliser(holohedry, e).len() == 1
        {
            continue;
        }
        let orbit = edge_orbit(ops, e);
        seen.extend(&orbit);
        let kind = form_type(ops, holohedry, e);
        if kind != general_type {
            forms.push(form(
                &general_position,
                false,
                kind,
                notation(first_edge(&orbit), hexagonal),
            ));
        }
    }
    let mut positions = vec![general_position];
    let mut special = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let first = &line.coordinates()[0];
        let direction = first
            .linear
            .checked_apply(&Vector::new([1, 1]))
            .expect(SMALL);
        let site: Vec<usize> = (0..ops.len())
            .filter(|&j| ops[j].linear_part().checked_apply(&direction) == Ok(direction))
            .collect();
        // The edges fixed by the stabiliser of the first direction, and their images: the
        // stabiliser of g·e is g·stab(e)·g⁻¹, so these are the edges fixed by the stabiliser of
        // some direction of the position.
        let edges: Vec<[i64; 2]> = candidates
            .iter()
            .filter(|&&e| stabiliser(ops, e) == site)
            .flat_map(|&e| edge_orbit(ops, e))
            .collect();
        let edge = first_edge(&edges);
        let kind = form_type(ops, holohedry, edge);
        assert_eq!(
            kind.edges(),
            line.multiplicity(),
            "the form of the first edge of a position has its multiplicity"
        );
        let position = WyckoffPosition {
            letter: letter(i),
            multiplicity: line.multiplicity(),
            site_symmetry: line.site_symmetry().into(),
            coordinates: line.coordinates().into(),
            miller_indices: notation(edge, hexagonal),
            site_symmetry_operations: stabiliser(ops, edge).into(),
        };
        special.push(form(&position, true, kind, position.miller_indices));
        positions.push(position);
    }
    // The special positions and their forms from the last letter.
    positions[1..].reverse();
    special.reverse();
    forms.extend(special);
    Rows {
        positions: positions.into(),
        forms: forms.into(),
    }
}

static ROWS: Cache<PlanePointGroup, Box<[Rows]>> = Cache::new();

fn of(setting: Setting<PlanePointGroup>) -> &'static Rows {
    let all = ROWS.get(setting.key(), |group| {
        group.settings().iter().map(|&s| rows(s)).collect()
    });
    &all[setting.index() - 1]
}

impl Setting<PlanePointGroup> {
    /// The Wyckoff positions of the directions of the plane, as ITA 2016 Table 3.2.3.1
    /// (pp. 742–744) prints them: general position first, then by descending letter, each with its
    /// multiplicity, oriented site-symmetry symbol, coordinate doublets, the first edge of its
    /// basic form and the operations that fix that edge. The point at the origin, not a direction,
    /// is left out.
    ///
    /// ```
    /// use symcrys_next::catalogue::PlanePointGroup;
    ///
    /// let positions = PlanePointGroup::_4Mm.default_setting().wyckoff_positions();
    /// let b = &positions[1];
    /// assert_eq!((b.letter(), b.multiplicity(), b.site_symmetry()), ('b', 4, "..m"));
    /// assert_eq!(b.coordinates()[0].to_string(), "x,x");
    /// assert_eq!(b.miller_indices().to_string(), "1,1");
    /// ```
    #[must_use]
    pub fn wyckoff_positions(self) -> &'static [WyckoffPosition<2>] {
        &of(self).positions
    }

    /// The edge forms, the crystal forms of a two-dimensional crystal, as ITA 2016 Table 3.2.3.1
    /// (pp. 742–744) prints them: per Wyckoff position, in the order of
    /// [`wyckoff_positions`](Self::wyckoff_positions), the basic form, then a limiting form where
    /// there is one, each with its kind and first edge (`h,k`, `1,0`; `h,k,i`, `1,1,-2` with
    /// hexagonal axes).
    ///
    /// ```
    /// use symcrys_next::catalogue::{PlaneCrystalFormType, PlanePointGroup};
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
        &of(self).forms
    }

    /// The Wyckoff position of a lattice direction `[uv]` or an edge (hk): the one whose first
    /// edge has a site symmetry conjugate to that of the direction, decided exactly.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Panics
    ///
    /// Where a site symmetry is that of no position, a fault of the crate.
    pub fn wyckoff_position<D: Direction<2>>(
        self,
        direction: D,
    ) -> Result<&'static WyckoffPosition<2>> {
        let site = self.site_symmetry(direction)?.operations;
        let group = self.group();
        let table = group
            .table()
            .expect("the product table of a plane point group fits");
        let order = group.order();
        let product = |a: usize, b: usize| usize::from(table[a * order + b]);
        Ok(self
            .wyckoff_positions()
            .iter()
            .find(|p| {
                (0..order).any(|g| {
                    let inverse = usize::from(group.inverse(
                        u16::try_from(g).expect("the order of a plane point group is at most 12"),
                    ));
                    let mut conjugate: Vec<usize> = site
                        .iter()
                        .map(|&h| product(product(g, h), inverse))
                        .collect();
                    conjugate.sort_unstable();
                    conjugate[..] == p.site_symmetry_operations[..]
                })
            })
            .expect("every site symmetry of a plane point group is that of one of its positions"))
    }
}

#[cfg(test)]
mod tests;
