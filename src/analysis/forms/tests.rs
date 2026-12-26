//! The crystal forms of every setting of the point groups of one, two and three dimensions hold
//! together with their positions and the computation that finds them, and every entry of the
//! convention data is needed.

use std::panic::RefUnwindSafe;

use super::work::{general, holohedry_contains};
use super::*;
use crate::basis::invariant_sum;
use crate::catalogue::{
    CrystalClass, CrystalFormType, LineCrystalFormType, LinePointGroup, PlaneCrystalFormType,
    PlanePointGroup,
};
use crate::error::Error;
use crate::math::{Matrix, Rational};

/// A setting prepared for the computation, as its family frames it.
fn work<K: FormFamily<N>, const N: usize>(s: Setting<K>) -> Work<N> {
    Work::new(s, &K::form_frame(s))
}

/// Every setting of a family.
fn settings<K: FormFamily<N>, const N: usize>() -> impl Iterator<Item = Setting<K>> {
    K::ALL
        .iter()
        .flat_map(|&k| K::settings_of(k).iter().copied())
}

/// The faces with indices from −2 to 2, but the zero.
fn small_faces<const N: usize>() -> impl Iterator<Item = [i64; N]> {
    faces_up_to(2)
}

/// The faces with indices of magnitude up to `greatest`, but the zero.
fn faces_up_to<const N: usize>(greatest: u32) -> impl Iterator<Item = [i64; N]> {
    let values = 2 * greatest + 1;
    let count = values.pow(u32::try_from(N).unwrap());
    (0..count).filter_map(move |n| {
        let h: [i64; N] = std::array::from_fn(|i| {
            i64::from(n / values.pow(u32::try_from(i).unwrap()) % values) - i64::from(greatest)
        });
        (h != [0; N]).then_some(h)
    })
}

/// Each position of faces has its basic form first, and each form as many faces as its position
/// has points and the site symmetry of its position; the positions are in their order.
fn check_forms<K: FormFamily<N>, const N: usize>()
where
    CrystalFormTypes<N>: FormTypes<FormType = K::FormType>,
{
    for s in settings::<K, N>() {
        let forms = s.crystal_forms();
        // The origin `o` is no position of faces.
        for p in positions_of(s).iter().filter(|p| p.letter() != 'o') {
            let of = || forms.iter().filter(|f| f.letter() == p.letter());
            assert!(of().next().is_some_and(CrystalForm::is_basic), "{s:?}");
            for f in of() {
                assert_eq!(
                    FormTypeData::faces(f.form_type()),
                    f.multiplicity(),
                    "{s:?}"
                );
                assert_eq!(f.face_symmetry_symbol(), p.site_symmetry_symbol(), "{s:?}");
            }
        }
        let letters: Vec<char> = forms.iter().map(CrystalForm::letter).collect();
        assert!(letters.windows(2).all(|w| w[0] >= w[1]), "{s:?}");
        assert!(!letters.contains(&'o'), "{s:?}");
    }
}

#[test]
fn every_form_of_a_crystal_class_has_the_faces_of_its_position() {
    check_forms::<CrystalClass, 3>();
}

#[test]
fn every_form_of_a_plane_point_group_has_the_edges_of_its_position() {
    check_forms::<PlanePointGroup, 2>();
}

#[test]
fn every_form_of_a_point_group_of_one_dimension_has_the_points_of_its_position() {
    check_forms::<LinePointGroup, 1>();
}

/// Every type of a dimension is the type of a form of a point group of the catalogue.
fn check_every_kind_occurs<K: FormFamily<N>, const N: usize>()
where
    CrystalFormTypes<N>: FormTypes<FormType = K::FormType>,
{
    let mut found: Vec<K::FormType> = Vec::new();
    for s in settings::<K, N>() {
        for f in s.crystal_forms() {
            if !found.contains(&f.form_type()) {
                found.push(f.form_type());
            }
        }
    }
    assert_eq!(found.len(), <K::FormType as FormTypeData<N>>::ALL.len());
}

