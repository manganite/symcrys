//! The Wyckoff positions of the plane groups (ITA 2016 Chapter 2.2, pp. 176–192, the block
//! "Positions") and of the frieze groups (ITC Vol. E Part 2, pp. 32–38), computed from the
//! operations of the group modulo its lattice, ℤ² or ℤa, and the position on which a point lies.
//!
//! The special positions are the orbits of the rotation points and mirror lines; the multiplicity
//! is the order of the group over that of the site symmetry. The letters run by increasing
//! multiplicity (ITA 2016 § 1.4.4.2, p. 63), then points before lines; among points by the point
//! of the orbit lowest by x, then y; among lines by the least key of a line over the orbit (the
//! parameter, x before y; the direction: fewer non-zero components, smaller components, fewer minus
//! signs; the constant). ITA states no rule beyond the multiplicity (its letters follow the order of
//! its data file, § 2.1.4, p. 173); this one gives its letters. The first representative of a point
//! position is the point of the orbit lowest by y, then x, its coordinates taken in (−1/2, 1/2];
//! that of a line position the least line of the orbit by the same key; two in c2mm are convention
//! data below. The coordinates are the images of the first under the operations of the (0,0)+ set
//! in their order, an image left out that repeats one before it modulo the lattice and the
//! centring (ITA 2016 § 2.1.3.11 (iv), p. 162). `docs/conventions.md`, "Plane groups".
//! The frieze groups follow the same rules modulo ℤa, a coordinate y kept as it is; they give the
//! letters and first representatives Vol. E prints.

use crate::group::translations::TranslationLattice;
use std::convert::Infallible;
use std::sync::OnceLock;

use super::{Symbol, oriented_symbol};
use crate::analysis::elements::plane::{PlaneElement, elements};
use crate::catalogue::{Cache, FriezeGroup, PlaneCrystalSystem, PlaneGroup, Setting};
use crate::group::{AffineLaw, Group, action};
use crate::lattice::Coordinates;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};

/// A setting of a group of the plane with a lattice of translations, a plane group (ℤ²) or a
/// frieze group (ℤa): what its Wyckoff positions and the analyses of its points ask of it.
pub(crate) trait PlaneSetting: Copy {
    /// The operations, the (0,0)+ set first, then for a centred group its centred copies.
    fn operations(self) -> &'static [AffineOp<2>];
    /// The operations as a group modulo the lattice.
    fn group(self) -> &'static Group<AffineLaw<2, NonMagnetic>>;
    /// The centring translations besides (0, 0).
    fn centring(self) -> &'static [Vector<Rational, 2>];
    /// The crystal system, which gives the symmetry directions of the site symbols.
    fn system(self) -> PlaneCrystalSystem;
    /// The lattice of translations.
    fn translations(self) -> &'static TranslationLattice<2>;
    /// The Wyckoff positions with the orbits of their elements, computed once.
    fn positions(self) -> &'static Positions;
    /// The Wyckoff positions, in ITA's order.
    fn wyckoff_positions(self) -> &'static [AffineWyckoffPosition<2>] {
        &self.positions().positions
    }
}

/// A setting of [`PlaneSetting`] behind a reference, for an analysis that a public trait passes it
/// to without its type.
pub(crate) trait AnySetting: Sync {
    /// [`PlaneSetting::operations`].
    fn any_operations(&self) -> &'static [AffineOp<2>];
    /// [`PlaneSetting::group`].
    fn any_group(&self) -> &'static Group<AffineLaw<2, NonMagnetic>>;
    /// [`PlaneSetting::centring`].
    fn any_centring(&self) -> &'static [Vector<Rational, 2>];
    /// [`PlaneSetting::system`].
    fn any_system(&self) -> PlaneCrystalSystem;
    /// [`PlaneSetting::translations`].
    fn any_translations(&self) -> &'static TranslationLattice<2>;
    /// [`PlaneSetting::positions`].
    fn any_positions(&self) -> &'static Positions;
}

