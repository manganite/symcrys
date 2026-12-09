//! The crystal forms of the crystal classes (ITA 2016 § 3.2.1.2.2, p. 723), computed from the
//! operations of a setting: for each Wyckoff position its basic form and its limiting forms, the
//! kind of each, and its first face.
//!
//! The faces of a form are an orbit of the class; its kind follows from the number of its faces
//! and its eigensymmetry, the orthogonal maps that permute them, found exactly in a reciprocal
//! metric of the crystal family without special lengths or angles. A limiting form of a position
//! is a form on a subspace of its faces whose faces have the same site symmetry, on an element of
//! the holohedry. Where ITA's choice follows no rule, the choice is named convention data below
//! (`docs/conventions.md`, "Crystal forms").

use std::cmp::Reverse;
use std::convert::Infallible;

use super::classification::order_of_angle;
use super::elements::{elements, signature};
use super::wyckoff::WyckoffPosition;
use super::wyckoff::faces::{faced, format_face};
use super::wyckoff::subspaces::{SMALL, apply_to_face, face_rank, key, orbit, point_rank, rows};
use crate::catalogue::{
    Cache, CatalogueKey, CrystalClass, CrystalFormType, CrystalSystem, Dimension, Eigensymmetry,
    FormTypes, LatticeAxes, Setting,
};
use crate::group::action;
use crate::lattice::indices::{SymbolicIndices, reduce_indices};
use crate::lattice::{Change, rhombohedral_change};
use crate::math::normal_form::{nullspace, primitive_echelon};
use crate::math::{Matrix, Rational, Vector};

/// A subspace of faces by a basis of rows.
type Basis = Vec<[i64; 3]>;

/// Which of the two cubic forms on the faces (hhl) of one position a form is, as ITA prints it
/// with the name (Table 3.2.3.2, pp. 762–769): a trigon- or a tetragon-trioctahedron, a trigon- or
/// a tetragon-tritetrahedron.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum HhlCondition {
    /// |h| < |l|.
    HSmaller,
    /// |h| > |l|.
    HLarger,
}

/// One crystal form of a Wyckoff position of a crystal class, as ITA 2016 Table 3.2.3.2
/// (pp. 745–769) prints it; in the plane (`N` = 2), an edge form of a plane point group, as ITA 2016
/// Table 3.2.3.1 (pp. 742–744) prints it. The dimension fixes the kind of the form ([`FormTypes`]):
/// a [`CrystalFormType`] in three dimensions, a
/// [`PlaneCrystalFormType`](crate::catalogue::PlaneCrystalFormType) in the plane.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "<Dimension<N> as FormTypes>::FormType: serde::Serialize"))
)]
#[must_use]
pub struct CrystalForm<const N: usize>
where
    Dimension<N>: FormTypes,
{
    letter: char,
    multiplicity: usize,
    site_symmetry: Box<str>,
    basic: bool,
    form_type: <Dimension<N> as FormTypes>::FormType,
    miller_indices: SymbolicIndices<N>,
    condition: Option<HhlCondition>,
}

impl<const N: usize> CrystalForm<N>
where
    Dimension<N>: FormTypes,
{
    /// The Wyckoff letter of the position.
    #[must_use]
    pub fn letter(&self) -> char {
        self.letter
    }

    /// The multiplicity of the position, the number of faces (edges) of the form.
    #[must_use]
    pub fn multiplicity(&self) -> usize {
        self.multiplicity
    }

    /// The oriented site-symmetry symbol of the position, as
    /// [`WyckoffPosition::site_symmetry`] gives it.
    #[must_use]
    pub fn site_symmetry(&self) -> &str {
        &self.site_symmetry
    }

    /// Whether the form is a basic form of the position, printed first; otherwise a limiting form,
    /// whose faces have the site symmetry of the position but lie on an element of the holohedry
    /// (ITA 2016 § 3.2.1.2.2, p. 723).
    #[must_use]
    pub fn is_basic(&self) -> bool {
        self.basic
    }

    /// The kind of the form.
    pub fn form_type(&self) -> <Dimension<N> as FormTypes>::FormType {
        self.form_type
    }

    /// ITA's first face (edge), Miller indices with letters (`h,h,l`, `h,k`) or numbers (`1,0,0`,
    /// `1,0`); with hexagonal axes Bravais–Miller indices (`h,0,-h,l`, `1,1,-2`). For a basic form
    /// the first face of the position.
    #[must_use]
    pub fn miller_indices(&self) -> &SymbolicIndices<N> {
        &self.miller_indices
    }

    /// The condition on the faces (hhl) where two cubic forms share them; none otherwise, and
    /// always none in the plane.
    #[must_use]
    pub fn condition(&self) -> Option<HhlCondition> {
        self.condition
    }
}

