//! The Wyckoff positions of points, in every dimension and for every rank of the lattice of
//! translations, the point groups (r = 0) included (ITA 2016 § 1.4.4, pp. 62–64, the block
//! "Positions" of the tables, § 2.1.3.11, p. 162; for the point groups § 3.2.1.2.2, p. 722, and
//! Tables 3.2.3.1 and 3.2.3.2): computed from the operations of the group modulo its lattice and
//! its centring, a point operation moving x to W·x, an affine one to W·x + w.
//!
//! The special positions are the orbits of the fixed sets of the site-symmetry groups: the flats F
//! with F = Fix(Stab F) modulo the lattice, found by intersecting, from the whole space on, a flat
//! with the points fixed by an operation ([`FixedSet::fixed_by`]), so that the points of two or
//! more elements (a centre on a mirror plane, the point where axes meet) are found as well. The
//! multiplicity is the order of the group over that of the site symmetry, the operations that fix
//! the flat pointwise. For a point group the fixed sets are subspaces through the origin.
//!
//! The letters run by increasing multiplicity (ITA 2016 § 1.4.4.2, p. 63), then by increasing
//! dimension, then by the order key below; ITA states no rule beyond the multiplicity (§ 2.1.4,
//! p. 173), and a family whose letters this rule does not give brings their order as convention
//! data. The origin of a point group, where it is a position of its own (the fixed set of the whole
//! group, Fix(G) = {0}), has the letter o and comes last, as ITA 2016 Tables 3.2.3.1 and 3.2.3.2
//! print it. The key of a point position is the point of its orbit lowest compared from the first
//! coordinate; that of a flat position the least key of its flats: its pivots (the coordinates its
//! parameters are named after), the number of non-zero components of its directions, their largest
//! magnitude, their number of minus signs, and the constants of its coordinates as written below.
//! The first representative of a point position is the point of its orbit lowest compared from the
//! last coordinate, its periodic coordinates taken in (−1/2, 1/2]; that of a flat position the flat
//! of the least key; where ITA prints another element of the orbit, the family gives it as
//! convention data.
//!
//! A flat is written with each parameter named after its pivot coordinate, the constant 0 there;
//! its other constants in [0, 1) in the periodic coordinates, as they are in the others. The
//! coordinates of a position are the images of the first under the operations of the (0,…,0)+ set
//! in their order, an image left out that repeats one before it modulo the lattice and the centring
//! (ITA 2016 § 2.1.3.11 (iv), p. 162). `docs/process/conventions.md`, "Wyckoff positions".

use crate::analysis::elements::fixed::{FixedSet, directions, flat, special_orbits};
use crate::basis::Coordinates;
use crate::group::translations::TranslationLattice;
use crate::group::{Group, Law, action};
use crate::math::exact;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{NonMagnetic, SymOp, TranslationPart};

mod magnetic;
pub(crate) mod point;
pub(crate) mod subspaces;
mod symbol;

pub(crate) use point::{Family, Frame, PointConventions, positions_of};

pub use magnetic::MagneticWyckoffPosition;
pub(crate) use magnetic::magnetic_positions;
pub(crate) use symbol::{SetOrder, Symbol, oriented_symbol};

/// A Wyckoff position of a group in a setting: its letter, its multiplicity, its site symmetry and
/// the coordinates of its points.
///
/// Given by [`Setting::wyckoff_positions`](crate::Setting::wyckoff_positions), all of a group, and
/// [`Setting::wyckoff_position`](crate::Setting::wyckoff_position), that of a point.
///
/// # Printed source
///
/// ITA 2016 Tables 3.2.3.1 and 3.2.3.2 (pp. 742–769) for the point groups and
/// Chapter 2.2 (pp. 176–192) for the plane groups, ITC Vol. E (2010) Part 2 (pp. 32–38) for the
/// frieze groups. The settings with unique axis a, `2mm` and `m2m` of `mm2` and `11m` of the plane
/// point group `m` stand in no table.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct WyckoffPosition<const N: usize> {
    letter: char,
    multiplicity: usize,
    site_symmetry_symbol: Box<str>,
    coordinates: Box<[Coordinates<N>]>,
    site_symmetry_operations: Box<[usize]>,
    /// The fixed sets of its orbit modulo the lattice, each with each centring, in no order of
    /// its coordinates; none for the general position.
    #[cfg_attr(feature = "serde", serde(skip))]
    orbit: Box<[FixedSet<N>]>,
    /// For each coordinate, the index of the operation of the (0,…,0)+ set whose image of the
    /// first coordinates it is.
    #[cfg_attr(feature = "serde", serde(skip))]
    carriers: Box<[usize]>,
}