impl<S: PlaneSetting + Sync> AnySetting for S {
    fn any_operations(&self) -> &'static [AffineOp<2>] {
        self.operations()
    }

    fn any_group(&self) -> &'static Group<AffineLaw<2, NonMagnetic>> {
        self.group()
    }

    fn any_centring(&self) -> &'static [Vector<Rational, 2>] {
        self.centring()
    }

    fn any_system(&self) -> PlaneCrystalSystem {
        self.system()
    }

    fn any_translations(&self) -> &'static TranslationLattice<2> {
        self.translations()
    }

    fn any_positions(&self) -> &'static Positions {
        self.positions()
    }
}

impl PlaneSetting for Setting<PlaneGroup> {
    fn operations(self) -> &'static [AffineOp<2>] {
        Setting::<PlaneGroup>::operations(self)
    }

    fn group(self) -> &'static Group<AffineLaw<2, NonMagnetic>> {
        Setting::<PlaneGroup>::group(self)
    }

    fn centring(self) -> &'static [Vector<Rational, 2>] {
        self.key().centring_translations()
    }

    fn system(self) -> PlaneCrystalSystem {
        self.key().crystal_system()
    }

    fn translations(self) -> &'static TranslationLattice<2> {
        static FULL: OnceLock<TranslationLattice<2>> = OnceLock::new();
        FULL.get_or_init(TranslationLattice::full)
    }

    fn positions(self) -> &'static Positions {
        // A plane group has one setting.
        POSITIONS.get(self.key(), |group| {
            positions(group.default_setting(), &first_points(group))
        })
    }
}

impl PlaneSetting for Setting<FriezeGroup> {
    fn operations(self) -> &'static [AffineOp<2>] {
        Setting::<FriezeGroup>::operations(self)
    }

    fn group(self) -> &'static Group<AffineLaw<2, NonMagnetic>> {
        Setting::<FriezeGroup>::group(self)
    }

    fn centring(self) -> &'static [Vector<Rational, 2>] {
        &[]
    }

    fn system(self) -> PlaneCrystalSystem {
        self.key().crystal_system()
    }

    fn translations(self) -> &'static TranslationLattice<2> {
        static ALONG_A: OnceLock<TranslationLattice<2>> = OnceLock::new();
        ALONG_A.get_or_init(FriezeGroup::lattice)
    }

    fn positions(self) -> &'static Positions {
        // A frieze group has one setting; Vol. E's letters and first representatives follow the
        // rules.
        FRIEZE_POSITIONS.get(self.key(), |group| positions(group.default_setting(), &[]))
    }
}

/// One Wyckoff position of a group with a lattice of translations, as ITA prints it under
/// "Positions" (ITA 2016 § 2.1.3.11, p. 162): in the plane those of the plane groups (Chapter 2.2,
/// pp. 176–192) and of the frieze groups (ITC Vol. E Part 2, pp. 32–38). `N` is the dimension.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct AffineWyckoffPosition<const N: usize> {
    letter: char,
    multiplicity: usize,
    site_symmetry: Box<str>,
    coordinates: Box<[Coordinates<N>]>,
    site_symmetry_operations: Box<[usize]>,
}

impl<const N: usize> AffineWyckoffPosition<N> {
    /// ITA's Wyckoff letter.
    #[must_use]
    pub fn letter(&self) -> char {
        self.letter
    }

    /// The number of equivalent points in the conventional cell, the centring included; for a
    /// frieze group per period a.
    #[must_use]
    pub fn multiplicity(&self) -> usize {
        self.multiplicity
    }

    /// The oriented site-symmetry symbol (ITA 2016 § 2.1.3.12, p. 163): the rotation (a dot for
    /// none), then per set of symmetry directions of the lattice one `m` per orbit of its
    /// directions that carries a mirror normal to it, a dot if none does (`2mm.`, `..m`); `1` for
    /// the general position.
    #[must_use]
    pub fn site_symmetry(&self) -> &str {
        &self.site_symmetry
    }

    /// The coordinates of the (0,0)+ set as ITA writes them (`x,x+1/2`, `1/2,0`), the first the
    /// representative: its images under the operations of the (0,0)+ set in their order, each
    /// image once modulo the lattice and the centring, its constant terms in [0, 1) (for a frieze
    /// group that along a; along b as it is).
    #[must_use]
    pub fn coordinates(&self) -> &[Coordinates<N>] {
        &self.coordinates
    }

    /// The 0-based indices into the operations of the group of those that fix the first
    /// coordinates for every value of their parameters, modulo the lattice, ascending.
    #[must_use]
    pub fn site_symmetry_operations(&self) -> &[usize] {
        &self.site_symmetry_operations
    }
}