// Convention data (GUIDE.md §3): where ITA's choice follows no rule. Each entry names the setting
// by its class and index; where that is not the default setting, a comment gives its short symbol.

/// The order of the limiting forms of a position where ITA departs from the rule: the kinds in
/// printed order. In 32 ITA prints the trigonal dipyramid before the rhombohedron.
const LIMITING_ORDER: &[(CrystalClass, usize, &[CrystalFormType])] = &[
    (
        CrystalClass::_32,
        1,
        &[
            CrystalFormType::TrigonalDipyramid,
            CrystalFormType::Rhombohedron,
        ],
    ),
    // 32 with rhombohedral axes
    (
        CrystalClass::_32,
        3,
        &[
            CrystalFormType::TrigonalDipyramid,
            CrystalFormType::Rhombohedron,
        ],
    ),
];

/// The first faces of limiting forms where ITA prints another face of the orbit than the rule
/// gives; all with rhombohedral axes.
const FIRST_LIMITING_FACES: &[(CrystalClass, usize, &[&str])] = &[
    // 32, 3m and -3m with rhombohedral axes
    (CrystalClass::_32, 3, &["h,k,2k-h"]),
    (CrystalClass::_3M, 3, &["h,k,2k-h", "0,1,-1"]),
    (CrystalClass::Bar3M, 3, &["h,k,2k-h"]),
];

