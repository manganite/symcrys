//! The Wyckoff positions of the plane groups (ITA 2016 Chapter 2.2, pp. 176–192, the block
//! "Positions"), computed from the operations of the group, and the position on which a point
//! lies.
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
//! centring (ITA 2016 § 2.1.3.11 (iv), p. 162). symcrys `docs/conventions.md`, "Plane groups".

use crate::analysis::elements::plane::{PlaneElement, elements, oriented_symbol};
use crate::catalogue::{Cache, PlaneGroup, Setting};
use crate::lattice::Coordinates;
use crate::math::{Matrix, Rational, Vector};
use crate::op::AffineOp;
use crate::tolerances::{Points, Tolerance};

/// One Wyckoff position of a group with a lattice of translations, as ITA prints it under
/// "Positions" (ITA 2016 § 2.1.3.11, p. 162): in the plane those of the plane groups (Chapter 2.2,
/// pp. 176–192). `N` is the dimension.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct AffineWyckoffPosition<const N: usize = 3> {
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

    /// The number of equivalent points in the conventional cell, the centring included.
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
    /// image once modulo the lattice and the centring, its constant terms in [0, 1).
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
const DATA: &str = "the Wyckoff positions of a plane group are computed from small exact data";

/// The Wyckoff positions of a plane group with the orbits of their elements.
struct Positions {
    /// In ITA's order: the general position, then the letters downwards.
    positions: Box<[AffineWyckoffPosition<2>]>,
    /// Per position, the rotation points or mirror lines of its orbit modulo ℤ², in the order of
    /// its coordinates and per coordinates with each centring; none for the general position.
    orbits: Box<[Box<[PlaneElement]>]>,
}

/// The key of a line for the letters and the first representative: the parameter (0 for x, 1 for
/// y), the number of non-zero components of the direction, its largest magnitude, its number of
/// minus signs, and the constant of the line written as ITA writes it.
type LineKey = (usize, usize, i64, usize, Rational);

/// The order of the special positions after the multiplicity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Order {
    /// A point position, by the point of its orbit lowest by x, then y, in [0, 1).
    Point([Rational; 2]),
    /// A line position, by the least key of its lines.
    Line(LineKey),
}

/// A coordinate in (−1/2, 1/2].
fn centred(x: Rational) -> Rational {
    let r = x.fract();
    if r > Rational::new(1, 2).expect(DATA) {
        r.checked_sub(Rational::ONE).expect(DATA)
    } else {
        r
    }
}

/// A line as ITA writes it: the parameter named after the first non-zero component of the direction
/// d (0 for x, 1 for y), and the point of the line where that coordinate is 0, the other in [0, 1).
fn line_form(e: &PlaneElement) -> (usize, Vector<Rational, 2>) {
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
        (0, Vector::new([Rational::ZERO, y.fract()]))
    }
}