// Convention data (GUIDE.md §3): where ITA's choice follows no rule.

/// The first representatives of the point positions where ITA prints another point of the orbit
/// than the rule gives. ITA typed its first representatives in by hand (2016 § 2.1.4, p. 173). The
/// orbit of c2mm b, {0,1/2; 1/2,0}, is also that of p2gg b, which ITA prints as 1/2,0, so that no
/// rule on the orbit gives both; c2mm c is printed 1/4,1/4.
const FIRST_POINTS: &[(PlaneGroup, &[&str])] = &[(PlaneGroup::C2mm, &["0,1/2", "1/4,1/4"])];

/// The positions are computed from small exact data.
const DATA: &str =
    "the Wyckoff positions of a group of the plane are computed from small exact data";

/// The Wyckoff positions of a group of the plane with the orbits of their elements.
pub(crate) struct Positions {
    /// In ITA's order: the general position, then the letters downwards.
    positions: Box<[AffineWyckoffPosition<2>]>,
    /// Per position, the rotation points or mirror lines of its orbit modulo the lattice, in the
    /// order of its coordinates and per coordinates with each centring; none for the general
    /// position.
    orbits: Box<[Box<[PlaneElement]>]>,
}

/// The first representatives of a plane group in the convention data.
fn first_points(group: PlaneGroup) -> Vec<&'static str> {
    FIRST_POINTS
        .iter()
        .filter(|(g, _)| *g == group)
        .flat_map(|(_, points)| points.iter().copied())
        .collect()
}

/// The key of a line for the letters and the first representative: the parameter (0 for x, 1 for
/// y), the number of non-zero components of the direction, its largest magnitude, its number of
/// minus signs, and the constant of the line written as ITA writes it.
type LineKey = (usize, usize, i64, usize, Rational);

/// The order of the special positions after the multiplicity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Order {
    /// A point position, by the point of its orbit lowest by x, then y, modulo the lattice.
    Point([Rational; 2]),
    /// A line position, by the least key of its lines.
    Line(LineKey),
}

/// A periodic coordinate in (−1/2, 1/2]; another as it is.
fn centred(x: Rational, periodic: bool) -> Rational {
    if !periodic {
        return x;
    }
    let r = x.fract();
    if r > Rational::new(1, 2).expect(DATA) {
        r.checked_sub(Rational::ONE).expect(DATA)
    } else {
        r
    }
}

/// A line as ITA writes it: the parameter named after the first non-zero component of the direction
/// d (0 for x, 1 for y), and the point of the line where that coordinate is 0, the other modulo the
/// lattice.
fn line_form(
    e: &PlaneElement,
    translations: &TranslationLattice<2>,
) -> (usize, Vector<Rational, 2>) {
    let PlaneElement::Line { normal, constant } = *e else {
        unreachable!("only a line has a form of a line")
    };
    let d = e.direction().expect(DATA);
    if d[0] == 0 {
        // Along b: the normal is (1, 0) and the line x = c.
        (1, Vector::new([constant, Rational::ZERO]))
    } else {
        // n₂ = ±d₁ ≠ 0: the point (0, c/n₂), modulo the lattice a point of a translate.
        let y = constant
            .checked_div(Rational::integer(normal[1]).expect(DATA))
            .expect(DATA);
        (
            0,
            translations
                .reduce(&Vector::new([Rational::ZERO, y]))
                .expect("a reduction modulo a lattice of unit steps stays in range"),
        )
    }
}

fn line_key(e: &PlaneElement, translations: &TranslationLattice<2>) -> LineKey {
    let d = e.direction().expect(DATA);
    let (pivot, point) = line_form(e, translations);
    (
        pivot,
        d.iter().filter(|&&x| x != 0).count(),
        d[0].abs().max(d[1].abs()),
        d.iter().filter(|&&x| x < 0).count(),
        point[1 - pivot],
    )
}

