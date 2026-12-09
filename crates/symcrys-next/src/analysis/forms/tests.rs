//! Every setting of every class has its crystal forms, each with as many faces as its position
//! has points, and every entry of the convention data is needed.

use super::*;

#[test]
fn every_form_has_the_faces_of_its_position() {
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let forms = s.crystal_forms();
            let positions = s.wyckoff_positions();
            // The origin `o` is no position of faces.
            for p in positions.iter().filter(|p| p.letter() != 'o') {
                let of = || forms.iter().filter(|f| f.letter() == p.letter());
                assert!(of().next().is_some_and(CrystalForm::is_basic), "{class:?}");
                for f in of() {
                    assert_eq!(f.form_type().faces(), f.multiplicity(), "{class:?}");
                    assert_eq!(f.site_symmetry(), p.site_symmetry());
                }
            }
            let letters: Vec<char> = forms.iter().map(CrystalForm::letter).collect();
            assert!(letters.windows(2).all(|w| w[0] >= w[1]), "{class:?}");
        }
    }
}

#[test]
fn the_metric_of_each_family_is_kept_by_its_holohedry() {
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let work = Work::new(s);
            for w in &work.holohedry {
                let w = Matrix::new(*w);
                let kept = w
                    .checked_mul(&work.metric)
                    .and_then(|m| m.checked_mul(&w.transpose()))
                    .unwrap();
                assert_eq!(kept, work.metric);
            }
            for w in &work.ops {
                assert!(work.holohedry.contains(w), "{class:?}");
            }
        }
    }
}

/// Each entry of the convention data, left out, changes the forms of its setting or is refused.
#[test]
fn every_entry_of_the_convention_data_is_needed() {
    let standard = Conventions::standard();
    let changes = |conventions: &Conventions, class: CrystalClass, index: usize| {
        let s = class.setting(index).unwrap();
        std::panic::catch_unwind(|| forms(s, conventions))
            .is_ok_and(|f| *f != *forms(s, &Conventions::standard()))
            || std::panic::catch_unwind(|| forms(s, conventions)).is_err()
    };
    for i in 0..standard.limiting_order.len() {
        let mut c = standard.clone();
        let (class, index, _) = c.limiting_order.remove(i);
        assert!(changes(&c, class, index), "{class:?} {index}");
    }
    for i in 0..standard.first_faces.len() {
        for j in 0..standard.first_faces[i].2.len() {
            let mut c = standard.clone();
            let (class, index) = (c.first_faces[i].0, c.first_faces[i].1);
            c.first_faces[i].2.remove(j);
            assert!(changes(&c, class, index), "{class:?} {index} {j}");
        }
    }
}

#[test]
fn a_face_of_print_spans_its_subspace() {
    let span = |t: &str| face_span(&t.parse().unwrap());
    assert_eq!(span("h,h,l"), vec![[1, 1, 0], [0, 0, 1]]);
    assert_eq!(span("h,h,-2h,l"), vec![[1, 1, 0], [0, 0, 1]]);
    assert_eq!(span("h,k,2k-h"), vec![[1, 0, -1], [0, 1, 2]]);
    assert_eq!(span("0,1,-1"), vec![[0, 1, -1]]);
    assert_eq!(span("1,0,-1,0"), vec![[1, 0, 0]]);
}

/// In a metric with c = a the faces {111} of `4/mmm` are an octahedron; in a general one, as ITA
/// defines the kinds, a tetragonal dipyramid.
#[test]
fn the_metric_has_no_special_ratio() {
    let mut work = Work::new(CrystalClass::_4OverMmm.default_setting());
    let faces = work.face_orbit([1, 1, 1]);
    assert_eq!(
        work.form_type(&faces).0,
        CrystalFormType::TetragonalDipyramid
    );
    work.metric = Matrix::new([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    assert_eq!(work.form_type(&faces).0, CrystalFormType::Octahedron);
}

/// The kind of a form does not depend on the general metric: in another general form the kinds of
/// the forms of every small face are the same, so that none is special by the metric.
#[test]
fn no_small_face_is_special_by_the_metric() {
    let other = Matrix::new([[7, 2, 1], [2, 5, 1], [1, 1, 17]]);
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let work = Work::new(s);
            let mut second = Work::new(s);
            second.metric = work
                .holohedry
                .iter()
                .fold(Matrix::new([[0; 3]; 3]), |sum, w| {
                    let w = Matrix::new(*w);
                    let term = w
                        .checked_mul(&other)
                        .and_then(|m| m.checked_mul(&w.transpose()))
                        .unwrap();
                    Matrix::new(std::array::from_fn(|i| {
                        std::array::from_fn(|j| sum.rows()[i][j] + term.rows()[i][j])
                    }))
                });
            for h in (-2..=2_i64)
                .flat_map(|a| (-2..=2).flat_map(move |b| (-2..=2).map(move |c| [a, b, c])))
                .filter(|h| h != &[0, 0, 0])
            {
                let faces = work.face_orbit(h);
                assert_eq!(
                    work.form_type(&faces).0,
                    second.form_type(&faces).0,
                    "{class:?} {} {h:?}",
                    s.index()
                );
            }
        }
    }
}

/// In a hexagonal metric with c*² = 3a*²/2 the rhombohedron {111} of `-31m` would be a cube.
#[test]
fn a_rhombohedron_is_no_cube() {
    let work = Work::new(CrystalClass::Bar3M.setting(2).unwrap());
    let faces = work.face_orbit([1, 1, 1]);
    assert_eq!(work.form_type(&faces).0, CrystalFormType::Rhombohedron);
}

/// A setting ITA does not print has the forms of the setting it is derived from, position by
/// position, with the same kinds and letters.
#[test]
fn a_derived_setting_has_the_forms_of_its_source() {
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let Some((from, _)) = s.derivation() else {
                continue;
            };
            let kinds = |s: Setting<CrystalClass>| -> Vec<(char, bool, CrystalFormType)> {
                s.crystal_forms()
                    .iter()
                    .map(|f| (f.letter(), f.is_basic(), f.form_type()))
                    .collect()
            };
            assert_eq!(kinds(s), kinds(from), "{class:?} {}", s.index());
        }
    }
}