fn line_key(e: &PlaneElement) -> LineKey {
    let d = e.direction().expect(DATA);
    let (pivot, point) = line_form(e);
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
fn parametrization(e: &PlaneElement) -> Coordinates<2> {
    match e {
        PlaneElement::Point(p) => Coordinates {
            linear: Matrix::zero(),
            constant: *p,
        },
        PlaneElement::Line { .. } => {
            let d = e.direction().expect(DATA);
            let (pivot, point) = line_form(e);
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

/// The operations of a plane group split into the (0,0)+ set and the centring shifts: the
/// operations are the (0,0)+ set, then the same with each centring added.
struct Sets {
    ops: &'static [AffineOp<2>],
    shifts: Vec<Vector<Rational, 2>>,
    own: usize,
}

impl Sets {
    fn new(setting: Setting<PlaneGroup>) -> Self {
        let ops = setting.operations();
        let shifts: Vec<Vector<Rational, 2>> = std::iter::once(Vector::new([Rational::ZERO; 2]))
            .chain(setting.key().centring_translations().iter().copied())
            .collect();
        Self {
            ops,
            own: ops.len() / shifts.len(),
            shifts,
        }
    }

    /// The images of an element in the order of the coordinates: per operation of the (0,0)+ set,
    /// then with each centring.
    fn orbit(&self, e: &PlaneElement) -> Vec<PlaneElement> {
        let mut orbit: Vec<PlaneElement> = Vec::new();
        for i in 0..self.own {
            for k in 0..self.shifts.len() {
                let image = e.image(&self.ops[i + k * self.own]).expect(DATA);
                if !orbit.contains(&image) {
                    orbit.push(image);
                }
            }
        }
        orbit
    }

    /// The coordinates of a position: the images of the first under the operations of the (0,0)+
    /// set, each once modulo the lattice and the centring.
    fn coordinates(&self, first: Coordinates<2>) -> Vec<Coordinates<2>> {
        let same = |a: &Coordinates<2>, b: &Coordinates<2>| {
            a.linear == b.linear
                && self
                    .shifts
                    .iter()
                    .any(|s| a.constant.checked_add(s).expect(DATA).fract() == b.constant)
        };
        let mut out: Vec<Coordinates<2>> = Vec::new();
        for op in &self.ops[..self.own] {
            let image = Coordinates {
                linear: op.linear_part().checked_mul(&first.linear).expect(DATA),
                constant: op.point(&first.constant).expect(DATA).fract(),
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
        let (representative, order) = if let PlaneElement::Point(_) = orbit[0] {
            let listed_here = listed
                .iter()
                .position(|p| orbit.contains(&PlaneElement::Point(p.fract())));
            let representative = if let Some(j) = listed_here {
                used[j] = true;
                PlaneElement::Point(listed[j])
            } else {
                *orbit
                    .iter()
                    .min_by_key(|e| {
                        let p = e.point().expect(DATA);
                        (centred(p[1]), centred(p[0]))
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
            let representative = *orbit.iter().min_by_key(|e| line_key(e)).expect(first);
            let least = orbit.iter().map(line_key).min().expect(first);
            (representative, Order::Line(least))
        };
        let site: Vec<usize> = (0..self.ops.len())
            .filter(|&i| representative.is_fixed_by(&self.ops[i]).expect(DATA))
            .collect();
        Special {
            multiplicity: self.ops.len() / site.len(),
            order,
            representative,
            site,
            orbit,
        }
    }
}

/// The positions of a plane group, with `first_points` as the convention data of the first
/// representatives.
fn positions(setting: Setting<PlaneGroup>, first_points: &[(PlaneGroup, &[&str])]) -> Positions {
    let group = setting.key();
    let sets = Sets::new(setting);
    let ops = sets.ops;
    let mut orbits: Vec<Vec<PlaneElement>> = Vec::new();
    for e in elements(ops).expect(DATA) {
        if !orbits.iter().any(|o| o.contains(&e)) {
            orbits.push(sets.orbit(&e));
        }
    }
    let listed: Vec<Vector<Rational, 2>> = first_points
        .iter()
        .filter(|(g, _)| *g == group)
        .flat_map(|(_, points)| points.iter())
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
    let system = group.crystal_system();
    let letter =
        |i: usize| char::from(b'a' + u8::try_from(i).expect("a plane group has few positions"));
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
            site_symmetry: oriented_symbol(system, &linear).into(),
            coordinates: sets.coordinates(parametrization(&s.representative)).into(),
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

fn data(setting: Setting<PlaneGroup>) -> &'static Positions {
    // A plane group has one setting.
    POSITIONS.get(setting.key(), |group| {
        positions(group.default_setting(), FIRST_POINTS)
    })
}

/// The index of the position whose orbit holds a rotation point or mirror line.
pub(crate) fn position_of(setting: Setting<PlaneGroup>, element: &PlaneElement) -> usize {
    data(setting)
        .orbits
        .iter()
        .position(|o| o.contains(element))
        .expect("every rotation point and mirror line lies in a Wyckoff position")
}

/// Where a point lies within a tolerance: the index of its position, the element of the position
/// it was set onto (none for the general position) and the point set onto it.
pub(crate) struct Placed {
    pub(crate) position: usize,
    pub(crate) element: Option<PlaneElement>,
    pub(crate) point: Vector<f64, 2>,
}

/// The position a point of [0, 1)² lies on within the tolerance: the most special one (the
/// smallest multiplicity) whose points lie within the tolerance, per coordinate modulo the lattice,
/// and of those of equal multiplicity the nearest, the first in ITA's order where equally near; the
/// general position always holds the point. The point is set onto the element by one projection
/// ([`onto`]).
pub(crate) fn place(
    setting: Setting<PlaneGroup>,
    p: Vector<f64, 2>,
    tolerance: Tolerance<Points>,
) -> Placed {
    let data = data(setting);
    let mut best: Option<(usize, f64, Placed)> = None;
    for (index, (position, orbit)) in data.positions.iter().zip(&data.orbits).enumerate() {
        let mut near = (if orbit.is_empty() { 0.0 } else { f64::INFINITY }, None, p);
        for e in orbit {
            let (distance, on) = onto(e, p);
            if distance < near.0 {
                near = (distance, Some(*e), on);
            }
        }
        let (distance, element, point) = near;
        if distance >= tolerance.value() {
            continue;
        }
        let better = best.as_ref().is_none_or(|(m, d, _)| {
            position.multiplicity < *m || (position.multiplicity == *m && distance < *d)
        });
        if better {
            best = Some((
                position.multiplicity,
                distance,
                Placed {
                    position: index,
                    element,
                    point,
                },
            ));
        }
    }
    best.expect("the general position holds every point").2
}

/// The distance of a point to the nearest lattice translate of an element, per coordinate, and the
/// point set onto it: onto a rotation point its coordinates, the nearest doubles of their
/// fractions; onto a line parallel to an axis its fixed coordinate, the nearest double of its
/// fraction, the other coordinate kept; onto another line both coordinates moved by the same
/// amount s, the distance |s| = |n·p − c − m|/‖n‖₁ to the line n·x = c + m nearest to p.
fn onto(e: &PlaneElement, p: Vector<f64, 2>) -> (f64, Vector<f64, 2>) {
    match *e {
        PlaneElement::Point(x) => {
            let on = x.map(Rational::to_f64);
            let distance = (0..2)
                .map(|k| {
                    let d = p[k] - on[k];
                    (d - d.round()).abs()
                })
                .fold(0.0, f64::max);
            (distance, on)
        }
        PlaneElement::Line { normal, constant } => {
            let n = normal.map(|x| f64::from(i32::try_from(x).expect(DATA)));
            let np = n[0] * p[0] + n[1] * p[1];
            // |n·p| ≤ ‖n‖₁ for p in [0, 1)², so m is small.
            #[allow(clippy::cast_possible_truncation)]
            let m = (np - constant.to_f64()).round() as i64;
            let target = constant
                .checked_add(Rational::integer(m).expect(DATA))
                .expect(DATA);
            let s = (np - target.to_f64()) / (n[0].abs() + n[1].abs());
            let on = if normal[1] == 0 {
                Vector::new([target.fract().to_f64(), p[1]])
            } else if normal[0] == 0 {
                Vector::new([p[0], target.fract().to_f64()])
            } else {
                Vector::new([p[0] - s * n[0].signum(), p[1] - s * n[1].signum()])
            };
            (s.abs(), on)
        }
    }
}

impl Setting<PlaneGroup> {
    /// The Wyckoff positions as ITA prints them under "Positions" (ITA 2016 Chapter 2.2,
    /// pp. 176–192): the general position first, then by descending letter, each with its
    /// multiplicity, oriented site-symmetry symbol, the coordinates of the (0,0)+ set and the
    /// operations that fix its first coordinates. Computed from the operations of the group.
    ///
    /// ```
    /// use symcrys_next::catalogue::PlaneGroup;
    ///
    /// let positions = PlaneGroup::P4gm.default_setting().wyckoff_positions();
    /// let c = &positions[1];
    /// assert_eq!((c.letter(), c.multiplicity(), c.site_symmetry()), ('c', 4, "..m"));
    /// assert_eq!(c.coordinates()[0].to_string(), "x,x+1/2");
    /// ```
    #[must_use]
    pub fn wyckoff_positions(self) -> &'static [AffineWyckoffPosition<2>] {
        &data(self).positions
    }
}

#[cfg(test)]
mod tests {
    use super::{FIRST_POINTS, line_key, positions};
    use crate::analysis::elements::plane::PlaneElement;
    use crate::catalogue::{CatalogueKey, PlaneGroup};
    use crate::math::Rational;

    #[test]
    fn lines_are_ordered_by_parameter_direction_and_constant() {
        let line = |n, c| PlaneElement::line(n, Rational::new(c, 2).unwrap()).unwrap();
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
            assert!(line_key(&pair[0]) < line_key(&pair[1]), "{pair:?}");
        }
        // x,2x has a larger component than x,x.
        assert!(line_key(&line([1, -1], 0)) < line_key(&line([2, -1], 0)));
    }

    #[test]
    fn without_the_convention_data_c2mm_prints_other_first_points() {
        for &(group, points) in FIRST_POINTS {
            let setting = group.default_setting();
            let with = positions(setting, FIRST_POINTS);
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
