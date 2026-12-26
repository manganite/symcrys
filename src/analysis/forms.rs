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
//! no rule, the family gives as data ([`FormFamily`]; `docs/process/conventions.md`, "Crystal
//! forms").

use std::cmp::Reverse;

use super::orbits::checked;
use super::wyckoff::point::{Family, Table, listed, positions_of};
use super::wyckoff::subspaces::{Vectors, key};
use crate::basis::indices::SymbolicIndices;
use crate::basis::{CoordinateChange, Hkl};
use crate::catalogue::{Cache, CrystalFormTypes, FormTypes, PointGroupKey, Setting};
use crate::error::Result;
use crate::math::exact::integer_rank;
use crate::op::PointOp;

mod faces;
mod types;
mod work;

use faces::{face_span, first_faces, format_face};
use work::Work;

/// One crystal form of a point group, a set of equivalent faces: its type, the indices of one face,
/// the number of its faces and their symmetry.
///
/// In the plane it is an edge form, on the line a form of one or two points. Given by
/// [`Setting::crystal_forms`] and [`Setting::crystal_form`]. The type of the form is a
/// [`CrystalFormType`](crate::crystal_classes::CrystalFormType), a
/// [`PlaneCrystalFormType`](crate::plane_point_groups::PlaneCrystalFormType) or a
/// [`LineCrystalFormType`](crate::line_point_groups::LineCrystalFormType), by the dimension `N`.
///
/// # Printed source
///
/// ITA 2016 Table 3.2.3.2 (pp. 745–769) for the crystal classes and Table 3.2.3.1 (pp. 742–744) for
/// the plane point groups.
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
    /// The letter of the Wyckoff position to which the faces belong.
    #[must_use]
    pub fn letter(&self) -> char {
        self.letter
    }

    /// The number of faces of the form, in the plane of edges, on the line of points.
    #[must_use]
    pub fn multiplicity(&self) -> usize {
        self.multiplicity
    }

    /// The face symmetry as an oriented symbol, such as `..m` or `4mm`: the site symmetry of the
    /// Wyckoff position of the faces
    /// ([`WyckoffPosition::site_symmetry_symbol`](crate::WyckoffPosition::site_symmetry_symbol)).
    #[must_use]
    pub fn face_symmetry_symbol(&self) -> &str {
        &self.face_symmetry_symbol
    }

    /// The operations of the face symmetry, those that leave the face of
    /// [`miller_indices`](Self::miller_indices) unchanged for every value of its indices: their
    /// indices in [`Setting::operations`], counted from 0 and ascending.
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
    // The operations W with h·W = h for the row h (ITA 2016 § 3.2.1.2.2, pp. 722–723).
    #[must_use]
    pub fn face_symmetry_operations(&self) -> &[usize] {
        &self.face_symmetry_operations
    }

    /// Whether the form is a basic form of its position; otherwise it is a limiting form, a special
    /// shape that the basic form takes at certain indices.
    ///
    /// A position has one basic form, but two for the faces (hhl) of `-43m` and `m-3m`, for
    /// `|h| < |l|` and `|h| > |l|`. A limiting form has the number of faces and the face symmetry
    /// of the basic form, but another type: the ditetragonal prism (hk0) of `4mm` beside the
    /// ditetragonal pyramid (hkl).
    // The faces of a limiting form lie on a symmetry element of the holohedry (ITA 2016
    // § 3.2.1.2.2, p. 723).
    #[must_use]
    pub fn is_basic(&self) -> bool {
        self.basic
    }

    /// The type of the form, such as the tetragonal prism.
    pub fn form_type(&self) -> <CrystalFormTypes<N> as FormTypes>::FormType {
        self.form_type
    }

    /// The Miller indices of one face of the form, from which the group makes the others: letters
    /// where an index is free, as in `h,h,l`, otherwise numbers, as in `1,0,0`.
    ///
    /// On hexagonal axes the index i = −(h + k) is added: h, k, i, l in space, as in `h,0,-h,l`,
    /// and h, k, i in the plane.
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
    /// [`pivot_rank`](super::wyckoff::subspaces::pivot_rank) with the earliest pivots first: the
    /// smallest greatest coefficient, the fewest negative and non-zero ones, the earliest pivots,
    /// the greatest coefficients in reading order.
    EarliestPivots,
    /// As [`EarliestPivots`](Self::EarliestPivots), but the latest pivots first (`0,k,l`,
    /// `h,h,l`, `0,1,1`).
    LatestPivots,
    /// [`face_rank`](super::wyckoff::subspaces::face_rank): the smallest greatest coefficient,
    /// then the greatest coefficients in reading order; the first face of a special position is
    /// also picked from its orbit by it.
    Coefficients,
}

