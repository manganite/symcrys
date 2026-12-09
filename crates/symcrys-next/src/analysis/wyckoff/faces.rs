//! The first faces (edges in the plane) of the Wyckoff positions of the point groups, as ITA 2016
//! Tables 3.2.3.1 and 3.2.3.2 print them in their last column: a linear question, which the crystal
//! forms answer (`crystal_forms`, the edge forms of the plane), each basic form on the first face
//! of its position.

use super::WyckoffPosition;
use super::point::{Family, PointConventions, listed};
use super::subspaces::{
    SMALL, Vectors, apply_to_face, face_rank, key, orbit, pattern_span, rows,
    transpose_minus_identity,
};
use crate::catalogue::Setting;
use crate::lattice::indices::{MillerValues, SymbolicIndices};
use crate::math::normal_form::{nullspace, primitive_echelon};

/// The values of h, k, l substituted into a printed face (edge) to find its site symmetry, the
/// first N of them: any values that keep every printed face in its position give the same result,
/// with hexagonal and rhombohedral axes too.
const REPRESENTATIVE_VALUES: &[i64] = &[3, 2, 1];

/// The representative values of N indices.
pub(crate) fn representative_values<const N: usize>() -> MillerValues {
    let value = |i: usize| (i < N).then(|| REPRESENTATIVE_VALUES[i]);
    MillerValues {
        h: value(0),
        k: value(1),
        l: value(2),
    }
}

/// A face as ITA writes it: numbers for a single face, otherwise the indices as linear forms in
/// the parameters named after the pivots (h, k, l), a sum with its positive terms first (`2k-h`);
/// with hexagonal axes Bravais–Miller indices, the third i, `i` where it is −h − k of two
/// parameters.
pub(crate) fn format_face<const N: usize>(basis: &[[i64; N]], bravais_miller: bool) -> String {
    let (rows, pivots) = primitive_echelon(basis);
    let names = ['h', 'k', 'l'];
    let components: Vec<Vec<i64>> = (0..N)
        .map(|j| rows.iter().map(|r| r[j]).collect())
        .collect();
    let single = rows.len() == 1;
    let linear = |coefficients: &[i64]| -> String {
        let mut terms: Vec<(i64, char)> = coefficients
            .iter()
            .zip(&pivots)
            .filter(|(c, _)| **c != 0)
            .map(|(&c, &p)| (c, names[p]))
            .collect();
        terms.sort_by_key(|(c, _)| *c < 0);
        let mut s = String::new();
        for (c, name) in terms {
            let magnitude = if c.abs() == 1 {
                name.to_string()
            } else {
                format!("{}{name}", c.abs())
            };
            if c < 0 {
                s.push('-');
            } else if !s.is_empty() {
                s.push('+');
            }
            s.push_str(&magnitude);
        }
        if s.is_empty() { "0".to_string() } else { s }
    };
    let text = |c: &[i64]| if single { c[0].to_string() } else { linear(c) };
    let mut out: Vec<String> = components.iter().map(|c| text(c)).collect();
    if bravais_miller {
        let i: Vec<i64> = components[0]
            .iter()
            .zip(&components[1])
            .map(|(a, b)| -(a + b))
            .collect();
        let both = !single
            && pivots.first() == Some(&0)
            && pivots.get(1) == Some(&1)
            && i[0] == -1
            && i[1] == -1
            && i[2..].iter().all(|&c| c == 0);
        out.insert(2, if both { "i".to_string() } else { text(&i) });
    }
    out.join(",")
}

/// A face with the representative values of its indices ([`REPRESENTATIVE_VALUES`]): a face of
/// the position whose site symmetry is that of the position.
pub(crate) fn with_values<const N: usize>(indices: &SymbolicIndices<N>) -> [i64; N] {
    indices
        .substitute(representative_values::<N>())
        .expect("the first face of a position has small indices")
}

/// The first face (edge) of each of the Wyckoff positions of a setting of a point group, in their
/// order, none for the origin `o`: of the general position
/// `h,k,l`; of a special position the face its site group fixes, with hexagonal or rhombohedral
/// axes ([`Frame::ranked_faces`](super::Frame)) the face of its orbit first by
/// [`face_rank`], or the one of the convention data where ITA prints another.
///
/// # Panics
///
/// Where a face of the convention data is in no orbit, a fault of the crate's data.
pub(crate) fn first_faces<K: Family<N>, const N: usize>(
    setting: Setting<K>,
    positions: &[WyckoffPosition<N>],
    tables: &PointConventions<K>,
) -> Vec<Option<SymbolicIndices<N>>> {
    let ops: Vec<[[i64; N]; N]> = setting.operations().iter().map(rows).collect();
    let frame = K::frame(setting);
    let exceptions: Vec<Vectors<N>> = listed(&tables.first_faces, setting)
        .iter()
        .map(|p| key(&pattern_span(p)))
        .collect();
    let mut used = 0;
    let faces = positions
        .iter()
        .map(|position| {
            if position.letter() == 'o' {
                return None;
            }
            let equations: Vectors<N> = position
                .site_symmetry_operations()
                .iter()
                .flat_map(|&i| transpose_minus_identity(&ops[i]))
                .collect();
            let mut face = nullspace(&equations);
            if frame.ranked_faces && position.multiplicity() < ops.len() {
                let faces = orbit(&ops, &face, apply_to_face);
                let listed = faces.iter().find(|f| exceptions.contains(f)).cloned();
                used += usize::from(listed.is_some());
                face = listed.unwrap_or_else(|| {
                    faces
                        .iter()
                        .min_by_key(|f| face_rank(f))
                        .expect("an orbit is not empty")
                        .clone()
                });
            }
            Some(
                format_face(&face, frame.bravais_miller)
                    .parse()
                    .expect(SMALL),
            )
        })
        .collect();
    assert_eq!(
        used,
        exceptions.len(),
        "every first face listed is in an orbit"
    );
    faces
}

/// The positions of a point group that have a first face (edge), each with it: all but the origin
/// `o`.
pub(crate) fn faced<const N: usize>(
    positions: &[WyckoffPosition<N>],
) -> impl Iterator<Item = (&WyckoffPosition<N>, SymbolicIndices<N>)> {
    positions.iter().filter_map(|p| Some((p, *p.face()?)))
}