impl<const N: usize> WyckoffPosition<N> {
    /// The Wyckoff letter: `a`, `b` and so on, from the most special position to the general one;
    /// `o` for the origin of a point group where it is a position of its own.
    #[must_use]
    pub fn letter(&self) -> char {
        self.letter
    }

    /// The multiplicity: the number of equivalent points, in a group with translations those in the
    /// conventional cell, in a frieze group those in one period a.
    #[must_use]
    pub fn multiplicity(&self) -> usize {
        self.multiplicity
    }

    /// The site symmetry as an oriented symbol, such as `..m`, `2.mm` or `4mm`; `1` for the general
    /// position.
    ///
    /// It has an entry for each set of symmetry directions, in the order of the Hermann–Mauguin
    /// symbol of the group, and in the plane one for the rotation point before them: the symmetry
    /// elements through the point along the directions of the set, or a dot where there are none.
    /// In a monoclinic group, whose symmetry has one direction, it is written without dots (`2`,
    /// `m`).
    // ITA 2016 § 2.1.3.12 (p. 163). An `n/m` is written `m` where the elements the symbol names
    // generate the site-symmetry group and the family's short symbols write it so (`m.mm`), and the
    // entries within a set follow the directions for a point group (`m.m2`) and the order of a
    // point-group symbol for a group with translations (`m.2m`): `docs/process/conventions.md`,
    // "Wyckoff positions".
    #[must_use]
    pub fn site_symmetry_symbol(&self) -> &str {
        &self.site_symmetry_symbol
    }

    /// The coordinates of the points, such as `x,x+1/2` and `-x,-x+1/2`: those of the first point,
    /// then its images under the operations, in their order.
    ///
    /// In a centred group they are given without the centring: together with their translates by
    /// the centring they are all the points.
    // Each image once modulo the lattice and the centring, the constants in [0, 1) in the
    // coordinates along the lattice (`docs/process/conventions.md`, "Wyckoff positions").
    #[must_use]
    pub fn coordinates(&self) -> &[Coordinates<N>] {
        &self.coordinates
    }

    /// The operations of the site symmetry of the first coordinates: their indices in
    /// [`Setting::operations`](crate::Setting::operations), counted from 0 and ascending.
    ///
    /// They leave a point with these coordinates unchanged for every value of the parameters, in a
    /// group with translations up to a lattice translation.
    #[must_use]
    pub fn site_symmetry_operations(&self) -> &[usize] {
        &self.site_symmetry_operations
    }

    /// The fixed sets of the orbit modulo the lattice, each with each centring, in no order of the
    /// coordinates; none for the general position.
    pub(crate) fn orbit(&self) -> &[FixedSet<N>] {
        &self.orbit
    }

    /// For each coordinate, in their order, the index of the operation of the (0,…,0)+ set that
    /// carries the first coordinates onto it: W·L = L′ and W·c + w = c′ modulo the lattice.
    pub(crate) fn carriers(&self) -> &[usize] {
        &self.carriers
    }
}