/// The element as coordinates of its parameters: a point constant, a line the point of
/// [`line_form`] plus its parameter times its direction.
fn parametrization(e: &PlaneElement, translations: &TranslationLattice<2>) -> Coordinates<2> {
    match e {
        PlaneElement::Point(p) => Coordinates {
            linear: Matrix::zero(),
            constant: *p,
        },
        PlaneElement::Line { .. } => {
            let d = e.direction().expect(DATA);
            let (pivot, point) = line_form(e, translations);
            let column = |i: usize| {
                if pivot == 0 { [d[i], 0] } else { [0, d[i]] }
            };
            Coordinates {
                linear: Matrix::new([column(0), column(1)]),
                constant: point,
            }
        }
    }
}

/// A special position before its letter: the orbit of its rotation points or mirror lines.
struct Special {
    multiplicity: usize,
    order: Order,
    representative: PlaneElement,
    site: Vec<usize>,
    orbit: Vec<PlaneElement>,
}

/// The operations of a group of the plane split into the (0,0)+ set and the centring shifts: the
/// operations are the (0,0)+ set, then the same with each centring added.
struct Sets {
    ops: &'static [AffineOp<2>],
    shifts: Vec<Vector<Rational, 2>>,
    own: usize,
    translations: &'static TranslationLattice<2>,
}

impl Sets {
    fn new<S: PlaneSetting>(setting: S) -> Self {
        let ops = setting.operations();
        let shifts: Vec<Vector<Rational, 2>> = std::iter::once(Vector::new([Rational::ZERO; 2]))
            .chain(setting.centring().iter().copied())
            .collect();
        Self {
            ops,
            own: ops.len() / shifts.len(),
            shifts,
            translations: setting.translations(),
        }
    }

    /// The images of an element in the order of the coordinates: per operation of the (0,0)+ set,
    /// then with each centring.
    fn orbit(&self, e: &PlaneElement) -> Vec<PlaneElement> {
        let order: Vec<_> = (0..self.own)
            .flat_map(|i| (0..self.shifts.len()).map(move |k| &self.ops[i + k * self.own]))
            .collect();
        let Ok(orbit) = action::images(&order, |op| {
            Ok::<_, Infallible>(e.image(op, self.translations).expect(DATA))
        });
        orbit
    }

    /// The coordinates of a position: the images of the first under the operations of the (0,0)+
    /// set, each once modulo the lattice and the centring.
    fn coordinates(&self, first: Coordinates<2>) -> Vec<Coordinates<2>> {
        let reduce = |x: &Vector<Rational, 2>| {
            self.translations
                .reduce(x)
                .expect("a reduction modulo a lattice of unit steps stays in range")
        };
        let same = |a: &Coordinates<2>, b: &Coordinates<2>| {
            a.linear == b.linear
                && self
                    .shifts
                    .iter()
                    .any(|s| reduce(&a.constant.checked_add(s).expect(DATA)) == b.constant)
        };
        let mut out: Vec<Coordinates<2>> = Vec::new();
        for op in &self.ops[..self.own] {
            let image = Coordinates {
                linear: op.linear_part().checked_mul(&first.linear).expect(DATA),
                constant: reduce(&op.point(&first.constant).expect(DATA)),
            };
            if !out.iter().any(|x| same(x, &image)) {
                out.push(image);
            }
        }
        out
    }

    /// The special position of an orbit, its first representative one of `listed` where the orbit
    /// holds it (marked in `used`), else by the rule.
    fn special(
        &self,
        orbit: Vec<PlaneElement>,
        listed: &[Vector<Rational, 2>],
        used: &mut [bool],
    ) -> Special {
        let first = "an orbit has elements";
        let t = self.translations;
        let (representative, order) = if let PlaneElement::Point(_) = orbit[0] {
            let listed_here = listed.iter().position(|p| {
                orbit
                    .contains(&PlaneElement::Point(t.reduce(p).expect(
                        "a reduction modulo a lattice of unit steps stays in range",
                    )))
            });
            let representative = if let Some(j) = listed_here {
                used[j] = true;
                PlaneElement::Point(listed[j])
            } else {
                *orbit
                    .iter()
                    .min_by_key(|e| {
                        let p = e.point().expect(DATA);
                        (centred(p[1], t.periodic(1)), centred(p[0], t.periodic(0)))
                    })
                    .expect(first)
            };
            let lowest = orbit
                .iter()
                .map(|e| *e.point().expect(DATA).components())
                .min()
                .expect(first);
            (representative, Order::Point(lowest))
        } else {
            let representative = *orbit.iter().min_by_key(|e| line_key(e, t)).expect(first);
            let least = orbit.iter().map(|e| line_key(e, t)).min().expect(first);
            (representative, Order::Line(least))
        };
        let site =
            action::stabiliser(self.ops, |op| representative.is_fixed_by(op, t)).expect(DATA);
        Special {
            multiplicity: self.ops.len() / site.len(),
            order,
            representative,
            site,
            orbit,
        }
    }
}

