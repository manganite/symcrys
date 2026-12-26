//! A setting prepared for the computation of its crystal forms, in the basis its holohedry is
//! given in: the faces as subspaces of rows, their orbits and site symmetries, the subspaces of
//! the limiting forms and the rules that pick and order them.

use std::convert::Infallible;

use super::faces::{fixed_faces, format_face};
use super::types::{form_type, primitive};
use super::{FaceOrder, FormFamily, FormFrame, FormTypeData};
use crate::analysis::wyckoff::point::positions_of;
use crate::analysis::wyckoff::subspaces::{
    PivotOrder, SMALL, Vectors, apply_to_face, face_rank, key, orbit, pivot_rank, rows,
};
use crate::basis::indices::SymbolicIndices;
use crate::basis::{CoordinateChange, Hkl, invariant_sum};
use crate::catalogue::Setting;
use crate::group::action;
use crate::math::Matrix;
use crate::math::normal_form::{nullspace, primitive_echelon};
use crate::math::rational::over_common_denominator;

/// The diagonal of a positive definite form whose average over a holohedry is the metric of the
/// faces of a cell of its crystal family with no special ratio of lengths and no special angle, so
/// that no form is special by the metric: with c = a a tetragonal dipyramid on (hhl) could be an
/// octahedron. Its entries off the diagonal are i + j, so that in three dimensions it is [[5, 1,
/// 2], [1, 7, 3], [2, 3, 13]], whose averages are 5 : 7 : 13 (orthorhombic), 6 : 13 (tetragonal)
/// and a*² : c*² = 22 : 39 with γ* = 60° (hexagonal); in the plane [[5, 1], [1, 7]]. The tests
/// check that the types of the forms of small faces do not depend on it. Sample data of the
/// computation, not a tolerance.
const GENERAL_DIAGONAL: &[i64] = &[5, 7, 13];

/// The coefficients of the sample faces of a subspace of dimension 1, 2 and 3 in its basis: small
/// and in general position, so that the face of least site symmetry in the holohedry is among
/// them. Sample data of the computation, not a tolerance.
const SAMPLES: &[&[&[i64]]] = &[
    &[&[1]],
    &[&[1, 3], &[3, 1], &[2, 5], &[5, 2]],
    &[&[5, 3, 1], &[1, 3, 5], &[3, 5, 1]],
];

/// The general form of N dimensions ([`GENERAL_DIAGONAL`]).
fn general_form<const N: usize>() -> Matrix<i64, N> {
    Matrix::new(std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if i == j {
                GENERAL_DIAGONAL[i]
            } else {
                i64::try_from(i + j).expect("a small dimension")
            }
        })
    }))
}

/// The sum of the vectors of a basis with the coefficients c.
fn combine<const N: usize>(basis: &[[i64; N]], c: &[i64]) -> [i64; N] {
    std::array::from_fn(|j| basis.iter().zip(c).map(|(v, c)| c * v[j]).sum())
}

/// A basis of the coefficient vectors c of length n ≤ N with A·c = 0, A of n columns.
fn nullspace_n<const N: usize>(equations: &[Vec<i64>], n: usize) -> Vec<Vec<i64>> {
    // Pad to N columns and keep the padding at zero.
    let mut rows: Vec<[i64; N]> = equations
        .iter()
        .map(|e| std::array::from_fn(|j| if j < n { e[j] } else { 0 }))
        .collect();
    rows.extend((n..N).map(|j| std::array::from_fn(|i| i64::from(i == j))));
    nullspace(&rows)
        .into_iter()
        .map(|v| v[..n].to_vec())
        .collect()
}

/// The primitive indices of the face h in the basis the change leads to.
fn carried<const N: usize>(h: [i64; N], change: &CoordinateChange<N>) -> [i64; N] {
    let face = change.face(Hkl(h)).expect(SMALL);
    let (indices, _) = over_common_denominator(&[*face.components()]).expect(SMALL);
    primitive(indices[0])
}

