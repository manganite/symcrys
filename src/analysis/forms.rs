//! The crystal forms of the point groups of every dimension (ITA 2016 § 3.2.1.2.2, p. 723),
//! computed from the operations of a setting: for each Wyckoff position its basic form and its
//! limiting forms, the type of each, and its first face. A face of N dimensions is a row h acted
//! on as h·W: a face (hkl) in three dimensions, an edge (hk) in the plane, a point (h) on the line.
//!
//! The faces of a form are an orbit of the group; its type follows from the number of its faces and
//! its eigensymmetry, the orthogonal maps that permute them, found exactly in a metric of the
//! crystal family without special lengths or angles. The basic form of a position lies on its first
//! face, which its site symmetry fixes. A limiting form of a position is a form on a subspace of
//! its faces whose faces have the same face symmetry, on an element of the holohedry of the group
//! (that of the lattice systems on whose lattices it acts; for a trigonal class the hexagonal
//! holohedry, ITA 2016 § 3.2.1.2.2, p. 723), of another type than the basic form. What a family
//! decides, the setting of its holohedry, the order of its faces and the choices of ITA that follow
//! no rule, the family gives as data ([`FormFamily`]; `docs/conventions.md`, "Crystal forms").

use std::cmp::Reverse;

use super::wyckoff::point::{Family, Table, listed, positions_of};
use super::wyckoff::subspaces::key;
use crate::basis::indices::SymbolicIndices;
use crate::catalogue::{Cache, CrystalFormTypes, FormTypes, PointGroupKey, Setting};
use crate::math::integer::lcm_i64;
use crate::math::{Matrix, Rational};
use crate::op::PointOp;

mod faces;
mod types;
mod work;

use faces::{face_span, first_faces, format_face};
use work::Work;

/// One crystal form of a Wyckoff position of a point group: of a crystal class as ITA 2016
/// Table 3.2.3.2 (pp. 745–769) prints it; in the plane (`N` = 2) an edge form of a plane point
/// group as ITA 2016 Table 3.2.3.1 (pp. 742–744) prints it; on the line (`N` = 1) a pedion or a
/// pinacoid. The dimension fixes the enumeration of its type ([`FormTypes`]): a
/// [`CrystalFormType`](crate::crystal_classes::CrystalFormType), a
/// [`PlaneCrystalFormType`](crate::plane_point_groups::PlaneCrystalFormType) or a
/// [`LineCrystalFormType`](crate::line_point_groups::LineCrystalFormType).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "<CrystalFormTypes<N> as FormTypes>::FormType: serde::Serialize"))
)]
#[must_use]
pub struct CrystalForm<const N: usize>
where
    CrystalFormTypes<N>: FormTypes,
{
    letter: char,
    multiplicity: usize,
    face_symmetry_symbol: Box<str>,
    face_symmetry_operations: Box<[usize]>,
    basic: bool,
    form_type: <CrystalFormTypes<N> as FormTypes>::FormType,
    miller_indices: SymbolicIndices<N>,
}