/// The types of crystal forms of ITA 2016 Table 3.2.1.3, pp. 724–726.
const CRYSTAL_FORMS: &str =
    include_str!("../../../references/itc/vol-a-table-3.2.1.3-crystal-forms.md");

/// The edge forms of ITA 2016 Table 3.2.3.1, pp. 742–744.
const PLANE_POINT_GROUPS: &str = include_str!("../../../references/itc/vol-a-table-3.2.3.1.md");

/// The types of crystal forms that ITA 2016 Table 3.2.1.3 (pp. 724–726) lists, the types of edge
/// forms that Table 3.2.3.1 (pp. 742–744) names; on the line the pedion and the pinacoid.
#[test]
fn every_kind_is_that_of_a_form_in_every_dimension() {
    let forms = crate::tests::table(CRYSTAL_FORMS, "Forms");
    assert_eq!(CrystalFormType::ALL.len(), forms.rows.len());
    let plane = crate::tests::table(PLANE_POINT_GROUPS, "Forms");
    let mut edge_forms: Vec<&str> = plane
        .column_cells("Edge form")
        .unwrap()
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect();
    edge_forms.sort_unstable();
    edge_forms.dedup();
    assert_eq!(PlaneCrystalFormType::ALL.len(), edge_forms.len());
    assert_eq!(LineCrystalFormType::ALL.len(), 2);
    check_every_kind_occurs::<CrystalClass, 3>();
    check_every_kind_occurs::<PlanePointGroup, 2>();
    check_every_kind_occurs::<LinePointGroup, 1>();
}

/// The holohedry of every setting contains its operations and keeps the metric of the faces.
fn check_metric<K: FormFamily<N>, const N: usize>() {
    for s in settings::<K, N>() {
        let work = work(s);
        for w in &work.holohedry {
            let w = Matrix::new(*w);
            let kept = w
                .checked_mul(&work.metric)
                .and_then(|m| m.checked_mul(&w.transpose()))
                .unwrap();
            assert_eq!(kept, work.metric, "{s:?}");
        }
        assert!(holohedry_contains(&work), "{s:?}");
    }
}

#[test]
fn the_metric_is_kept_by_the_holohedry_in_every_dimension() {
    check_metric::<CrystalClass, 3>();
    check_metric::<PlanePointGroup, 2>();
    check_metric::<LinePointGroup, 1>();
}

/// The general form is positive definite in every dimension: its leading minors are positive.
#[test]
fn the_general_form_is_positive_definite() {
    assert_eq!(general::<1>().det().unwrap(), 5);
    assert_eq!(general::<2>().det().unwrap(), 34);
    assert_eq!(general::<3>().det().unwrap(), 381);
}

/// The form of every face with indices up to 3 is one of the setting whose first face stands for a
/// face equivalent to it, with its face symmetry, its number of faces and the type that the faces
/// of its orbit have by their number and eigensymmetry; it is that of every equivalent face and of
/// every multiple of the face. Every form is that of one of these faces.
fn check_the_form_of_a_face<K: FormFamily<N>, const N: usize>()
where
    CrystalFormTypes<N>: FormTypes<FormType = K::FormType>,
{
    for s in settings::<K, N>() {
        let work = work(s);
        let mut met: Vec<&CrystalForm<N>> = Vec::new();
        for h in faces_up_to::<N>(3) {
            let what = format!("{s:?} {h:?}");
            let form = s.crystal_form(Hkl(h)).unwrap();
            assert!(
                s.crystal_forms().iter().any(|f| std::ptr::eq(f, form)),
                "{what}"
            );
            let orbit = s.orbit(Hkl(h)).unwrap();
            assert_eq!(form.multiplicity(), orbit.len(), "{what}");
            let first = key(&face_span(form.miller_indices()));
            let of_first: Vec<[i64; N]> = orbit
                .iter()
                .map(|e| e.image.0)
                .filter(|&f| key(&[first.clone(), vec![f]].concat()) == first)
                .collect();
            assert!(!of_first.is_empty(), "{what}");
            for f in of_first {
                assert_eq!(
                    s.site_symmetry(Hkl(f)).unwrap().operations,
                    form.face_symmetry_operations(),
                    "{what}"
                );
            }
            let faces = work.face_orbit(work.to_work(h));
            assert!(form.form_type() == work.form_type::<K>(&faces), "{what}");
            let multiple = h.map(|x| 1_000_000_007 * x);
            for face in orbit.iter().map(|e| e.image).chain([Hkl(multiple)]) {
                assert!(
                    std::ptr::eq(s.crystal_form(face).unwrap(), form),
                    "{what} {face}"
                );
            }
            if !met.iter().any(|f| std::ptr::eq(*f, form)) {
                met.push(form);
            }
        }
        assert_eq!(met.len(), s.crystal_forms().len(), "{s:?}");
    }
}