/// A setting prepared for the computation, in its working basis: its own, or that of its
/// holohedry where the family gives a change into it.
pub(super) struct Work<const N: usize> {
    /// The operations of the setting in the working basis.
    pub(super) ops: Vec<[[i64; N]; N]>,
    /// The operations of the holohedry.
    pub(super) holohedry: Vec<[[i64; N]; N]>,
    /// The letter and the subspace of the first face of each position of faces of the holohedry.
    holohedry_faces: Vec<(char, Vectors<N>)>,
    /// The metric of the faces: Σ W·M·Wᵀ over the holohedry, M the general form.
    pub(super) metric: Matrix<i64, N>,
    /// The change from the basis of the setting into the working basis and the change back, where
    /// the two differ.
    change: Option<(CoordinateChange<N>, CoordinateChange<N>)>,
    order: FaceOrder,
    last_axis_first: bool,
    bravais_miller: bool,
}

impl<const N: usize> Work<N> {
    pub(super) fn new<K: FormFamily<N>>(setting: Setting<K>, frame: &FormFrame<K, N>) -> Self {
        let change = frame
            .change
            .map(|back| (back.inverse().expect(SMALL), back));
        let ops = setting
            .operations()
            .iter()
            .map(|op| match &change {
                Some((into, _)) => rows(
                    &op.transformed(into)
                        .expect("the operations keep the lattice of the holohedry"),
                ),
                None => rows(op),
            })
            .collect();
        let holohedry: Vec<[[i64; N]; N]> = frame.holohedry.operations().iter().map(rows).collect();
        let holohedry_faces = positions_of(frame.holohedry)
            .iter()
            .filter(|p| p.letter() != 'o')
            .map(|p| {
                (
                    p.letter(),
                    fixed_faces(&holohedry, p.site_symmetry_operations()),
                )
            })
            .collect();
        // Σ W·M·Wᵀ, the sum of Wᵀ·M·W over the transposes: (h·W)·G*·(k·W)ᵀ = h·G*·kᵀ.
        let transposes: Vec<Matrix<i64, N>> = holohedry
            .iter()
            .map(|w| Matrix::new(*w).transpose())
            .collect();
        let metric = invariant_sum(&transposes, &general_form()).expect(SMALL);
        Self {
            ops,
            holohedry,
            holohedry_faces,
            metric,
            change,
            order: frame.order,
            last_axis_first: frame.last_axis_first,
            bravais_miller: frame.bravais_miller,
        }
    }

    /// A face of the setting's own basis in the working basis.
    pub(super) fn to_work(&self, h: [i64; N]) -> [i64; N] {
        match &self.change {
            Some((into, _)) => carried(h, into),
            None => h,
        }
    }

    /// A subspace of faces of the working basis in the setting's own, in canonical form.
    pub(super) fn own(&self, space: &[[i64; N]]) -> Vectors<N> {
        let back = |h: [i64; N]| match &self.change {
            Some((_, back)) => carried(h, back),
            None => h,
        };
        key(&space.iter().map(|&h| back(h)).collect::<Vec<_>>())
    }

    pub(super) fn face_stabiliser(group: &[[[i64; N]; N]], h: [i64; N]) -> usize {
        let Ok(stabiliser) =
            action::stabiliser(group, |w| Ok::<_, Infallible>(apply_to_face(w, h) == h));
        stabiliser.len()
    }

    /// The face symmetry of a space of faces: the indices of the operations W of the setting with
    /// h·W = h for every face h of the space, ascending. The relation holds in every basis, so
    /// that the operations and the space of the working basis give it.
    pub(super) fn face_symmetry(&self, space: &[[i64; N]]) -> Box<[usize]> {
        let Ok(stabiliser) = action::stabiliser(&self.ops, |w| {
            Ok::<_, Infallible>(space.iter().all(|&h| apply_to_face(w, h) == h))
        });
        stabiliser.into()
    }

    /// The faces of the form of h, each once, in the order of the operations.
    pub(super) fn face_orbit(&self, h: [i64; N]) -> Vec<[i64; N]> {
        let Ok(faces) = action::images(&self.ops, |w| Ok::<_, Infallible>(apply_to_face(w, h)));
        faces
    }