impl<const N: usize> CrystalForm<N>
where
    CrystalFormTypes<N>: FormTypes,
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

    /// The symbol of the oriented face symmetry of the form, the group of the operations that
    /// transform its first face (in the plane its first edge) onto itself (ITA 2016 § 3.2.1.2.2,
    /// pp. 722–723): the oriented site-symmetry symbol of its Wyckoff position, as
    /// [`WyckoffPosition::site_symmetry_symbol`](crate::WyckoffPosition::site_symmetry_symbol)
    /// gives it.
    #[must_use]
    pub fn face_symmetry_symbol(&self) -> &str {
        &self.face_symmetry_symbol
    }

    /// The 0-based indices into the operations of the setting of those that transform the first
    /// face (in the plane the first edge) onto itself for every value of its indices, ascending:
    /// the face symmetry of the form (ITA 2016 § 3.2.1.2.2, pp. 722–723), the operations W with
    /// h·W = h. Their number is the order of the group over the
    /// [`multiplicity`](Self::multiplicity).
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let mm2 = CrystalClass::Mm2.standard_setting();
    /// let forms = mm2.crystal_forms();
    /// // The general form, a rhombic pyramid on h,k,l, then the pedion 0,0,1 of position a,
    /// // which every operation of mm2 keeps.
    /// assert_eq!(forms[0].face_symmetry_operations(), [0]);
    /// let pedion = forms.last().unwrap();
    /// assert_eq!(pedion.miller_indices().to_string(), "0,0,1");
    /// assert_eq!(pedion.face_symmetry_operations(), [0, 1, 2, 3]);
    /// ```
    #[must_use]
    pub fn face_symmetry_operations(&self) -> &[usize] {
        &self.face_symmetry_operations
    }

    /// Whether the form is a basic form of the position, printed first; otherwise a limiting form,
    /// whose faces have the face symmetry of the position but lie on an element of the holohedry
    /// (ITA 2016 § 3.2.1.2.2, p. 723).
    #[must_use]
    pub fn is_basic(&self) -> bool {
        self.basic
    }

    /// The type of the form.
    pub fn form_type(&self) -> <CrystalFormTypes<N> as FormTypes>::FormType {
        self.form_type
    }

    /// ITA's first face (edge), Miller indices with letters (`h,h,l`, `h,k`) or numbers (`1,0,0`,
    /// `1,0`); with hexagonal axes Bravais–Miller indices (`h,0,-h,l`, `1,1,-2`). For a basic form
    /// the first face of the position.
    #[must_use]
    pub fn miller_indices(&self) -> &SymbolicIndices<N> {
        &self.miller_indices
    }
}

/// A type of crystal form as the computation asks it: the vocabulary of a dimension, implemented
/// by the types of each ([`FormTypes`]).
pub(crate) trait FormTypeData<const N: usize>: Copy + Eq + 'static {
    /// The point groups of the dimension, whose types the eigensymmetries are.
    type Group: PointGroupKey<Operation = PointOp<N>>;

    /// Every type.
    const ALL: &'static [Self];

    /// The number of faces.
    fn faces(self) -> usize;

    /// The eigensymmetry, a point group of the dimension; none for a Curie group, that of a cone
    /// or a cylinder.
    fn eigensymmetry_group(self) -> Option<Self::Group>;

    /// The order of the rotation of the eigensymmetry about the normal of a mirror through the
    /// first face, where it tells two types apart.
    fn mirror_axis(self) -> Option<u8> {
        None
    }

    /// A condition on the indices of a face that tells two types on the same faces apart, where
    /// a dimension has one (the condition on (hhl) of the cubic forms of three dimensions).
    type Condition: Copy + Eq;

    /// The condition of the type, where it is one of two types told apart by it.
    fn condition(self) -> Option<Self::Condition> {
        None
    }

    /// The place of the type among the types of the faces of one subspace, which differ by their
    /// condition, in the order print lists them.
    fn place(self) -> u8 {
        0
    }
}

/// The order of the faces of an orbit by which a family picks the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FaceOrder {
    /// [`point_rank`](super::wyckoff::subspaces::point_rank): the smallest greatest coefficient,
    /// the fewest negative and non-zero ones, the earliest pivots, the greatest coefficients in
    /// reading order.
    EarliestPivots,
    /// As [`EarliestPivots`](Self::EarliestPivots), but the latest pivots first (`0,k,l`,
    /// `h,h,l`).
    LatestPivots,
    /// [`face_rank`](super::wyckoff::subspaces::face_rank): the smallest greatest coefficient,
    /// then the greatest coefficients in reading order; the first face of a special position is
    /// also picked from its orbit by it.
    Coefficients,
}

/// A change from the basis of a setting into the basis its holohedry is given in, with integer
/// matrices: a face h is h·Q there; a face h′ there is h′·P here, up to a factor; an operation W
/// is P·W·Q / m there, with P the inverse of Q times m.
#[derive(Debug, Clone)]
pub(crate) struct BasisChange<const N: usize> {
    q: Matrix<i64, N>,
    p: Matrix<i64, N>,
    m: i64,
}