/// The order of the letters among special positions of equal multiplicity and dimension, where a
/// family does not follow the order key of the rule.
#[derive(Debug, Clone)]
pub(crate) enum Letters<const N: usize> {
    /// By the order key of the rule.
    Rule,
    /// By the oriented site-symmetry symbols in letter order (convention data): positions of
    /// equal multiplicity and dimension are listed all or none, those of none by the order key.
    Symbols(Vec<&'static str>),
    /// By fixed sets in letter order, the position whose orbit holds the earliest first: for a
    /// setting carried from another by a change of basis, the first representatives of that
    /// setting carried into its frame, so that each position keeps its letter.
    Sets(Vec<FixedSet<N>>),
}

/// What a family decides of the Wyckoff positions of a setting: how its site symmetry is written,
/// the order of its letters, and the first representatives where ITA prints another element of the
/// orbit than the rule gives (convention data, GUIDE.md §3), as coordinates (`0,1/2`, `x,-x,0`).
#[derive(Debug, Clone)]
pub struct Conventions<const N: usize> {
    pub(crate) symbol: Symbol<N>,
    pub(crate) letters: Letters<N>,
    pub(crate) first: Vec<&'static str>,
}

/// The positions are computed from small exact data.
const DATA: &str =
    "the Wyckoff positions of a group of the catalogue are computed from small exact data";

/// The flat that coordinates of a position write, modulo the lattice.
pub(crate) fn fixed_set<const N: usize>(
    coordinates: &Coordinates<N>,
    lattice: &TranslationLattice<N>,
) -> FixedSet<N> {
    let point = exact::components(coordinates.constant.components());
    FixedSet::new(
        &flat(
            &point,
            &directions(coordinates),
            "the coordinates of a position",
        )
        .expect(DATA),
        lattice,
    )
    .expect(DATA)
}

/// The index of the position whose orbit holds a fixed set.
///
/// # Panics
///
/// Where no orbit holds it: a set fixed by no site-symmetry group, a fault of the caller in the
/// crate.
pub(crate) fn position_of<const N: usize>(
    positions: &[WyckoffPosition<N>],
    element: &FixedSet<N>,
) -> usize {
    positions
        .iter()
        .position(|p| p.orbit.contains(element))
        .expect("the fixed set of a site-symmetry group lies in a Wyckoff position")
}

/// The fixed sets of the site-symmetry groups other than the identity, modulo the lattice: per
/// special position the sets of its orbit, each with the index of the position and the order of its
/// site-symmetry group.
pub(crate) fn fixed_sets<const N: usize>(
    positions: &[WyckoffPosition<N>],
) -> impl Iterator<Item = (usize, &FixedSet<N>, usize)> {
    positions.iter().enumerate().flat_map(|(i, position)| {
        let order = position.site_symmetry_operations.len();
        position.orbit.iter().map(move |e| (i, e, order))
    })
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

/// A flat as ITA writes it: its directions in the columns of their pivots, the constant 0 at
/// each pivot and in [0, 1) in the other periodic coordinates.
fn written<const N: usize>(e: &FixedSet<N>, lattice: &TranslationLattice<N>) -> Coordinates<N> {
    let location = e.location();
    let mut q = location.constant;
    // The directions are in reduced echelon form, so that each pivot is set to 0 by its own
    // direction alone; in the order of the pivots each keeps those before.
    for (p, d) in pivots(e).into_iter().zip(e.directions()) {
        let factor = q[p]
            .checked_div(Rational::try_from(d[p]).expect(DATA))
            .expect(DATA);
        let step: Vector<Rational, N> = Vector::new(std::array::from_fn(|i| {
            Rational::try_from(d[i])
                .and_then(|x| x.checked_mul(factor))
                .expect(DATA)
        }));
        q = q.checked_sub(&step).expect(DATA);
    }
    Coordinates {
        linear: location.linear,
        constant: lattice
            .reduce(&q)
            .expect("a reduction modulo a lattice of unit steps stays in range"),
    }
}

/// The pivots of the directions of a flat: the column of each, its first non-zero component.
fn pivots<const N: usize>(e: &FixedSet<N>) -> Vec<usize> {
    e.directions()
        .iter()
        .map(|d| {
            d.iter()
                .position(|&x| x != 0)
                .expect("a direction is not zero")
        })
        .collect()
}

/// The key of a flat for the letters and the first representative: its pivots, the number of
/// non-zero components of its directions, their largest magnitude, their number of minus signs,
/// and the constants of [`written`] at the coordinates that are no pivot.
type FlatKey = (Vec<usize>, usize, i64, usize, Vec<Rational>);

fn flat_key<const N: usize>(e: &FixedSet<N>, lattice: &TranslationLattice<N>) -> FlatKey {
    let along = e.directions();
    let components = along.iter().flatten();
    let pivots = pivots(e);
    let constant = written(e, lattice).constant;
    (
        pivots.clone(),
        components.clone().filter(|&&x| x != 0).count(),
        components.clone().map(|x| x.abs()).max().unwrap_or(0),
        components.filter(|&&x| x < 0).count(),
        (0..N)
            .filter(|j| !pivots.contains(j))
            .map(|j| constant[j])
            .collect(),
    )
}

/// The order of the special positions after the multiplicity and the dimension.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Order {
    /// A point position, by the point of its orbit lowest compared from the first coordinate,
    /// modulo the lattice.
    Point(Vec<Rational>),
    /// A flat position, by the least key of its flats.
    Flat(FlatKey),
}

/// A special position before its letter: the orbit of its fixed sets.
struct Special<const N: usize> {
    multiplicity: usize,
    dimension: usize,
    order: Order,
    representative: FixedSet<N>,
    site: Vec<usize>,
    symbol: String,
    orbit: Vec<FixedSet<N>>,
}

/// The operations of a setting split into the (0,…,0)+ set and the centring shifts: the operations
/// are the (0,…,0)+ set, then the same with each centring added.
struct Sets<'a, const N: usize, W, L: Law> {
    group: &'a Group<L>,
    ops: &'a [SymOp<N, NonMagnetic, W>],
    shifts: Vec<Vector<Rational, N>>,
    own: usize,
    lattice: &'a TranslationLattice<N>,
}