    /// The sample faces of a subspace with the least site symmetry in the holohedry.
    pub(super) fn generic(&self, space: &[[i64; N]]) -> Vec<[i64; N]> {
        let faces: Vec<[i64; N]> = SAMPLES[space.len() - 1]
            .iter()
            .map(|c| primitive(combine(space, c)))
            .collect();
        let least = faces
            .iter()
            .map(|&h| Self::face_stabiliser(&self.holohedry, h))
            .min()
            .expect("samples");
        faces
            .into_iter()
            .filter(|&h| Self::face_stabiliser(&self.holohedry, h) == least)
            .collect()
    }

    /// The type of the form with these faces, the orbit of the first under the operations.
    pub(super) fn form_type<K: FormFamily<N>>(&self, faces: &[[i64; N]]) -> K::FormType {
        form_type::<K, N>(faces, &self.metric, &self.ops)
    }

    /// The types of the forms of a subspace, of its `general` faces ([`generic`](Self::generic)):
    /// one, or two that differ by the condition on (hhl) of the cubic forms, |h| < |l| first.
    pub(super) fn form_types<K: FormFamily<N>>(&self, general: &[[i64; N]]) -> Vec<K::FormType> {
        let mut out: Vec<K::FormType> = Vec::new();
        for &h in general {
            let k = self.form_type::<K>(&self.face_orbit(h));
            if !out.contains(&k) {
                out.push(k);
            }
        }
        assert!(
            out.len() == 1 || out.iter().all(|k| k.condition().is_some()),
            "the types of one subspace differ by a condition"
        );
        out.sort_by_key(|k| k.place());
        out
    }

    /// The order of the rule for the first face of a form.
    fn rank(&self, s: &[[i64; N]]) -> Vec<i64> {
        match self.order {
            FaceOrder::EarliestPivots => pivot_rank(s, PivotOrder::Earliest),
            FaceOrder::LatestPivots => pivot_rank(s, PivotOrder::Latest),
            FaceOrder::Coefficients => face_rank(s),
        }
    }

    /// The first face ITA prints for a limiting form on the spaces of `orbit`, the orbit of a
    /// subspace of the faces `basic` of the position: of these spaces a listed one, otherwise
    /// by the rule: integer pivots first, then those in `basic`, then the order of the family. In the
    /// working basis.
    pub(super) fn first_of(
        &self,
        orbit: &[Vectors<N>],
        basic: &[[i64; N]],
        listed: &[Vectors<N>],
        used: &mut Vec<Vectors<N>>,
    ) -> Vectors<N> {
        let spaces: Vec<Vectors<N>> = orbit.iter().map(|s| self.own(s)).collect();
        let basic = self.own(basic);
        let in_basic = |s: &Vectors<N>| key(&[basic.clone(), s.clone()].concat()) == basic;
        let integral = |s: &Vectors<N>| {
            let (rows, pivots) = primitive_echelon(s);
            rows.iter().zip(&pivots).all(|(r, &p)| r[p] == 1)
        };
        let rank = |s: &Vectors<N>| {
            let mut r = vec![i64::from(!integral(s)), i64::from(!in_basic(s))];
            r.extend(self.rank(s));
            r
        };
        let first = if let Some(l) = spaces.iter().find(|s| listed.contains(s)) {
            if !used.contains(l) {
                used.push(l.clone());
            }
            l
        } else {
            spaces
                .iter()
                .min_by_key(|s| rank(s))
                .expect("an orbit is not empty")
        };
        first.iter().map(|&h| self.to_work(h)).collect()
    }

    /// The letter of the position of the holohedry whose faces the space is in the orbit of.
    pub(super) fn holohedry_letter(&self, space: &[[i64; N]]) -> char {
        let spaces = orbit(&self.holohedry, space, apply_to_face);
        self.holohedry_faces
            .iter()
            .find(|(_, face)| spaces.contains(face))
            .expect("every face is in a position of the holohedry")
            .0
    }