/// The positions of a group of the plane, with `first_points` as the convention data of its first
/// representatives.
fn positions<S: PlaneSetting>(setting: S, first_points: &[&str]) -> Positions {
    let sets = Sets::new(setting);
    let ops = sets.ops;
    let t = setting.translations();
    let mut orbits: Vec<Vec<PlaneElement>> = Vec::new();
    for e in elements(ops, t).expect(DATA) {
        if !orbits.iter().any(|o| o.contains(&e)) {
            orbits.push(sets.orbit(&e));
        }
    }
    let listed: Vec<Vector<Rational, 2>> = first_points
        .iter()
        .map(|text| text.parse::<Coordinates<2>>().expect(DATA).constant)
        .collect();
    let mut used = vec![false; listed.len()];
    let mut special: Vec<Special> = orbits
        .into_iter()
        .map(|orbit| sets.special(orbit, &listed, &mut used))
        .collect();
    assert!(
        used.iter().all(|&u| u),
        "every first representative of the convention data lies in an orbit of its group"
    );
    special.sort_by_key(|s| (s.multiplicity, s.order));
    let system = setting.system();
    let letter = |i: usize| {
        char::from(b'a' + u8::try_from(i).expect("a group of the plane has few positions"))
    };
    let general = AffineWyckoffPosition {
        letter: letter(special.len()),
        multiplicity: ops.len(),
        site_symmetry: "1".into(),
        coordinates: ops[..sets.own]
            .iter()
            .map(|op| Coordinates {
                linear: *op.linear_part(),
                constant: *op.translation_part(),
            })
            .collect(),
        site_symmetry_operations: Box::new([usize::from(setting.group().identity())]),
    };
    let mut positions = vec![general];
    let mut element_orbits: Vec<Box<[PlaneElement]>> = vec![Box::new([])];
    for (i, s) in special.into_iter().enumerate().rev() {
        let linear: Vec<&Matrix<i64, 2>> = s.site.iter().map(|&j| ops[j].linear_part()).collect();
        positions.push(AffineWyckoffPosition {
            letter: letter(i),
            multiplicity: s.multiplicity,
            site_symmetry: oriented_symbol(
                Symbol::Oriented {
                    rotation_point: true,
                    directions: system.symmetry_directions(),
                },
                &linear.iter().map(|w| *w.rows()).collect::<Vec<_>>(),
            )
            .into(),
            coordinates: sets
                .coordinates(parametrization(&s.representative, t))
                .into(),
            site_symmetry_operations: s.site.into(),
        });
        element_orbits.push(s.orbit.into());
    }
    Positions {
        positions: positions.into(),
        orbits: element_orbits.into(),
    }
}

static POSITIONS: Cache<PlaneGroup, Positions> = Cache::new();
static FRIEZE_POSITIONS: Cache<FriezeGroup, Positions> = Cache::new();

/// The index of the position whose orbit holds a rotation point or mirror line.
pub(crate) fn position_of<S: PlaneSetting>(setting: S, element: &PlaneElement) -> usize {
    setting
        .positions()
        .orbits
        .iter()
        .position(|o| o.contains(element))
        .expect("every rotation point and mirror line lies in a Wyckoff position")
}

impl Setting<PlaneGroup> {
    /// The Wyckoff positions as ITA prints them under "Positions" (ITA 2016 Chapter 2.2,
    /// pp. 176–192): the general position first, then by descending letter, each with its
    /// multiplicity, oriented site-symmetry symbol, the coordinates of the (0,0)+ set and the
    /// operations that fix its first coordinates. Computed from the operations of the group.
    ///
    /// ```
    /// use symcrys_next::plane_groups::PlaneGroup;
    ///
    /// let positions = PlaneGroup::P4gm.default_setting().wyckoff_positions();
    /// let c = &positions[1];
    /// assert_eq!((c.letter(), c.multiplicity(), c.site_symmetry()), ('c', 4, "..m"));
    /// assert_eq!(c.coordinates()[0].to_string(), "x,x+1/2");
    /// ```
    #[must_use]
    pub fn wyckoff_positions(self) -> &'static [AffineWyckoffPosition<2>] {
        &PlaneSetting::positions(self).positions
    }
}