impl<const N: usize, W: TranslationPart<N>, L: Law<Element = SymOp<N, NonMagnetic, W>>>
    Sets<'_, N, W, L>
{
    /// The orbits of the fixed sets of the site-symmetry groups other than the identity
    /// ([`special_orbits`]), each in the order of the coordinates: its images per operation of the
    /// (0,…,0)+ set, then with each centring.
    fn special_orbits(&self) -> Vec<Vec<FixedSet<N>>> {
        let order: Vec<usize> = (0..self.own)
            .flat_map(|i| (0..self.shifts.len()).map(move |k| i + k * self.own))
            .collect();
        special_orbits(self.group, self.lattice, &order).expect(DATA)
    }

    /// The coordinates of a position: the images of the first under the operations of the
    /// (0,…,0)+ set, each once modulo the lattice and the centring, each with the index of the
    /// operation whose image it is.
    fn coordinates(&self, first: Coordinates<N>) -> (Vec<Coordinates<N>>, Vec<usize>) {
        let reduce = |x: &Vector<Rational, N>| {
            self.lattice
                .reduce(x)
                .expect("a reduction modulo a lattice of unit steps stays in range")
        };
        let same = |a: &Coordinates<N>, b: &Coordinates<N>| {
            a.linear == b.linear
                && self
                    .shifts
                    .iter()
                    .any(|s| reduce(&a.constant.checked_add(s).expect(DATA)) == b.constant)
        };
        let mut out: Vec<Coordinates<N>> = Vec::new();
        let mut carriers = Vec::new();
        for (i, op) in self.ops[..self.own].iter().enumerate() {
            let image = Coordinates {
                linear: op.linear_part().checked_mul(&first.linear).expect(DATA),
                constant: reduce(&op.point(first.constant).expect(DATA)),
            };
            if !out.iter().any(|x| same(x, &image)) {
                out.push(image);
                carriers.push(i);
            }
        }
        (out, carriers)
    }

    /// The special position of an orbit, its first representative one of `listed` where the orbit
    /// holds it (marked in `used`), else by the rule.
    fn special(
        &self,
        orbit: Vec<FixedSet<N>>,
        listed: &[FixedSet<N>],
        used: &mut [bool],
        symbol: Symbol<N>,
    ) -> Special<N> {
        let first = "an orbit has elements";
        let lattice = self.lattice;
        let dimension = orbit[0].dimension();
        let listed_here = listed.iter().position(|e| orbit.contains(e));
        let (by_rule, order) = if dimension == 0 {
            let representative = *orbit
                .iter()
                .min_by_key(|e| {
                    let p = e.constant();
                    (0..N)
                        .rev()
                        .map(|j| centred(p[j], lattice.periodic(j)))
                        .collect::<Vec<_>>()
                })
                .expect(first);
            let lowest = orbit
                .iter()
                .map(|e| e.constant().components().to_vec())
                .min()
                .expect(first);
            (representative, Order::Point(lowest))
        } else {
            let representative = *orbit
                .iter()
                .min_by_key(|e| flat_key(e, lattice))
                .expect(first);
            (
                representative,
                Order::Flat(flat_key(&representative, lattice)),
            )
        };
        let representative = listed_here.map_or(by_rule, |j| {
            used[j] = true;
            listed[j]
        });
        let site =
            action::stabiliser(self.ops, |op| representative.is_fixed_by(op, lattice)).expect(DATA);
        let linear: Vec<[[i64; N]; N]> = site
            .iter()
            .map(|&j| *self.ops[j].linear_part().rows())
            .collect();
        Special {
            multiplicity: self.ops.len() / site.len(),
            dimension,
            order,
            representative,
            symbol: oriented_symbol(symbol, &linear),
            site,
            orbit,
        }
    }
}

/// The place of a special position among those of equal multiplicity and dimension by the
/// letters of the conventions, before the order key: none where they leave it to the key.
fn place<const N: usize>(letters: &Letters<N>, s: &Special<N>) -> Option<usize> {
    match letters {
        Letters::Rule => None,
        Letters::Symbols(symbols) => symbols.iter().position(|x| *x == s.symbol),
        Letters::Sets(sets) => sets.iter().position(|e| s.orbit.contains(e)),
    }
}