/// What a family decides of a setting for the computation of its crystal forms.
#[derive(Debug, Clone)]
pub(crate) struct FormFrame<K, const N: usize> {
    /// The holohedry of the group (that of the lattice systems on whose lattices it acts; for a
    /// trigonal class the hexagonal holohedry), in the orientation of the setting: the setting
    /// whose basis the computation works in.
    pub(crate) holohedry: Setting<K>,
    /// The change from the basis of the holohedry to that of the setting, where they differ. Its
    /// inverse has an integer matrix: the basis of the setting holds that of the holohedry in
    /// its lattice.
    pub(crate) change: Option<CoordinateChange<N>>,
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

/// The crystal forms of a setting, and which of them each face makes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SettingForms<const N: usize>
where
    CrystalFormTypes<N>: FormTypes,
{
    /// The forms in their order.
    forms: Box<[CrystalForm<N>]>,
    /// The spaces of faces fixed by an operation of the holohedry, their intersections and the
    /// space of all faces, those of fewer dimensions first: a face makes the form of the first
    /// that holds it.
    spaces: Box<[FaceSpace<N>]>,
}

/// A space of faces, in the basis of the setting, whose general faces make one form, or one of
/// two that differ by the condition of their types.
#[derive(Debug, PartialEq, Eq)]
struct FaceSpace<const N: usize> {
    /// A basis of the space.
    basis: Vectors<N>,
    /// The places of its forms among the forms of the setting.
    forms: Vec<usize>,
}

impl<const N: usize> FaceSpace<N> {
    /// Whether the space holds the face h, for indices of any size.
    fn holds(&self, h: [i64; N]) -> bool {
        let mut with = self.basis.clone();
        with.push(h);
        integer_rank(&with) == self.basis.len()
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
    fn forms_cache() -> &'static Cache<Self, Box<[SettingForms<N>]>>
    where
        CrystalFormTypes<N>: FormTypes;

    /// The condition a face meets, where two types differ by it; none in a family whose types have
    /// none.
    fn condition_of(_face: [i64; N]) -> Option<<Self::FormType as FormTypeData<N>>::Condition> {
        None
    }
}

/// Reorders the limiting forms of a position, each with its space, as the convention data list
/// their types: the forms of the types listed among their places. Whether there were two or more.
fn reorder<S: Clone, T: Copy + Eq>(limiting: &mut [(S, T)], order: &[T]) -> bool {
    let places: Vec<usize> = (0..limiting.len())
        .filter(|&i| order.contains(&limiting[i].1))
        .collect();
    if places.len() < 2 {
        return false;
    }
    let mut reordered: Vec<_> = places.iter().map(|&i| limiting[i].clone()).collect();
    reordered.sort_by_key(|(_, k)| order.iter().position(|t| t == k));
    for (&i, l) in places.iter().zip(reordered) {
        limiting[i] = l;
    }
    true
}

/// The spaces of faces of a position with the places of their forms: `orbits` are the orbits of the
/// spaces, each with the types of the forms of its general faces, `forms` the forms of the position,
/// each with its space and its type, the first of them at the place `first` among the forms of the
/// setting. The form is the one of the type whose space holds the faces.
///
/// # Panics
///
/// Where no form or more than one is that of a space, a fault of the crate.
fn face_spaces<T: Eq, const N: usize>(
    work: &Work<N>,
    orbits: Vec<(Vec<Vectors<N>>, Vec<T>)>,
    forms: &[(Vectors<N>, T)],
    first: usize,
) -> Vec<FaceSpace<N>> {
    let place = |orbit: &[Vectors<N>], form_type: &T| {
        // A space of the orbit itself is found without computing the orbit of the space of the form.
        let mut places = (0..forms.len()).filter(|&i| {
            let (space, of_form) = &forms[i];
            of_form == form_type && (orbit.contains(space) || work.lies_in(&orbit[0], space))
        });
        let place = places.next().expect("a form of the type holds the faces");
        assert!(places.next().is_none(), "one form holds the faces");
        first + place
    };
    orbits
        .into_iter()
        .flat_map(|(orbit, types)| {
            let places: Vec<usize> = types.iter().map(|k| place(&orbit, k)).collect();
            orbit.into_iter().map(move |s| FaceSpace {
                basis: work.own(&s),
                forms: places.clone(),
            })
        })
        .collect()
}

/// The crystal forms of a setting, and which of them each face makes.
///
/// The form of a face is that of the general faces of the least space of `spaces` that holds it.
/// The face is general in that space: an operation of the holohedry that fixes the face fixes the
/// space, so that the types of the two are the same.
fn forms<K: FormFamily<N>, const N: usize>(
    setting: Setting<K>,
    conventions: &FormConventions<K, K::FormType>,
) -> SettingForms<N>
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
    let mut spaces: Vec<FaceSpace<N>> = Vec::new();
    // The origin `o` is no position of faces.
    for (p, face) in positions.iter().zip(first) {
        let Some(face) = face else { continue };
        let f = key(&face.iter().map(|&h| work.to_work(h)).collect::<Vec<_>>());
        let general = work.generic(&f);
        let site = Work::face_stabiliser(&work.ops, general[0]);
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
        let basic = work.form_types::<K>(&general);
        out.extend(basic.iter().map(|&k| form(true, k, &f, indices)));
        let mut limiting = Vec::new();
        let mut seen: Vec<Vectors<N>> = Vec::new();
        // The orbits of the spaces of faces of the position, with the types of their forms.
        let mut orbits = vec![(work.space_orbit(&f), basic.clone())];
        for s in work.special_subspaces(&f) {
            if seen.contains(&s) {
                continue;
            }
            let orbit = work.space_orbit(&s);
            seen.extend_from_slice(&orbit);
            let general = work.generic(&s);
            if Work::face_stabiliser(&work.ops, general[0]) != site {
                continue;
            }
            let types = work.form_types::<K>(&general);
            for &k in &types {
                if !basic.contains(&k) {
                    limiting.push((work.first_of(&orbit, &f, &listed_faces, &mut used), k));
                }
            }
            orbits.push((orbit, types));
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
        ordered |= reorder(&mut limiting, order);
        let first_form = out.len() - basic.len();
        let on_faces = basic.iter().map(|&k| (f.clone(), k));
        let of_position: Vec<_> = on_faces.chain(limiting.iter().cloned()).collect();
        spaces.extend(face_spaces(&work, orbits, &of_position, first_form));
        out.extend(
            limiting
                .iter()
                .map(|(s, k)| form(false, *k, s, work.face(s))),
        );
    }
    spaces.sort_by_key(|s| s.basis.len());
    assert_eq!(
        used.len(),
        listed_faces.len(),
        "every first face listed is that of a form"
    );
    assert!(
        order.is_empty() || ordered,
        "the order listed is that of limiting forms of one position"
    );
    SettingForms {
        forms: out.into(),
        spaces: spaces.into(),
    }
}

pub(crate) mod family {
    use super::{CrystalForm, FormFamily, FormTypeData, SettingForms, checked, forms};
    use crate::basis::Hkl;
    use crate::catalogue::{CrystalFormTypes, FormTypes, PointGroupKey, Setting};
    use crate::error::Result;