/// The convention data of the crystal forms, as the computation takes them: the tests check that
/// each entry is needed.
#[derive(Debug, Clone)]
struct Conventions {
    limiting_order: Vec<(CrystalClass, usize, Vec<CrystalFormType>)>,
    first_faces: Vec<(CrystalClass, usize, Vec<&'static str>)>,
}

impl Conventions {
    fn standard() -> Self {
        Self {
            limiting_order: LIMITING_ORDER
                .iter()
                .map(|(c, i, l)| (*c, *i, l.to_vec()))
                .collect(),
            first_faces: FIRST_LIMITING_FACES
                .iter()
                .map(|(c, i, l)| (*c, *i, l.to_vec()))
                .collect(),
        }
    }
}

fn listed<T>(table: &[(CrystalClass, usize, Vec<T>)], s: Setting<CrystalClass>) -> &[T] {
    table
        .iter()
        .find(|(c, i, _)| *c == s.key() && *i == s.index())
        .map_or(&[], |(_, _, l)| l)
}

/// A positive definite form whose average over a holohedry is the reciprocal metric of a cell of
/// its family with no special ratio of lengths and no special angle, so that no form is special
/// by the metric: with c = a a tetragonal dipyramid on (hhl) could be an octahedron. Its averages
/// are 5 : 7 : 13 (orthorhombic), 6 : 13 (tetragonal) and a*² : c*² = 22 : 39 with γ* = 60°
/// (hexagonal), which make no two faces of a form orthogonal or of equal angle by accident; the
/// tests check that the kinds of the forms of small faces do not depend on the general form.
/// Sample data of the computation, not a tolerance.
const GENERAL_FORM: [[i64; 3]; 3] = [[5, 1, 2], [1, 7, 3], [2, 3, 13]];

/// The coefficients of the sample faces of a subspace of dimension 1, 2 and 3 in its basis: small
/// and in general position, so that the face of least site symmetry in the holohedry is among
/// them. Sample data of the computation, not a tolerance.
const SAMPLES: [&[&[i64]]; 3] = [
    &[&[1]],
    &[&[1, 3], &[3, 1], &[2, 5], &[5, 2]],
    &[&[5, 3, 1], &[1, 3, 5], &[3, 5, 1]],
];

/// The kind of a form and, for the cubic forms on (hhl), the condition that tells it apart.
type Kind = (CrystalFormType, Option<HhlCondition>);

/// Vocabulary (GUIDE.md §3), part of the definition of the kinds: the geometry that tells apart
/// two kinds of equal number of faces and eigensymmetry (ITA 2016
/// Table 3.2.1.3, pp. 724–726): the order of the rotation of the eigensymmetry about the normal of
/// a mirror through the first face (a prism from a dipyramid: the mirror normal to the axis of a
/// prism), and for the cubic forms on (hhl) the condition.
const fn distinction(t: CrystalFormType) -> (Option<u8>, Option<HhlCondition>) {
    use CrystalFormType as T;
    match t {
        T::DitetragonalPrism | T::Tetrahexahedron => (Some(4), None),
        T::TetragonalDipyramid | T::HexagonalDipyramid => (Some(2), None),
        T::DitrigonalPrism => (Some(3), None),
        T::TrigonalDipyramid => (Some(1), None),
        T::DihexagonalPrism => (Some(6), None),
        T::TrigonTrioctahedron => (Some(2), Some(HhlCondition::HLarger)),
        T::TetragonTrioctahedron => (Some(2), Some(HhlCondition::HSmaller)),
        T::TrigonTritetrahedron => (None, Some(HhlCondition::HSmaller)),
        T::TetragonTritetrahedron => (None, Some(HhlCondition::HLarger)),
        _ => (None, None),
    }
}

/// The holohedry of the crystal family of a setting: that of the lattice system of the highest
/// holohedry among those of its crystal system and of the systems of its family, `6/mmm` for the
/// hexagonal family also with rhombohedral axes, with the unique axis of a monoclinic setting.
fn holohedry(setting: Setting<CrystalClass>) -> Setting<CrystalClass> {
    let family = setting.key().crystal_system().family();
    let class = CrystalClass::ALL
        .iter()
        .filter(|c| c.crystal_system().family() == family)
        .flat_map(|c| c.lattice_systems())
        .map(|l| l.holohedry())
        .max_by_key(|h| h.order())
        .expect("every crystal family has a lattice system");
    match setting.unique_axis() {
        Some(axis) => class
            .setting_with_unique_axis(axis)
            .expect("2/m has a setting for every unique axis"),
        None => class.default_setting(),
    }
}

/// The span of a face as ITA prints it: the face itself where it has numbers, otherwise for each
/// of h, k, l the vector of its coefficients in the three indices (`h,h,l`: (1,1,0) and (0,0,1)).
fn face_span(face: &SymbolicIndices<3>) -> Basis {
    let c: [[i64; 4]; 3] = std::array::from_fn(|i| face.forms()[i].coefficients());
    if c.iter().all(|x| x[..3] == [0, 0, 0]) {
        return vec![[c[0][3], c[1][3], c[2][3]]];
    }
    assert!(
        c.iter().all(|x| x[3] == 0),
        "a face of print is numbers or linear in h, k, l"
    );
    (0..3)
        .map(|j| [c[0][j], c[1][j], c[2][j]])
        .filter(|v| v != &[0, 0, 0])
        .collect()
}

/// The sum of the vectors of a basis with the coefficients c.
fn combine(basis: &[[i64; 3]], c: &[i64]) -> [i64; 3] {
    std::array::from_fn(|j| basis.iter().zip(c).map(|(v, c)| c * v[j]).sum())
}

fn primitive(v: [i64; 3]) -> [i64; 3] {
    reduce_indices(v).expect("a face of a class is small and not zero")
}

/// A basis of the coefficient vectors c of length n with A·c = 0, A of n columns.
fn nullspace_n(equations: &[Vec<i64>], n: usize) -> Vec<Vec<i64>> {
    // Pad to three columns and keep the padding at zero.
    let mut rows: Vec<[i64; 3]> = equations
        .iter()
        .map(|e| std::array::from_fn(|j| if j < n { e[j] } else { 0 }))
        .collect();
    rows.extend((n..3).map(|j| std::array::from_fn(|i| i64::from(i == j))));
    nullspace(&rows)
        .into_iter()
        .map(|v| v[..n].to_vec())
        .collect()
}

/// The intersection of two subspaces.
fn intersection(a: &[[i64; 3]], b: &[[i64; 3]]) -> Basis {
    nullspace(&[nullspace(a), nullspace(b)].concat())
}

/// The order in which the rule picks the first face of a cubic form: as [`point_rank`], but the
/// latest pivots first (`0,k,l`, `h,h,l`, `0,1,1`).
fn cubic_rank(basis: &[[i64; 3]]) -> Vec<i64> {
    let (rows, pivots) = primitive_echelon(basis);
    let flat: Vec<i64> = rows.iter().flatten().copied().collect();
    let count = |n: usize| i64::try_from(n).expect("few entries");
    let mut rank = vec![
        flat.iter().map(|x| x.abs()).max().unwrap_or(0),
        count(flat.iter().filter(|&&x| x < 0).count()),
        count(flat.iter().filter(|&&x| x != 0).count()),
    ];
    rank.extend(pivots.iter().map(|&p| -count(p)));
    rank.extend(flat.iter().map(|x| -x));
    rank
}

/// The kind of an operation of a point group, as [`signature`] counts them: whether it is proper,
/// and the n of n or n̄, from its determinant and trace. The rotation part ±W of an operation of
/// odd dimension turns by θ with ±tr W = (N − 2) + 2 cos θ ([`order_of_angle`]); an improper
/// operation of even dimension is a reflection.
fn kind_of<const N: usize>(t: &Matrix<Rational, N>) -> (bool, u8) {
    let trace = trace(t);
    assert!(trace.is_integer(), "an eigensymmetry is crystallographic");
    let proper = t.det().expect(SMALL).signum() > 0;
    if !proper && N.is_multiple_of(2) {
        // det W = −1 with eigenvalues ±1 and tr W = N − 2 only for one −1: a reflection.
        assert!(
            trace.numer() == i64::try_from(N).expect("a small dimension") - 2,
            "an eigensymmetry of a form is crystallographic"
        );
        return (false, 2);
    }
    let hyperplane = i128::try_from(N).expect("a small dimension") - 2;
    let rotation_trace = i128::from(if proper {
        trace.numer()
    } else {
        -trace.numer()
    });
    let order = order_of_angle(rotation_trace - hyperplane)
        .expect("an eigensymmetry of a form is crystallographic");
    (proper, order)
}

fn trace<const N: usize>(m: &Matrix<Rational, N>) -> Rational {
    (0..N)
        .try_fold(Rational::default(), |s, i| s.checked_add(m.rows()[i][i]))
        .expect(SMALL)
}

fn rational(v: [i64; 3]) -> Vector<Rational, 3> {
    Vector::new(v.map(|x| Rational::integer(x).expect(SMALL)))
}

/// h·T for a face h.
fn image(t: &Matrix<Rational, 3>, h: &Vector<Rational, 3>) -> Vector<Rational, 3> {
    t.transpose().checked_apply(h).expect(SMALL)
}

/// The eigensymmetry of a form: every linear map T, orthogonal in the reciprocal metric `metric`,
/// that permutes its faces (h ↦ h·T); for faces in one plane the map keeps the normal of the plane
/// up to its sign. T maps rational faces onto rational faces, so it is rational; the faces of an
/// orbit of a class have equal length in a metric of its family, so that matching their mutual
/// products makes T orthogonal. Three faces or more.
fn eigensymmetry(faces: &[[i64; 3]], metric: &Matrix<i64, 3>) -> Vec<Matrix<Rational, 3>> {
    let dot = |a: [i64; 3], b: [i64; 3]| -> i64 {
        Vector::new(a)
            .dot(&metric.checked_apply(&Vector::new(b)).expect(SMALL))
            .expect(SMALL)
    };
    let cross = |a: [i64; 3], b: [i64; 3]| {
        *Vector::new(a)
            .checked_cross(&Vector::new(b))
            .expect(SMALL)
            .components()
    };
    let a = faces[0];
    let b = *faces
        .iter()
        .find(|&&h| cross(a, h) != [0, 0, 0])
        .expect("a form of three faces has two that are not parallel");
    let c = faces
        .iter()
        .copied()
        .find(|&h| Vector::new(cross(a, b)).dot(&Vector::new(h)).expect(SMALL) != 0);
    // The images of the third vector of the basis: the faces, or for faces in one plane its
    // normal both ways, the face z with z·G*·h = 0 for every face h of the plane: z ∝ (a×b)·G*⁻¹,
    // with the adjugate for the inverse.
    let thirds: Vec<[i64; 3]> = if c.is_some() {
        faces.to_vec()
    } else {
        {
            let inverse = metric.inverse().expect("a metric is positive definite");
            let det = Rational::integer(metric.det().expect(SMALL)).expect(SMALL);
            let adjugate = Matrix::new(inverse.rows().map(|row| {
                row.map(|x| {
                    let y = x.checked_mul(det).expect(SMALL);
                    assert!(y.is_integer(), "the adjugate is integer");
                    y.numer()
                })
            }));
            let z = primitive(
                *adjugate
                    .checked_apply(&Vector::new(cross(a, b)))
                    .expect(SMALL)
                    .components(),
            );
            vec![z, z.map(|x| -x)]
        }
    };
    let c = c.unwrap_or(thirds[0]);
    let basis = Matrix::new([a, b, c])
        .inverse()
        .expect("three faces not in a plane");
    let set: Vec<Vector<Rational, 3>> = faces.iter().map(|&h| rational(h)).collect();
    let (ab, ac, bc) = (dot(a, b), dot(a, c), dot(b, c));
    let mut out: Vec<Matrix<Rational, 3>> = Vec::new();
    for &p in faces {
        for &q in faces.iter().filter(|&&q| dot(p, q) == ab) {
            for &r in thirds
                .iter()
                .filter(|&&r| dot(p, r) == ac && dot(q, r) == bc)
            {
                // a·T = p, b·T = q, c·T = r.
                let images = Matrix::new([p, q, r].map(|v| *rational(v).components()));
                let t = basis.checked_mul(&images).expect(SMALL);
                if set.iter().all(|h| set.contains(&image(&t, h))) && !out.contains(&t) {
                    out.push(t);
                }
            }
        }
    }
    out
}

/// The crystal class of an eigensymmetry, by the kinds of its operations.
fn class_of(group: &[Matrix<Rational, 3>]) -> CrystalClass {
    let mut kinds: Vec<(bool, u8)> = group.iter().map(kind_of).collect();
    kinds.sort_unstable();
    CrystalClass::ALL
        .iter()
        .copied()
        .find(|c| signature(&elements(c.default_setting().operations())) == kinds)
        .expect("the eigensymmetry of a form of three faces or more is a crystal class")
}

/// The highest order of the rotations of an eigensymmetry about the normal of a mirror that fixes
/// the face `f`; 0 where no mirror does.
fn mirror_axis(group: &[Matrix<Rational, 3>], f: [i64; 3]) -> u8 {
    let one = Rational::integer(1).expect(SMALL);
    let f = rational(f);
    let mut axis = 0;
    for m in group {
        if m.det().expect(SMALL).signum() > 0 || trace(m) != one || image(m, &f) != f {
            continue;
        }
        // The normal: a row of I − M that is not zero; M reverses it.
        let v = (0..3)
            .map(|i| {
                Vector::new(std::array::from_fn(|j| {
                    let identity = Rational::integer(i64::from(i == j)).expect(SMALL);
                    identity.checked_sub(m.rows()[i][j]).expect(SMALL)
                }))
            })
            .find(|v: &Vector<Rational, 3>| v.components().iter().any(|x| !x.is_zero()))
            .expect("a reflection is not the identity");
        let Ok(rotations) = action::stabiliser(group, |r| {
            Ok::<_, Infallible>(r.det().expect(SMALL).signum() > 0 && image(r, &v) == v)
        });
        let order = rotations.len();
        axis = axis.max(u8::try_from(order).expect("a rotation has order at most 6"));
    }
    axis
}

/// A setting prepared for the computation, in its working basis: its own, the hexagonal one for
/// rhombohedral axes, where the holohedry `6/mmm` and its positions are given.
struct Work {
    ops: Vec<[[i64; 3]; 3]>,
    holohedry: Vec<[[i64; 3]; 3]>,
    holohedry_positions: &'static [WyckoffPosition<3>],
    metric: Matrix<i64, 3>,
    /// Q and 3P for rhombohedral axes.
    change: Option<Change>,
    cubic: bool,
    hexagonal_family: bool,
    bravais_miller: bool,
}

impl Work {
    fn new(setting: Setting<CrystalClass>) -> Self {
        let system = setting.key().crystal_system();
        let change = (setting.axes() == Some(LatticeAxes::Rhombohedral)).then(rhombohedral_change);
        let own = setting.operations().iter().map(rows);
        // W in the hexagonal basis: P·W·Q = (3P·W·Q)/3.
        let ops = match change {
            Some((q, p3)) => own
                .map(|w| {
                    let m = Matrix::new(p3)
                        .checked_mul(&Matrix::new(w))
                        .and_then(|m| m.checked_mul(&Matrix::new(q)))
                        .expect(SMALL);
                    m.rows().map(|row| {
                        row.map(|x| {
                            assert_eq!(x % 3, 0, "the operations keep the hexagonal lattice");
                            x / 3
                        })
                    })
                })
                .collect(),
            None => own.collect(),
        };
        let holo = holohedry(setting);
        let holohedry: Vec<[[i64; 3]; 3]> = holo.operations().iter().map(rows).collect();
        // G* = Σ W·M·Wᵀ over the holohedry: W·G*·Wᵀ = G* for every W, as h ↦ h·W requires.
        let metric = holohedry.iter().fold(Matrix::new([[0; 3]; 3]), |sum, w| {
            let w = Matrix::new(*w);
            let term = w
                .checked_mul(&Matrix::new(GENERAL_FORM))
                .and_then(|m| m.checked_mul(&w.transpose()))
                .expect(SMALL);
            Matrix::new(std::array::from_fn(|i| {
                std::array::from_fn(|j| sum.rows()[i][j] + term.rows()[i][j])
            }))
        });
        Self {
            ops,
            holohedry,
            holohedry_positions: holo.wyckoff_positions(),
            metric,
            change,
            cubic: system == CrystalSystem::Cubic,
            hexagonal_family: matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal),
            bravais_miller: setting.bravais_miller(),
        }
    }