/// The Wyckoff positions of a setting, in ITA's order: the general position, then the letters
/// downwards, the origin of a point group last where it is a position of its own. From its group,
/// whose elements are its operations (the (0,…,0)+ set, then its copies shifted by each centring
/// translation), its centring translations, its lattice (of rank 0 for a point group) and the
/// conventions of its family.
///
/// # Panics
///
/// Where a first representative of the conventions lies in no orbit, or their letters list some
/// but not all of the positions of equal multiplicity and dimension, a fault of the crate's data.
pub(crate) fn positions<
    const N: usize,
    W: TranslationPart<N>,
    L: Law<Element = SymOp<N, NonMagnetic, W>>,
>(
    group: &Group<L>,
    centring: &[Vector<Rational, N>],
    lattice: &TranslationLattice<N>,
    conventions: &Conventions<N>,
) -> Box<[WyckoffPosition<N>]> {
    let ops = group.elements();
    let shifts: Vec<Vector<Rational, N>> = std::iter::once(Vector::zero())
        .chain(centring.iter().copied())
        .collect();
    let sets = Sets {
        group,
        ops,
        own: ops.len() / shifts.len(),
        shifts,
        lattice,
    };
    let listed: Vec<FixedSet<N>> = conventions
        .first
        .iter()
        .map(|text| fixed_set(&text.parse().expect(DATA), lattice))
        .collect();
    let mut used = vec![false; listed.len()];
    let mut special: Vec<Special<N>> = sets
        .special_orbits()
        .into_iter()
        .map(|orbit| sets.special(orbit, &listed, &mut used, conventions.symbol))
        .collect();
    assert!(
        used.iter().all(|&u| u),
        "every first representative of the convention data lies in an orbit of its group"
    );
    // The origin of a point group, the fixed set of the whole group where that is a point.
    let origin = if lattice.rank() == 0 {
        special
            .iter()
            .position(|s| s.dimension == 0)
            .map(|i| special.remove(i))
    } else {
        None
    };
    if let Letters::Symbols(_) = conventions.letters {
        for s in &special {
            let tied = special
                .iter()
                .filter(|t| (t.multiplicity, t.dimension) == (s.multiplicity, s.dimension));
            let listed = tied
                .clone()
                .filter(|t| place(&conventions.letters, t).is_some());
            assert!(
                listed.count() % tied.count() == 0,
                "the letters of positions of equal multiplicity and dimension are listed all or none"
            );
        }
    }
    special.sort_by(|a, b| {
        let key = |s: &Special<N>| (s.multiplicity, s.dimension, place(&conventions.letters, s));
        key(a).cmp(&key(b)).then_with(|| a.order.cmp(&b.order))
    });
    // a to z, then α for the 27th position of Pmmm (ITA 2006, No. 47, p. 263).
    let letter = |i: usize| match u8::try_from(i) {
        Ok(i @ 0..26) => char::from(b'a' + i),
        Ok(26) => 'α',
        _ => panic!("a group of the catalogue has at most 27 Wyckoff positions"),
    };
    let identity = ops
        .iter()
        .position(|op| *op.linear_part() == Matrix::identity() && op.translation_vector().is_zero())
        .expect("a group holds the identity");
    // The coordinates of the general position are the operations of the (0,…,0)+ set, each the
    // image of the first, x, under itself.
    assert_eq!(
        identity, 0,
        "the operations of a group of the catalogue begin with the identity"
    );
    let general = WyckoffPosition {
        letter: letter(special.len()),
        multiplicity: ops.len(),
        site_symmetry_symbol: "1".into(),
        coordinates: ops[..sets.own]
            .iter()
            .map(|op| Coordinates {
                linear: *op.linear_part(),
                constant: op.translation_vector(),
            })
            .collect(),
        site_symmetry_operations: Box::new([identity]),
        orbit: Box::new([]),
        carriers: (0..sets.own).collect(),
    };
    let position = |letter: char, s: Special<N>| {
        let (coordinates, carriers) = sets.coordinates(written(&s.representative, lattice));
        WyckoffPosition {
            letter,
            multiplicity: s.multiplicity,
            site_symmetry_symbol: s.symbol.into(),
            coordinates: coordinates.into(),
            site_symmetry_operations: s.site.into(),
            orbit: s.orbit.into(),
            carriers: carriers.into(),
        }
    };
    let mut out = vec![general];
    for (i, s) in special.into_iter().enumerate().rev() {
        out.push(position(letter(i), s));
    }
    out.extend(origin.map(|s| position('o', s)));
    out.into()
}

#[cfg(test)]
pub(crate) mod tests;