#[test]
fn the_form_of_a_face_is_that_of_its_orbit_in_every_dimension() {
    check_the_form_of_a_face::<CrystalClass, 3>();
    check_the_form_of_a_face::<PlanePointGroup, 2>();
    check_the_form_of_a_face::<LinePointGroup, 1>();
}

/// The indices are compared exactly: those of a face beside a mirror plane or an axis by one part
/// in 2⁶³ are no indices of a face on it.
#[test]
fn the_form_of_a_face_with_large_indices_is_exact() {
    let m3m = CrystalClass::MBar3M.standard_setting();
    let type_of = |h| m3m.crystal_form(Hkl(h)).unwrap().form_type();
    let n = i64::MAX;
    assert_eq!(type_of([n, n, -n]), CrystalFormType::Octahedron);
    assert_eq!(type_of([n, n, 1 - n]), CrystalFormType::TrigonTrioctahedron);
    assert_eq!(
        type_of([n - 1, -n, n - 1]),
        CrystalFormType::TetragonTrioctahedron
    );
    assert_eq!(type_of([n, n - 1, n - 2]), CrystalFormType::Hexaoctahedron);
    assert_eq!(type_of([0, n, n - 1]), CrystalFormType::Tetrahexahedron);
    assert_eq!(type_of([1, n, n]), CrystalFormType::TrigonTrioctahedron);
}

#[test]
fn a_face_of_zeros_or_out_of_range_has_no_form() {
    let operation = "Setting::crystal_form";
    let s = CrystalClass::_4Mm.standard_setting();
    assert_eq!(
        s.crystal_form(Hkl([0, 0, 0])),
        Err(Error::ZeroVector { operation })
    );
    assert_eq!(
        s.crystal_form(Hkl([i64::MIN, 0, 1])),
        Err(Error::Overflow { operation })
    );
    let line = LinePointGroup::M.standard_setting();
    assert_eq!(
        line.crystal_form(Hkl([0])),
        Err(Error::ZeroVector { operation })
    );
}

/// The types of the forms of every small face are the same in another general form, so that none
/// is special by the metric.
fn check_no_face_is_special<K: FormFamily<N>, const N: usize>() {
    let other: Matrix<i64, N> = Matrix::new(std::array::from_fn(|i| {
        std::array::from_fn(|j| if i == j { [7, 5, 17][i] } else { 1 })
    }));
    for s in settings::<K, N>() {
        let first = work(s);
        let mut second = work(s);
        let transposes: Vec<Matrix<i64, N>> = first
            .holohedry
            .iter()
            .map(|w| Matrix::new(*w).transpose())
            .collect();
        second.metric = invariant_sum(&transposes, &other).unwrap();
        for h in small_faces::<N>() {
            let faces = first.face_orbit(h);
            assert!(
                first.form_type::<K>(&faces) == second.form_type::<K>(&faces),
                "{s:?} {h:?}"
            );
        }
    }
}

#[test]
fn no_small_face_is_special_by_the_metric_in_any_dimension() {
    check_no_face_is_special::<CrystalClass, 3>();
    check_no_face_is_special::<PlanePointGroup, 2>();
    check_no_face_is_special::<LinePointGroup, 1>();
}