    /// The families of point groups whose settings have crystal forms in dimension N: the
    /// crystal classes, the plane point groups and the point groups of one dimension.
    pub trait Forms<const N: usize>: PointGroupKey
    where
        CrystalFormTypes<N>: FormTypes,
    {
        /// The crystal forms of a setting.
        fn crystal_forms_of(setting: Setting<Self>) -> &'static [CrystalForm<N>];

        /// The crystal form of a face.
        fn crystal_form_of(setting: Setting<Self>, face: Hkl<N>)
        -> Result<&'static CrystalForm<N>>;
    }

    impl<K, const N: usize> Forms<N> for K
    where
        K: FormFamily<N>,
        CrystalFormTypes<N>: FormTypes<FormType = K::FormType>,
    {
        fn crystal_forms_of(setting: Setting<Self>) -> &'static [CrystalForm<N>] {
            &setting_forms(setting).forms
        }

        fn crystal_form_of(
            setting: Setting<Self>,
            face: Hkl<N>,
        ) -> Result<&'static CrystalForm<N>> {
            let Hkl(h) = checked(face)?;
            let all = setting_forms(setting);
            let space = all
                .spaces
                .iter()
                .find(|s| s.holds(h))
                .expect("the space of all faces holds every face");
            let form = match space.forms[..] {
                [i] => &all.forms[i],
                _ => space
                    .forms
                    .iter()
                    .map(|&i| &all.forms[i])
                    .find(|f| f.form_type().condition() == K::condition_of(h))
                    .expect("two forms on one space of faces differ by their condition"),
            };
            Ok(form)
        }
    }