impl<const N: usize> BasisChange<N> {
    /// The change with Q, an integer matrix, P = m·Q⁻¹ and m the least common multiple of the
    /// denominators of Q⁻¹.
    pub(crate) fn of(q: &Matrix<Rational, N>) -> Self {
        let q = q.to_integer().expect("Q of a change of basis is integer");
        let inverse = q.inverse().expect("Q of a change of basis is invertible");
        let m = inverse
            .rows()
            .iter()
            .flatten()
            .try_fold(1, |m, x| lcm_i64(m, x.denom()))
            .expect(SMALL);
        let p = inverse.rows().map(|row| {
            row.map(|x| {
                x.checked_mul(Rational::try_from(m).expect(SMALL))
                    .expect(SMALL)
                    .numer()
            })
        });
        Self {
            q,
            p: Matrix::new(p),
            m,
        }
    }

    fn to_working(&self, h: [i64; N]) -> [i64; N] {
        *self
            .q
            .transpose()
            .checked_apply(&crate::math::Vector::new(h))
            .expect(SMALL)
            .components()
    }

    fn to_own(&self, h: [i64; N]) -> [i64; N] {
        *self
            .p
            .transpose()
            .checked_apply(&crate::math::Vector::new(h))
            .expect(SMALL)
            .components()
    }

    fn operation(&self, w: &[[i64; N]; N]) -> [[i64; N]; N] {
        let m = self
            .p
            .checked_mul(&Matrix::new(*w))
            .and_then(|m| m.checked_mul(&self.q))
            .expect(SMALL);
        m.rows().map(|row| {
            row.map(|x| {
                assert_eq!(
                    x % self.m,
                    0,
                    "the operations keep the lattice of the holohedry"
                );
                x / self.m
            })
        })
    }
}

const SMALL: &str = "the operations and faces of a point group have small entries";

/// What a family decides of a setting for the computation of its crystal forms.
#[derive(Debug, Clone)]
pub(crate) struct FormFrame<K, const N: usize> {
    /// The holohedry of the group (that of the lattice systems on whose lattices it acts; for a
    /// trigonal class the hexagonal holohedry), in the orientation of the setting: the setting
    /// whose basis the computation works in.
    pub(crate) holohedry: Setting<K>,
    /// The change into the basis of the holohedry, where it is not that of the setting.
    pub(crate) change: Option<BasisChange<N>>,
    /// The order by which the first face of an orbit is picked.
    pub(crate) order: FaceOrder,
    /// Whether faces (edges) are written with Bravais–Miller indices: hexagonal axes.
    pub(crate) bravais_miller: bool,
    /// Whether, at equal number of free indices, the limiting forms whose faces are parallel to
    /// the last axis (their last index zero) come first: in three dimensions outside the cubic
    /// crystal family, the faces parallel to c.
    pub(crate) last_axis_first: bool,
}

/// The convention data of the crystal forms of a family, as the computation takes them (GUIDE.md
/// §3: where ITA's choice follows no rule); the tests check that each entry is needed.
#[derive(Debug, Clone)]
pub(crate) struct FormConventions<K, T> {
    /// The order of the limiting forms of a position where ITA departs from the rule: the types
    /// in printed order.
    pub(crate) limiting_order: Vec<(K, usize, Vec<T>)>,
    /// The first faces of the positions where ITA prints another face of the orbit than the rule
    /// gives.
    pub(crate) first_faces: Table<K>,
    /// The first faces of limiting forms where ITA prints another face of the orbit than the rule
    /// gives.
    pub(crate) first_limiting_faces: Table<K>,
}