impl Setting<FriezeGroup> {
    /// The Wyckoff positions as ITC Vol. E prints them under "Positions" (Part 2, pp. 32–38): the
    /// general position first, then by descending letter, each with its multiplicity (the points
    /// per period a), oriented site-symmetry symbol (the rotation, then \[10\] and \[01\]), its
    /// coordinates and the operations that fix its first coordinates. Computed from the operations
    /// of the group modulo the lattice ℤa, by the rules of the plane groups.
    ///
    /// ```
    /// use symcrys_next::frieze_groups::FriezeGroup;
    ///
    /// let positions = FriezeGroup::P2mg.default_setting().wyckoff_positions();
    /// let b = &positions[1];
    /// assert_eq!((b.letter(), b.multiplicity(), b.site_symmetry()), ('b', 2, ".m."));
    /// assert_eq!(b.coordinates()[1].to_string(), "3/4,-y");
    /// ```
    #[must_use]
    pub fn wyckoff_positions(self) -> &'static [AffineWyckoffPosition<2>] {
        &PlaneSetting::positions(self).positions
    }
}

#[cfg(test)]
mod tests {
    use super::{FIRST_POINTS, centred, first_points, line_key, positions};
    use crate::analysis::elements::plane::PlaneElement;
    use crate::catalogue::{CatalogueKey, PlaneGroup};
    use crate::group::translations::TranslationLattice;
    use crate::math::Rational;

    #[test]
    fn lines_are_ordered_by_parameter_direction_and_constant() {
        let plane = &TranslationLattice::full();
        let line = |n, c| PlaneElement::line(plane, n, Rational::new(c, 2).unwrap()).unwrap();
        // x,0 · x,1/2 · x,x · x,-x · 0,y: the parameter, then fewer non-zero components, then
        // fewer minus signs, then the constant.
        let ordered = [
            line([0, 1], 0),
            line([0, 1], 1),
            line([1, -1], 0),
            line([1, 1], 0),
            line([1, 0], 0),
        ];
        for pair in ordered.windows(2) {
            assert!(
                line_key(&pair[0], plane) < line_key(&pair[1], plane),
                "{pair:?}"
            );
        }
        // x,2x has a larger component than x,x.
        assert!(line_key(&line([1, -1], 0), plane) < line_key(&line([2, -1], 0), plane));
    }

    #[test]
    fn a_periodic_coordinate_is_centred_and_another_kept() {
        let r = |n, d| Rational::new(n, d).unwrap();
        assert_eq!(centred(r(3, 4), true), r(-1, 4));
        assert_eq!(centred(r(-1, 2), true), r(1, 2));
        assert_eq!(centred(r(3, 4), false), r(3, 4));
        assert_eq!(centred(r(-7, 2), false), r(-7, 2));
    }

    #[test]
    fn without_the_convention_data_c2mm_prints_other_first_points() {
        for &(group, points) in FIRST_POINTS {
            let setting = group.default_setting();
            let with = positions(setting, &first_points(group));
            let without = positions(setting, &[]);
            for point in points {
                let first = |p: &super::Positions| {
                    p.positions
                        .iter()
                        .any(|x| x.coordinates()[0].to_string() == *point)
                };
                assert!(first(&with), "{group:?} {point}");
                assert!(!first(&without), "{group:?} {point}");
            }
        }
    }

    #[test]
    fn every_position_lists_its_multiplicity_of_points_with_the_centring() {
        for &group in PlaneGroup::ALL {
            let setting = group.default_setting();
            let centrings = 1 + group.centring_translations().len();
            let order = setting.operations().len();
            for p in setting.wyckoff_positions() {
                assert_eq!(
                    p.coordinates().len() * centrings,
                    p.multiplicity(),
                    "{group:?}"
                );
                assert_eq!(p.multiplicity() * p.site_symmetry_operations().len(), order);
            }
        }
    }
}