    /// The crystal forms of a setting, from the cache of its family.
    fn setting_forms<K, const N: usize>(setting: Setting<K>) -> &'static SettingForms<N>
    where
        K: FormFamily<N>,
        CrystalFormTypes<N>: FormTypes<FormType = K::FormType>,
    {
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

impl<K: PointGroupKey> Setting<K> {
    /// The crystal forms of a point group: for each kind of face the form that the group makes of
    /// it, with its type and its face symmetry; in the plane of edges, on the line of points.
    ///
    /// They follow the letters of the Wyckoff positions, from the general one on. For each position
    /// come its basic form, for faces with general indices, then its limiting forms, the special
    /// shapes it takes at certain indices: for `4mm` the ditetragonal pyramid (hkl), then the
    /// ditetragonal prism (hk0). In a cubic class the faces (hhl) give two forms, one for
    /// `|h| < |l|`, then one for `|h| > |l|`: both are basic forms in `-43m` and `m-3m`, limiting
    /// forms in the other classes. [`crystal_form`](Self::crystal_form) gives the one that a given
    /// face makes.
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
    // The limiting forms of a position: more free indices first, then the faces parallel to c, then
    // by the letter of their position in the holohedry, descending; where ITA's order or first face
    // follows no rule, by convention data (`docs/process/conventions.md`, "Crystal forms").
    #[must_use]
    pub fn crystal_forms<const N: usize>(self) -> &'static [CrystalForm<N>]
    where
        K: family::Forms<N>,
        CrystalFormTypes<N>: FormTypes,
    {
        K::crystal_forms_of(self)
    }

    /// The crystal form that a face makes: the one of [`crystal_forms`](Self::crystal_forms) whose
    /// faces are those equivalent to it; in the plane of an edge, on the line of a point.
    ///
    /// It is the form of these very indices, a limiting form where the face makes one: in `4mm` the
    /// face (321) makes the ditetragonal pyramid (hkl), the face (210) the ditetragonal prism
    /// (hk0). The two belong to one Wyckoff position, whose letter [`CrystalForm::letter`] gives.
    /// The indices need not be coprime.
    ///
    /// The faces of the form are the [`orbit`](Self::orbit) of the face. The face itself need not
    /// be the one that [`CrystalForm::miller_indices`] writes, only equivalent to it for some values
    /// of the letters. [`CrystalForm::face_symmetry_operations`] are those of the written face;
    /// [`site_symmetry`](Self::site_symmetry) gives those of the face asked.
    ///
    /// ```
    /// use symcrys::Hkl;
    /// use symcrys::crystal_classes::{CrystalClass, CrystalFormType};
    /// use symcrys::plane_point_groups::{PlaneCrystalFormType, PlanePointGroup};
    ///
    /// let s = CrystalClass::_4Mm.standard_setting();
    /// let pyramid = s.crystal_form(Hkl([3, 2, 1]))?;
    /// assert_eq!(pyramid.form_type(), CrystalFormType::DitetragonalPyramid);
    /// let prism = s.crystal_form(Hkl([2, 1, 0]))?;
    /// assert_eq!(prism.form_type(), CrystalFormType::DitetragonalPrism);
    /// assert!(!prism.is_basic());
    /// assert_eq!((pyramid.letter(), prism.letter()), ('d', 'd'));
    ///
    /// // In m-3m the faces {112} and {221} differ by |h| < |l| and |h| > |l|.
    /// let m3m = CrystalClass::MBar3M.standard_setting();
    /// let form_type = |h| m3m.crystal_form(Hkl(h)).map(|f| f.form_type());
    /// assert_eq!(form_type([1, 1, 2])?, CrystalFormType::TetragonTrioctahedron);
    /// assert_eq!(form_type([2, -1, 2])?, CrystalFormType::TrigonTrioctahedron);
    ///
    /// let edge = PlanePointGroup::_4Mm.standard_setting().crystal_form(Hkl([2, 1]))?;
    /// assert_eq!(edge.form_type(), PlaneCrystalFormType::Ditetragon);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`](crate::Error::ZeroVector) for a face whose indices are all zero;
    /// [`Error::Overflow`](crate::Error::Overflow) for an index of −2⁶³.
    ///
    /// # Panics
    ///
    /// As [`crystal_forms`](Self::crystal_forms).
    // The type is that of the general faces of the least space that holds the face, of those fixed
    // by operations of the holohedry (`docs/process/conventions.md`, "Crystal forms").
    pub fn crystal_form<const N: usize>(self, face: Hkl<N>) -> Result<&'static CrystalForm<N>>
    where
        K: family::Forms<N>,
        CrystalFormTypes<N>: FormTypes,
    {
        crate::error::named("Setting::crystal_form", || K::crystal_form_of(self, face))
    }
}

#[cfg(test)]
mod tests;
