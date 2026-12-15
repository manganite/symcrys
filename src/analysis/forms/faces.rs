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
use crate::lattice::Hkl;
use crate::lattice::indices::{IndexForm, SymbolicIndices};
use crate::math::normal_form::{nullspace, primitive_echelon};

/// A face as ITA writes it: numbers for a single face, otherwise the indices as linear forms in
/// the parameters named after the pivots (h, k, l); with hexagonal axes Bravais–Miller indices,
/// the third i = −(h + k). [`SymbolicIndices`] write it.
pub(crate) fn format_face<const N: usize>(
    basis: &[[i64; N]],
    bravais_miller: bool,
) -> SymbolicIndices<N> {
    let (rows, pivots) = primitive_echelon(basis);
    let single = rows.len() == 1;
    let forms: [IndexForm; N] = std::array::from_fn(|j| {
        let mut coefficients = [0; 4];
        if single {
            coefficients[3] = rows[0][j];
        } else {
            for (row, &pivot) in rows.iter().zip(&pivots) {
                coefficients[pivot] = row[j];
            }
        }
        let [h, k, l, constant] = coefficients;
        IndexForm::new(h, k, l, constant).expect(SMALL)
    });
    SymbolicIndices::from_forms(forms, bravais_miller).expect(SMALL)
}

/// The values of h, k, l at which [`face_span`] reads a face, the first N of them: positive, so
/// that a face linear in its parameters is not zero there. Sample data of the computation, not a
/// tolerance.
const BASE_VALUES: &[i64] = &[3, 2, 1];

/// The values of the parameters h, k, l, the first N of them.
fn values<const N: usize>(of: impl Fn(usize) -> i64) -> Hkl<N> {
    Hkl(std::array::from_fn(of))
}

/// The span of a face as ITA prints it: the face itself where it has numbers, otherwise for each
/// of its parameters the vector of its coefficients in the indices (`h,h,l`: (1,1,0) and (0,0,1)),
/// read as the change of the face where the parameter grows by one from [`BASE_VALUES`].
///
/// # Panics
///
/// Where the face mixes numbers and parameters, as no face of print or of the crate does.
pub(crate) fn face_span<const N: usize>(face: &SymbolicIndices<N>) -> Vectors<N> {
    let at = |of: &dyn Fn(usize) -> i64| face.substitute(values::<N>(of)).expect(SMALL).0;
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