impl<K: Copy, T: Copy> FormConventions<K, T> {
    /// The tables from their data.
    pub(crate) fn new(
        limiting_order: &[(K, usize, &[T])],
        first_faces: &[(K, usize, &[&'static str])],
        first_limiting_faces: &[(K, usize, &[&'static str])],
    ) -> Self {
        let table = |t: &[(K, usize, &[&'static str])]| -> Table<K> {
            t.iter().map(|&(k, i, l)| (k, i, l.to_vec())).collect()
        };
        Self {
            limiting_order: limiting_order
                .iter()
                .map(|&(k, i, l)| (k, i, l.to_vec()))
                .collect(),
            first_faces: table(first_faces),
            first_limiting_faces: table(first_limiting_faces),
        }
    }
}

/// What a family of point groups without time reversal gives the computation of its crystal
/// forms: implemented by the families of the catalogue, with their data.
pub(crate) trait FormFamily<const N: usize>: Family<N> {
    /// The types of the forms of the dimension.
    type FormType: FormTypeData<N>;

    /// What the computation needs to know of a setting.
    fn form_frame(setting: Setting<Self>) -> FormFrame<Self, N>;

    /// The convention data of the family.
    fn form_conventions() -> FormConventions<Self, Self::FormType>;

    /// The cache of the forms of the family.
    fn forms_cache() -> &'static Cache<Self, Box<[Box<[CrystalForm<N>]>]>>
    where
        CrystalFormTypes<N>: FormTypes;

    /// The condition a face meets, where two types differ by it; none in a family whose types have
    /// none.
    fn condition_of(_face: [i64; N]) -> Option<<Self::FormType as FormTypeData<N>>::Condition> {
        None
    }
}

/// The crystal forms of a setting.
fn forms<K: FormFamily<N>, const N: usize>(
    setting: Setting<K>,
    conventions: &FormConventions<K, K::FormType>,
) -> Box<[CrystalForm<N>]>
where
    CrystalFormTypes<N>: FormTypes<FormType = K::FormType>,
{
    let frame = K::form_frame(setting);
    let work = Work::new(setting, &frame);
    let positions = positions_of(setting);
    let first = first_faces(
        setting,
        positions,
        &frame,
        listed(&conventions.first_faces, setting),
    );
    let listed_faces: Vec<_> = listed(&conventions.first_limiting_faces, setting)
        .iter()
        .map(|p| key(&face_span(&p.parse().expect("convention data read"))))
        .collect();
    let order = listed(&conventions.limiting_order, setting);
    let mut used = Vec::new();
    let mut ordered = false;
    let mut out: Vec<CrystalForm<N>> = Vec::new();
    // The origin `o` is no position of faces.
    for (p, face) in positions.iter().zip(first) {
        let Some(face) = face else { continue };
        let f = key(&face.iter().map(|&h| work.to_work(h)).collect::<Vec<_>>());
        let site = Work::face_stabiliser(&work.ops, work.generic(&f)[0]);
        // A form by its first face: its space of faces in the working basis and its indices.
        let form =
            |basic: bool, form_type: K::FormType, space: &[[i64; N]], miller_indices| CrystalForm {
                letter: p.letter(),
                multiplicity: p.multiplicity(),
                face_symmetry_symbol: p.site_symmetry_symbol().into(),
                face_symmetry_operations: work.face_symmetry(space),
                basic,
                form_type,
                miller_indices,
            };
        let indices = format_face(&face, frame.bravais_miller);
        let basic = work.form_types::<K>(&f);
        out.extend(basic.iter().map(|&k| form(true, k, &f, indices)));
        let mut limiting = Vec::new();
        let mut seen = Vec::new();
        for s in work.special_subspaces(&f) {
            if seen.contains(&s) {
                continue;
            }
            seen.extend(super::wyckoff::subspaces::orbit(
                &work.ops,
                &s,
                super::wyckoff::subspaces::apply_to_face,
            ));
            if Work::face_stabiliser(&work.ops, work.generic(&s)[0]) != site {
                continue;
            }
            for k in work.form_types::<K>(&s) {
                if !basic.contains(&k) {
                    limiting.push((work.first_of(&s, &f, &listed_faces, &mut used), k));
                }
            }
        }
        // A subspace of another limiting form of the same type adds no form of its own.
        for i in (0..limiting.len()).rev() {
            let (a, form_type) = &limiting[i];
            if limiting
                .iter()
                .enumerate()
                .any(|(j, (b, other))| j != i && other == form_type && work.contained(a, b))
            {
                let _ = limiting.remove(i);
            }
        }
        // The rule: more free indices first, then faces parallel to the last axis, then by the
        // letter of the position of the holohedry, descending.
        limiting.sort_by_cached_key(|(s, _)| {
            (
                Reverse(s.len()),
                !work.parallel_to_axis(s),
                Reverse(work.holohedry_letter(s)),
            )
        });
        // The convention data reorder the forms of the types they list among their places.
        let places: Vec<usize> = (0..limiting.len())
            .filter(|&i| order.contains(&limiting[i].1))
            .collect();
        if places.len() > 1 {
            ordered = true;
            let mut reordered: Vec<_> = places.iter().map(|&i| limiting[i].clone()).collect();
            reordered.sort_by_key(|(_, k)| order.iter().position(|t| t == k));
            for (&i, l) in places.iter().zip(reordered) {
                limiting[i] = l;
            }
        }
        out.extend(
            limiting
                .into_iter()
                .map(|(s, k)| form(false, k, &s, work.face(&s))),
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

pub(crate) mod family {
    use super::{CrystalForm, FormFamily, forms};
    use crate::catalogue::{CrystalFormTypes, FormTypes, PointGroupKey, Setting};

    /// The families of point groups whose settings have crystal forms in dimension N: the
    /// crystal classes, the plane point groups and the point groups of one dimension.
    pub trait Forms<const N: usize>: PointGroupKey
    where
        CrystalFormTypes<N>: FormTypes,
    {
        /// The crystal forms of a setting.
        fn crystal_forms_of(setting: Setting<Self>) -> &'static [CrystalForm<N>];
    }

    impl<K, const N: usize> Forms<N> for K
    where
        K: FormFamily<N>,
        CrystalFormTypes<N>: FormTypes<FormType = K::FormType>,
    {
        fn crystal_forms_of(setting: Setting<Self>) -> &'static [CrystalForm<N>] {
            let all = K::forms_cache().get(setting.key(), |key| {
                let conventions = K::form_conventions();
                K::settings_of(key)
                    .iter()
                    .map(|&s| forms(s, &conventions))
                    .collect()
            });
            &all[setting.number() - 1]
        }
    }
}

impl<K: PointGroupKey> Setting<K> {
    /// The crystal forms, as ITA 2016 Tables 3.2.3.2 (pp. 745–769) and 3.2.3.1 (pp. 742–744) print
    /// them for the crystal classes and the plane point groups, and by the same rules on the line:
    /// by Wyckoff position, in the order of [`wyckoff_positions`](Self::wyckoff_positions), the
    /// origin `o` left out; for each its basic form (for the cubic faces (hhl) two, |h| < |l|
    /// first), then its limiting forms (ITA 2016 § 3.2.1.2.2, p. 723): more free indices first,
    /// then the faces parallel to c, then by the letter of their position in the holohedry,
    /// descending; where ITA's order or first face follows no rule, by convention data.
    ///
    /// ```
    /// use symcrys::crystal_classes::{CrystalClass, CrystalFormType};
    /// use symcrys::line_point_groups::{LineCrystalFormType, LinePointGroup};
    /// use symcrys::plane_point_groups::{PlaneCrystalFormType, PlanePointGroup};
    ///
    /// let forms = CrystalClass::_4OverMmm.standard_setting().crystal_forms();
    /// assert_eq!(forms[0].form_type(), CrystalFormType::DitetragonalDipyramid);
    ///
    /// let forms = PlanePointGroup::_3M.standard_setting().crystal_forms();
    /// let types: Vec<_> = forms.iter().map(|f| f.form_type()).collect();
    /// assert_eq!(
    ///     types,
    ///     [
    ///         PlaneCrystalFormType::Ditrigon,
    ///         PlaneCrystalFormType::Hexagon,
    ///         PlaneCrystalFormType::Trigon
    ///     ]
    /// );
    /// assert_eq!(forms[1].miller_indices().to_string(), "1,1,-2");
    ///
    /// let forms = LinePointGroup::M.standard_setting().crystal_forms();
    /// assert_eq!(forms[0].form_type(), LineCrystalFormType::Pinacoid);
    /// ```
    ///
    /// # Panics
    ///
    /// Where the data of the crate give no unique type of a form, a fault of the crate.
    #[must_use]
    pub fn crystal_forms<const N: usize>(self) -> &'static [CrystalForm<N>]
    where
        K: family::Forms<N>,
        CrystalFormTypes<N>: FormTypes,
    {
        K::crystal_forms_of(self)
    }
}

#[cfg(test)]
mod tests;