/// In a metric with c = a the faces {111} of `4/mmm` are an octahedron; in a general one, as ITA
/// defines the types, a tetragonal dipyramid. In the plane, with a = b the edges {11} of `2mm`
/// are a square; in a general rectangular metric a rhomb.
#[test]
fn the_metric_has_no_special_ratio() {
    let mut cell = work(CrystalClass::_4OverMmm.standard_setting());
    let faces = cell.face_orbit([1, 1, 1]);
    let type_of = |w: &Work<3>| w.form_type::<CrystalClass>(&faces);
    assert_eq!(type_of(&cell), CrystalFormType::TetragonalDipyramid);
    cell.metric = Matrix::new([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    assert_eq!(type_of(&cell), CrystalFormType::Octahedron);

    let mut plane = work(PlanePointGroup::_2Mm.standard_setting());
    let edges = plane.face_orbit([1, 1]);
    let type_of = |w: &Work<2>| w.form_type::<PlanePointGroup>(&edges);
    assert_eq!(type_of(&plane), PlaneCrystalFormType::Rhomb);
    plane.metric = Matrix::new([[1, 0], [0, 1]]);
    assert_eq!(type_of(&plane), PlaneCrystalFormType::Square);
}

/// In a hexagonal metric with c*² = 3a*²/2 the rhombohedron {111} of `-31m` would be a cube.
#[test]
fn a_rhombohedron_is_no_cube() {
    let cell = work(CrystalClass::Bar3M.setting(2).unwrap());
    let faces = cell.face_orbit([1, 1, 1]);
    assert_eq!(
        cell.form_type::<CrystalClass>(&faces),
        CrystalFormType::Rhombohedron
    );
}

/// A setting ITA does not print has the forms of the setting it is derived from, position by
/// position, with the same types and letters.
#[test]
fn a_derived_setting_has_the_forms_of_its_source() {
    let types = |s: Setting<CrystalClass>| -> Vec<(char, bool, CrystalFormType)> {
        s.crystal_forms()
            .iter()
            .map(|f| (f.letter(), f.is_basic(), f.form_type()))
            .collect()
    };
    for s in settings::<CrystalClass, 3>() {
        if let Some((from, _)) = s.derivation() {
            assert_eq!(types(s), types(from), "{s:?}");
        }
    }
}

/// One of the tables of first faces of the convention data.
type TableOf<K, T> = fn(&mut FormConventions<K, T>) -> &mut Table<K>;

/// Each entry of the convention data of a family, left out, changes the forms of its setting or
/// is refused.
fn check_conventions<K, const N: usize>()
where
    K: FormFamily<N> + RefUnwindSafe,
    K::FormType: RefUnwindSafe,
    CrystalFormTypes<N>: FormTypes<FormType = K::FormType>,
{
    let standard = K::form_conventions();
    let needed = |c: &FormConventions<K, K::FormType>, key: K, number: usize| {
        let s = K::settings_of(key)[number - 1];
        let expected = forms(s, &standard);
        std::panic::catch_unwind(|| forms(s, c)).map_or(true, |f| f != expected)
    };
    for i in 0..standard.limiting_order.len() {
        let mut c = standard.clone();
        let (key, index, _) = c.limiting_order.remove(i);
        assert!(needed(&c, key, index), "{key:?} {index}");
    }
    let tables: [TableOf<K, K::FormType>; 2] =
        [|c| &mut c.first_faces, |c| &mut c.first_limiting_faces];
    for table in tables {
        let entries = table(&mut standard.clone()).clone();
        for (e, (key, index, list)) in entries.iter().enumerate() {
            for (j, entry) in list.iter().enumerate() {
                let mut c = standard.clone();
                table(&mut c)[e].2.remove(j);
                assert!(needed(&c, *key, *index), "{key:?} {index}: {entry}");
            }
        }
    }
}

#[test]
fn every_entry_of_the_convention_data_is_needed_in_every_dimension() {
    check_conventions::<CrystalClass, 3>();
    check_conventions::<PlanePointGroup, 2>();
    check_conventions::<LinePointGroup, 1>();
}

#[test]
fn a_face_of_print_spans_its_subspace() {
    let span = |t: &str| face_span::<3>(&t.parse().unwrap());
    assert_eq!(span("h,h,l"), vec![[1, 1, 0], [0, 0, 1]]);
    assert_eq!(span("h,h,-2h,l"), vec![[1, 1, 0], [0, 0, 1]]);
    assert_eq!(span("h,k,2k-h"), vec![[1, 0, -1], [0, 1, 2]]);
    assert_eq!(span("0,1,-1"), vec![[0, 1, -1]]);
    assert_eq!(span("1,0,-1,0"), vec![[1, 0, 0]]);
    let span = |t: &str| face_span::<2>(&t.parse().unwrap());
    assert_eq!(span("h,k"), vec![[1, 0], [0, 1]]);
    assert_eq!(span("h,0"), vec![[1, 0]]);
    assert_eq!(span("h,h,-2h"), vec![[1, 1]]);
    assert_eq!(span("1,1,-2"), vec![[1, 1]]);
    let span = |t: &str| face_span::<1>(&t.parse().unwrap());
    assert_eq!(span("h"), vec![[1]]);
    assert_eq!(span("1"), vec![[1]]);
}

/// In `4` the edge (10) is fixed by a mirror of the square lattice, but its form is a square, as
/// the general form is: no limiting form. In `m` the edge (10) gives a pair of parallel edges
/// besides the pair of edges; in `2mm` every edge fixed by a mirror of the lattice is fixed by one
/// of the group.
#[test]
fn a_limiting_edge_form_needs_a_mirror_of_the_lattice_and_another_kind() {
    let limiting = |g: PlanePointGroup| -> Vec<String> {
        g.standard_setting()
            .crystal_forms()
            .iter()
            .filter(|f| !f.is_basic())
            .map(|f| format!("{} {}", f.form_type(), f.miller_indices()))
            .collect()
    };
    assert_eq!(limiting(PlanePointGroup::_4), Vec::<String>::new());
    assert_eq!(limiting(PlanePointGroup::_2Mm), Vec::<String>::new());
    assert_eq!(limiting(PlanePointGroup::M), ["pair of parallel edges 1,0"]);
}

/// On the line a face is a point h ≠ 0, all on one line of faces and so written with the number
/// `1`, as every single face is: in `1` its form is the point alone, a pedion; in `m` the points h
/// and −h, a pinacoid; the origin, fixed by `m`, is no face.
#[test]
fn the_forms_of_one_dimension_are_a_pedion_and_a_pinacoid() {
    let summary = |g: LinePointGroup| -> Vec<(char, usize, bool, LineCrystalFormType, String)> {
        g.standard_setting()
            .crystal_forms()
            .iter()
            .map(|f| {
                (
                    f.letter(),
                    f.multiplicity(),
                    f.is_basic(),
                    f.form_type(),
                    f.miller_indices().to_string(),
                )
            })
            .collect()
    };
    assert_eq!(
        summary(LinePointGroup::_1),
        [('a', 1, true, LineCrystalFormType::Pedion, "1".into())]
    );
    assert_eq!(
        summary(LinePointGroup::M),
        [('a', 2, true, LineCrystalFormType::Pinacoid, "1".into())]
    );
}

/// Every choice of images of the vectors of a basis with their products in the metric, depth
/// first.
fn search<const N: usize>(
    images: &[Vec<[i64; N]>],
    basis: &[[i64; N]],
    g: &dyn Fn([i64; N], [i64; N]) -> i64,
    chosen: &mut Vec<[i64; N]>,
    found: &mut dyn FnMut(&[[i64; N]]),
) {
    let i = chosen.len();
    if i == basis.len() {
        found(chosen);
        return;
    }
    for &p in &images[i] {
        if (0..=i).all(|j| {
            let q = if j == i { p } else { chosen[j] };
            g(p, q) == g(basis[i], basis[j])
        }) {
            chosen.push(p);
            search(images, basis, g, chosen, found);
            chosen.pop();
        }
    }
}

/// The eigensymmetry of a form by the search over every image of the vectors of a basis of faces:
/// every map T, orthogonal in the metric, that permutes the faces (h ↦ h·T), each by its entries;
/// none where the faces span fewer than N − 1 dimensions.
fn eigensymmetry_by_search<const N: usize>(
    faces: &[[i64; N]],
    metric: &Matrix<i64, N>,
) -> Option<std::collections::HashSet<Vec<Rational>>> {
    use crate::math::Vector;
    use crate::math::normal_form::nullspace;
    let g = |a: [i64; N], b: [i64; N]| -> i64 {
        Vector::new(a)
            .dot(&metric.checked_apply(&Vector::new(b)).unwrap())
            .unwrap()
    };
    let mut basis: Vec<[i64; N]> = Vec::new();
    for h in faces {
        let mut with = basis.clone();
        with.push(*h);
        if key(&with).len() > basis.len() {
            basis = with;
        }
    }
    let spanned = basis.len();
    if N > spanned + 1 {
        return None;
    }
    let mut images: Vec<Vec<[i64; N]>> = vec![faces.to_vec(); spanned];
    if spanned < N {
        let rows: Vec<[i64; N]> = basis
            .iter()
            .map(|b| *metric.checked_apply(&Vector::new(*b)).unwrap().components())
            .collect();
        let z = types::primitive(nullspace(&rows)[0]);
        basis.push(z);
        images.push(vec![z, z.map(|x| -x)]);
    }
    let inverse = Matrix::new(std::array::from_fn(|i| basis[i]))
        .to_rational()
        .unwrap()
        .inverse()
        .unwrap();
    let rational = |h: [i64; N]| Vector::new(h.map(|x| Rational::try_from(x).unwrap()));
    let mut out = std::collections::HashSet::new();
    let mut chosen: Vec<[i64; N]> = Vec::new();
    search(&images, &basis, &g, &mut chosen, &mut |images| {
        // T = B⁻¹·P, the rows of P the images of the rows of B.
        let p = Matrix::new(std::array::from_fn(|i| images[i]))
            .to_rational()
            .unwrap();
        let t = inverse.checked_mul(&p).unwrap();
        let permutes = faces.iter().all(|&h| {
            let image = t.transpose().checked_apply(&rational(h)).unwrap();
            faces.iter().any(|&f| rational(f) == image)
        });
        if permutes {
            out.insert(t.rows().iter().flatten().copied().collect());
        }
    });
    Some(out)
}

/// The eigensymmetry from the elements that keep the first face and the operations is that of the
/// search over every image, for the form of every small face of every setting, in the general form
/// of the crate and in another one the holohedry keeps.
fn check_eigensymmetry<K: FormFamily<N>, const N: usize>() {
    let other: Matrix<i64, N> = Matrix::new(std::array::from_fn(|i| {
        std::array::from_fn(|j| if i == j { [7, 5, 17][i] } else { 1 })
    }));
    for s in settings::<K, N>() {
        let w = work(s);
        let transposes: Vec<Matrix<i64, N>> = w
            .holohedry
            .iter()
            .map(|m| Matrix::new(*m).transpose())
            .collect();
        let metrics = [w.metric, invariant_sum(&transposes, &other).unwrap()];
        for metric in &metrics {
            for h in small_faces::<N>() {
                let faces = w.face_orbit(h);
                let found = types::eigensymmetry(&faces, metric, &w.ops).map(|group| {
                    let set: std::collections::HashSet<Vec<Rational>> = group
                        .elements
                        .iter()
                        .map(|t| {
                            t.rows()
                                .iter()
                                .flatten()
                                .map(|&x| Rational::new(x, group.denominator).unwrap())
                                .collect()
                        })
                        .collect();
                    assert_eq!(
                        set.len(),
                        group.elements.len(),
                        "{s:?} {h:?}: each element once"
                    );
                    set
                });
                assert_eq!(
                    found,
                    eigensymmetry_by_search(&faces, metric),
                    "{s:?} {h:?} {metric:?}"
                );
            }
        }
    }
}

#[test]
fn the_eigensymmetry_is_that_of_the_search_over_every_image() {
    check_eigensymmetry::<CrystalClass, 3>();
    check_eigensymmetry::<PlanePointGroup, 2>();
    check_eigensymmetry::<LinePointGroup, 1>();
}