    /// A face in the working basis: h·Q.
    fn to_work(&self, h: [i64; 3]) -> [i64; 3] {
        match self.change {
            Some((q, _)) => apply_to_face(&q, h),
            None => h,
        }
    }

    /// A face of the working basis in the setting's own: h·3P, reduced.
    fn to_own(&self, h: [i64; 3]) -> [i64; 3] {
        match self.change {
            Some((_, p3)) => primitive(apply_to_face(&p3, h)),
            None => h,
        }
    }

    fn own(&self, space: &[[i64; 3]]) -> Basis {
        key(&space.iter().map(|&h| self.to_own(h)).collect::<Vec<_>>())
    }

    fn face_stabiliser(group: &[[[i64; 3]; 3]], h: [i64; 3]) -> usize {
        let Ok(stabiliser) =
            action::stabiliser(group, |w| Ok::<_, Infallible>(apply_to_face(w, h) == h));
        stabiliser.len()
    }

    /// The faces of the form of h, each once, in the order of the operations.
    fn face_orbit(&self, h: [i64; 3]) -> Vec<[i64; 3]> {
        let Ok(faces) = action::images(&self.ops, |w| Ok::<_, Infallible>(apply_to_face(w, h)));
        faces
    }

    /// The sample faces of a subspace with the least site symmetry in the holohedry.
    fn generic(&self, space: &[[i64; 3]]) -> Vec<[i64; 3]> {
        let faces: Vec<[i64; 3]> = SAMPLES[space.len() - 1]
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

    /// The kinds of the forms of a subspace: one, or for cubic faces (hhl) two that differ by
    /// the condition, |h| < |l| first.
    fn kinds(&self, space: &[[i64; 3]]) -> Vec<Kind> {
        let generic = self.generic(space);
        let samples = if self.cubic && space.len() == 2 {
            &generic[..]
        } else {
            &generic[..1]
        };
        let mut out: Vec<Kind> = Vec::new();
        for &h in samples {
            let k = self.form_type(&self.face_orbit(h));
            if !out.iter().any(|x| x.0 == k.0) {
                out.push(k);
            }
        }
        assert!(
            out.len() == 1 || out.iter().all(|k| k.1.is_some()),
            "the kinds of one subspace differ by a condition"
        );
        out.sort_by_key(|k| k.1 != Some(HhlCondition::HSmaller));
        out
    }

    /// The kind of the form with these faces.
    fn form_type(&self, faces: &[[i64; 3]]) -> Kind {
        match faces.len() {
            1 => return (CrystalFormType::Pedion, None),
            2 if faces[1] == faces[0].map(|x| -x) => return (CrystalFormType::Pinacoid, None),
            2 => return (CrystalFormType::Sphenoid, None),
            _ => {}
        }
        let group = eigensymmetry(faces, &self.metric);
        let class = Eigensymmetry::Class(class_of(&group));
        let candidates: Vec<CrystalFormType> = CrystalFormType::ALL
            .iter()
            .copied()
            .filter(|t| t.faces() == faces.len() && t.eigensymmetry() == class)
            .collect();
        if let [t] = candidates[..] {
            return (t, None);
        }
        let axis = mirror_axis(&group, faces[0]);
        let by_axis: Vec<CrystalFormType> = candidates
            .into_iter()
            .filter(|&t| distinction(t).0.is_none_or(|n| n == axis))
            .collect();
        if let [t] = by_axis[..] {
            return (t, None);
        }
        // The cubic forms on (hhl): |h| < |l| where the two smaller components are equal.
        let mut abs = faces[0].map(i64::abs);
        abs.sort_unstable();
        let condition = if abs[0] == abs[1] {
            HhlCondition::HSmaller
        } else {
            HhlCondition::HLarger
        };
        let by_condition: Vec<CrystalFormType> = by_axis
            .into_iter()
            .filter(|&t| distinction(t).1 == Some(condition))
            .collect();
        match by_condition[..] {
            [t] => (t, Some(condition)),
            _ => panic!("faces, eigensymmetry and geometry decide the kind of a form"),
        }
    }

    /// The first face ITA prints for a limiting form on `space`, a subspace of the faces `basic`
    /// of the position: in the orbit of the space, a listed one, otherwise by the rule: integer
    /// pivots first, then those in `basic`, then the order of the family. In the working basis.
    fn first_of(
        &self,
        space: &[[i64; 3]],
        basic: &[[i64; 3]],
        listed: &[Basis],
        used: &mut Vec<Basis>,
    ) -> Basis {
        let spaces: Vec<Basis> = orbit(&self.ops, space, apply_to_face)
            .iter()
            .map(|s| self.own(s))
            .collect();
        let basic = self.own(basic);
        let in_basic = |s: &Basis| key(&[basic.clone(), s.clone()].concat()) == basic;
        let integral = |s: &Basis| {
            let (rows, pivots) = primitive_echelon(s);
            rows.iter().zip(&pivots).all(|(r, &p)| r[p] == 1)
        };
        let rank = |s: &Basis| {
            let mut r = vec![i64::from(!integral(s)), i64::from(!in_basic(s))];
            r.extend(if self.hexagonal_family {
                face_rank(s)
            } else if self.cubic {
                cubic_rank(s)
            } else {
                point_rank(s)
            });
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
    fn holohedry_letter(&self, space: &[[i64; 3]]) -> char {
        let spaces = orbit(&self.holohedry, space, apply_to_face);
        faced(self.holohedry_positions)
            .find(|(_, face)| spaces.contains(&key(&face_span(face))))
            .expect("every face is in a position of the holohedry")
            .0
            .letter()
    }

    /// Whether a space of faces is parallel to the axis c (l = 0), not in the cubic family.
    fn parallel_to_axis(&self, space: &[[i64; 3]]) -> bool {
        !self.cubic && space.iter().all(|h| h[2] == 0)
    }

    /// Whether `a` is a subspace of a space in the orbit of `b`.
    fn contained(&self, a: &[[i64; 3]], b: &[[i64; 3]]) -> bool {
        a.len() < b.len()
            && orbit(&self.ops, b, apply_to_face)
                .iter()
                .any(|o| key(&[o.as_slice(), a].concat()) == *o)
    }

    /// The face of a space as ITA writes it, in the setting's own basis.
    fn face(&self, space: &[[i64; 3]]) -> SymbolicIndices<3> {
        format_face(&self.own(space), self.bravais_miller)
            .parse()
            .expect("a face written by the crate reads back")
    }
}

/// The subspaces of the faces `f` of a position that are fixed by an operation of the holohedry,
/// and their intersections, each once.
fn special_subspaces(work: &Work, f: &[[i64; 3]]) -> Vec<Basis> {
    let mut found: Vec<Basis> = Vec::new();
    let add = |s: Basis, found: &mut Vec<Basis>| {
        if s.is_empty() || s.len() >= f.len() {
            return;
        }
        let k = key(&s);
        if !found.contains(&k) {
            found.push(k);
        }
    };
    for w in &work.holohedry {
        // Faces h = Σ c_r f_r with h·W = h.
        let equations: Vec<Vec<i64>> = (0..3)
            .map(|j| {
                f.iter()
                    .map(|&row| apply_to_face(w, row)[j] - row[j])
                    .collect()
            })
            .collect();
        let coefficients = nullspace_n(&equations, f.len());
        add(
            coefficients.iter().map(|c| combine(f, c)).collect(),
            &mut found,
        );
    }
    loop {
        let size = found.len();
        let list = found.clone();
        for a in &list {
            for b in &list {
                add(intersection(a, b), &mut found);
            }
        }
        if found.len() == size {
            return found;
        }
    }
}

/// The crystal forms of a setting.
fn forms(setting: Setting<CrystalClass>, conventions: &Conventions) -> Box<[CrystalForm<3>]> {
    let work = Work::new(setting);
    let listed_faces: Vec<Basis> = listed(&conventions.first_faces, setting)
        .iter()
        .map(|p| key(&face_span(&p.parse().expect("convention data read"))))
        .collect();
    let order = listed(&conventions.limiting_order, setting);
    let mut used: Vec<Basis> = Vec::new();
    let mut ordered = false;
    let mut out: Vec<CrystalForm<3>> = Vec::new();
    // The origin `o` is no position of faces.
    for (p, face) in faced(setting.wyckoff_positions()) {
        let f = key(&face_span(&face)
            .iter()
            .map(|&h| work.to_work(h))
            .collect::<Vec<_>>());
        let site = Work::face_stabiliser(&work.ops, work.generic(&f)[0]);
        let form = |basic: bool, (form_type, condition): Kind, miller_indices| CrystalForm {
            letter: p.letter(),
            multiplicity: p.multiplicity(),
            site_symmetry: p.site_symmetry().into(),
            basic,
            form_type,
            miller_indices,
            condition,
        };
        let basic = work.kinds(&f);
        out.extend(basic.iter().map(|&k| form(true, k, face)));
        let mut limiting: Vec<(Basis, Kind)> = Vec::new();
        let mut seen: Vec<Basis> = Vec::new();
        for s in special_subspaces(&work, &f) {
            if seen.contains(&s) {
                continue;
            }
            seen.extend(orbit(&work.ops, &s, apply_to_face));
            if Work::face_stabiliser(&work.ops, work.generic(&s)[0]) != site {
                continue;
            }
            for k in work.kinds(&s) {
                if !basic.iter().any(|b| b.0 == k.0) {
                    limiting.push((work.first_of(&s, &f, &listed_faces, &mut used), k));
                }
            }
        }
        // A subspace of another limiting form of the same kind adds no form of its own.
        for i in (0..limiting.len()).rev() {
            let (a, kind) = &limiting[i];
            if limiting
                .iter()
                .enumerate()
                .any(|(j, (b, other))| j != i && other.0 == kind.0 && work.contained(a, b))
            {
                let _ = limiting.remove(i);
            }
        }
        // The rule: more free indices first, then faces parallel to c, then by the letter of the
        // position of the holohedry, descending.
        limiting.sort_by_cached_key(|(s, _)| {
            (
                Reverse(s.len()),
                !work.parallel_to_axis(s),
                Reverse(work.holohedry_letter(s)),
            )
        });
        // The convention data reorder the forms of the kinds they list among their places.
        let places: Vec<usize> = (0..limiting.len())
            .filter(|&i| order.contains(&limiting[i].1.0))
            .collect();
        if places.len() > 1 {
            ordered = true;
            let mut reordered: Vec<(Basis, Kind)> =
                places.iter().map(|&i| limiting[i].clone()).collect();
            reordered.sort_by_key(|(_, k)| order.iter().position(|t| *t == k.0));
            for (&i, l) in places.iter().zip(reordered) {
                limiting[i] = l;
            }
        }
        out.extend(
            limiting
                .into_iter()
                .map(|(s, k)| form(false, k, work.face(&s))),
        );
    }
    assert_eq!(
        used.len(),
        listed_faces.len(),
        "every first face listed is that of a form"
    );
    assert!(
        order.is_empty() || ordered,
        "the order listed is that of limiting forms of one position"
    );
    out.into()
}

static FORMS: Cache<CrystalClass, Box<[Box<[CrystalForm<3>]>]>> = Cache::new();

impl Setting<CrystalClass> {
    /// The crystal forms, as ITA 2016 Table 3.2.3.2 (pp. 745–769) prints them: by Wyckoff
    /// position, in the order of [`wyckoff_positions`](Self::wyckoff_positions); for each its
    /// basic form (for the cubic faces (hhl) two, |h| < |l| first), then its limiting forms (ITA
    /// 2016 § 3.2.1.2.2, p. 723): more free indices first, then the faces parallel to c, then by
    /// the letter of their position in the holohedry, descending; where ITA's order or first face
    /// follows no rule, by convention data.
    ///
    /// # Panics
    ///
    /// Where the data of the crate give no unique kind of a form, a fault of the crate.
    #[must_use]
    pub fn crystal_forms(self) -> &'static [CrystalForm<3>] {
        let all = FORMS.get(self.key(), |class| {
            let conventions = Conventions::standard();
            class
                .settings()
                .iter()
                .map(|&s| forms(s, &conventions))
                .collect()
        });
        &all[self.index() - 1]
    }
}

mod plane;

#[cfg(test)]
mod tests;