    /// Whether a space of faces is parallel to the last axis (its last index zero), where the
    /// family orders such faces first.
    pub(super) fn parallel_to_axis(&self, space: &[[i64; N]]) -> bool {
        self.last_axis_first && space.iter().all(|h| h[N - 1] == 0)
    }

    /// The orbit of a space of faces under the operations of the setting.
    pub(super) fn space_orbit(&self, space: &[[i64; N]]) -> Vec<Vectors<N>> {
        orbit(&self.ops, space, apply_to_face)
    }

    /// Whether `a` lies in a space in the orbit of `b`, or is one.
    pub(super) fn lies_in(&self, a: &[[i64; N]], b: &[[i64; N]]) -> bool {
        let holds = |o: &Vectors<N>| key(&[o.as_slice(), a].concat()) == *o;
        holds(&key(b)) || self.space_orbit(b).iter().any(holds)
    }

    /// Whether `a` is a subspace of a space in the orbit of `b`, of fewer dimensions.
    pub(super) fn contained(&self, a: &[[i64; N]], b: &[[i64; N]]) -> bool {
        a.len() < b.len() && self.lies_in(a, b)
    }

    /// The face of a space of the working basis as ITA writes it, in the setting's own basis.
    pub(super) fn face(&self, space: &[[i64; N]]) -> SymbolicIndices<N> {
        format_face(&self.own(space), self.bravais_miller)
    }

    /// The subspaces of the faces `f` of a position that are fixed by an operation of the
    /// holohedry, and their intersections, each once.
    pub(super) fn special_subspaces(&self, f: &[[i64; N]]) -> Vec<Vectors<N>> {
        let mut found: Vec<Vectors<N>> = Vec::new();
        // A single face holds no smaller space of faces.
        if f.len() < 2 {
            return found;
        }
        let add = |s: Vectors<N>, found: &mut Vec<Vectors<N>>| {
            if s.is_empty() || s.len() >= f.len() {
                return;
            }
            let k = key(&s);
            if !found.contains(&k) {
                found.push(k);
            }
        };
        for w in &self.holohedry {
            // Faces h = Σ c_r f_r with h·W = h.
            let equations: Vec<Vec<i64>> = (0..N)
                .map(|j| {
                    f.iter()
                        .map(|&row| apply_to_face(w, row)[j] - row[j])
                        .collect()
                })
                .collect();
            let coefficients = nullspace_n::<N>(&equations, f.len());
            add(
                coefficients.iter().map(|c| combine(f, c)).collect(),
                &mut found,
            );
        }
        // Each round meets the spaces found before it pairwise, in their order. The pair (b, a)
        // gives the space of (a, b), a space met with itself gives itself, and a pair met in an
        // earlier round has its space in the list already: so only the pairs (a, b) with b after
        // a and b new in the last round are met. A line met with another space gives the line or
        // zero, neither new: only the pairs of spaces of two dimensions or more are met.
        let mut normals: Vec<Vectors<N>> = Vec::new();
        let mut done = 0;
        loop {
            let size = found.len();
            normals.extend(found[normals.len()..].iter().map(|s| {
                if s.len() < 2 {
                    Vec::new()
                } else {
                    nullspace(s)
                }
            }));
            let wide: Vec<usize> = (0..size).filter(|&i| found[i].len() >= 2).collect();
            for (k, &i) in wide.iter().enumerate() {
                for &j in wide[k + 1..].iter().filter(|&&j| j >= done) {
                    // The intersection: the space normal to the normals of both.
                    let s = nullspace(&[normals[i].as_slice(), &normals[j]].concat());
                    add(s, &mut found);
                }
            }
            if found.len() == size {
                return found;
            }
            done = size;
        }
    }
}

/// The holohedry of a setting contains it, as the families give it; in tests.
#[cfg(test)]
pub(super) fn holohedry_contains<const N: usize>(work: &Work<N>) -> bool {
    work.ops.iter().all(|w| work.holohedry.contains(w))
}

/// The general form of N dimensions, in tests.
#[cfg(test)]
pub(super) fn general<const N: usize>() -> Matrix<i64, N> {
    general_form()
}
