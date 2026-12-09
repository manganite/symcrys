//! The faces of the crystal forms of a point group, as subspaces of faces (rows h, acted on as
//! h·W): the first face of each Wyckoff position (an edge in the plane, a point of the line), as
//! ITA 2016 Tables 3.2.3.1 and 3.2.3.2 print it in their last column, and the indices as ITA
//! writes them.

use super::{FaceOrder, FormFamily, FormFrame};
use crate::analysis::wyckoff::WyckoffPosition;
use crate::analysis::wyckoff::subspaces::{
    SMALL, Vectors, apply_to_face, face_rank, key, orbit, pattern_span, rows,
    transpose_minus_identity,
};
use crate::catalogue::Setting;
use crate::lattice::indices::{MillerValues, SymbolicIndices};
use crate::math::normal_form::{nullspace, primitive_echelon};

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

/// The values of h, k, l at which [`face_span`] reads a face, the first N of them: positive, so
/// that a face linear in its parameters is not zero there. Sample data of the computation, not a
/// tolerance.
const BASE_VALUES: &[i64] = &[3, 2, 1];

/// The values of the first N parameters h, k, l, the others absent.
fn values<const N: usize>(of: impl Fn(usize) -> i64) -> MillerValues {
    let value = |i: usize| (i < N).then(|| of(i));
    MillerValues {
        h: value(0),
        k: value(1),
        l: value(2),
    }
}

/// The span of a face as ITA prints it: the face itself where it has numbers, otherwise for each
/// of its parameters the vector of its coefficients in the indices (`h,h,l`: (1,1,0) and (0,0,1)),
/// read as the change of the face where the parameter grows by one from [`BASE_VALUES`].
///
/// # Panics
///
/// Where the face mixes numbers and parameters, as no face of print or of the crate does.
pub(crate) fn face_span<const N: usize>(face: &SymbolicIndices<N>) -> Vectors<N> {
    let at = |of: &dyn Fn(usize) -> i64| face.substitute(values::<N>(of)).expect(SMALL);
    let base = at(&|i| BASE_VALUES[i]);
    // The coefficients of each parameter, with the value it has at the base.
    let columns: Vec<([i64; N], i64)> = (0..N)
        .map(|p| {
            let moved = at(&|i| BASE_VALUES[i] + i64::from(i == p));
            (std::array::from_fn(|j| moved[j] - base[j]), BASE_VALUES[p])
        })
        .filter(|(v, _)| v.iter().any(|&x| x != 0))
        .collect();
    if columns.is_empty() {
        return vec![base];
    }
    let linear: [i64; N] =
        std::array::from_fn(|j| columns.iter().map(|(c, value)| c[j] * value).sum());
    assert_eq!(
        base, linear,
        "a face of print is numbers or linear in its parameters"
    );
    columns.into_iter().map(|(c, _)| c).collect()
}

/// The faces h with h·W = h for the operations W listed: the faces a site symmetry fixes.
pub(crate) fn fixed_faces<const N: usize>(ops: &[[[i64; N]; N]], site: &[usize]) -> Vectors<N> {
    let equations: Vectors<N> = site
        .iter()
        .flat_map(|&i| transpose_minus_identity(&ops[i]))
        .collect();
    key(&nullspace(&equations))
}

/// The first face (edge) of each of the Wyckoff positions of a setting of a point group, in their
/// order, as a subspace of faces in the setting's basis; none for the origin `o`, which is no
/// position of faces: the faces the site symmetry of the first point fixes, with
/// [`FaceOrder::Coefficients`] the subspace of their orbit first by [`face_rank`], or the one of the
/// convention data where ITA prints another.
///
/// # Panics
///
/// Where a face of the convention data is in no orbit, a fault of the crate's data.
pub(crate) fn first_faces<K: FormFamily<N>, const N: usize>(
    setting: Setting<K>,
    positions: &[WyckoffPosition<N>],
    frame: &FormFrame<K, N>,
    exceptions: &[&str],
) -> Vec<Option<Vectors<N>>> {
    let ops: Vec<[[i64; N]; N]> = setting.operations().iter().map(rows).collect();
    let exceptions: Vec<Vectors<N>> = exceptions.iter().map(|p| key(&pattern_span(p))).collect();
    let mut used = 0;
    let faces = positions
        .iter()
        .map(|position| {
            if position.letter() == 'o' {
                return None;
            }
            let face = fixed_faces(&ops, position.site_symmetry_operations());
            if frame.order != FaceOrder::Coefficients || position.multiplicity() == ops.len() {
                return Some(face);
            }
            let faces = orbit(&ops, &face, apply_to_face);
            let listed = faces.iter().find(|f| exceptions.contains(f)).cloned();
            used += usize::from(listed.is_some());
            Some(listed.unwrap_or_else(|| {
                faces
                    .iter()
                    .min_by_key(|f| face_rank(f))
                    .expect("an orbit is not empty")
                    .clone()
            }))
        })
        .collect();
    assert_eq!(
        used,
        exceptions.len(),
        "every first face listed is in an orbit"
    );
    faces
}
