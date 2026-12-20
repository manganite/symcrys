//! The orbits of the places of a tensor under its intrinsic symmetry, which depend on the rank, the
//! intrinsic symmetry and the dimension alone: computed once for each and kept in a cache of their
//! own (`GUIDE.md` §4, "One cache per kind of result"), which the check of a tensor, its
//! projection onto the intrinsic symmetry and the tensor forms share.

use std::sync::OnceLock;

use super::form::{component_count, index_digits};
use super::spec::{IntrinsicSymmetry, TensorRank, TensorSpec};
use crate::math::matrix::assert_small;
use crate::tolerances::LARGEST_DIMENSION;

/// The orbit of one place of a tensor under its intrinsic symmetry ([`signed_orbit`]).
pub(crate) struct Orbit {
    members: Box<[(usize, f64)]>,
    vanishes: bool,
}

impl Orbit {
    /// Every place of the orbit with its sign relative to the place it is the orbit of, that place
    /// first with sign 1, in the order of [`signed_orbit`]: every pair of a place and a sign once,
    /// so that a place reached with both signs is listed twice.
    pub(crate) fn members(&self) -> &[(usize, f64)] {
        &self.members
    }

    /// Whether a place is reached with both signs, so that every component of the orbit vanishes:
    /// then every place of the orbit is reached with both signs.
    pub(crate) fn vanishes(&self) -> bool {
        self.vanishes
    }
}

/// The orbits of the places of a tensor of one rank under one intrinsic symmetry in N dimensions,
/// the places numbered by their flat indices in base N, the first index the slowest.
pub(crate) struct PlaceOrbits {
    /// The orbit of each place, by its flat index.
    orbits: Box<[Orbit]>,
    /// The lowest place of each orbit, ascending.
    seeds: Box<[usize]>,
}

/// The number of pairs of a rank and an intrinsic symmetry, the keys of the cache in one dimension.
const KEYS: usize = TensorRank::ALL.len() * IntrinsicSymmetry::ALL.len();

/// A cache of the orbits of each rank and intrinsic symmetry in each dimension, each computed on
/// the first call: at most 5 ranks × 7 intrinsic symmetries × 3 dimensions, 105 entries, of which
/// the 17 pairs of a rank and an intrinsic symmetry that applies at it fill 51.
struct OrbitCache([[OnceLock<PlaceOrbits>; KEYS]; LARGEST_DIMENSION]);

impl OrbitCache {
    /// An empty cache.
    const fn new() -> Self {
        Self([const { [const { OnceLock::new() }; KEYS] }; LARGEST_DIMENSION])
    }

    /// The orbits of the rank and intrinsic symmetry of the specification in N dimensions,
    /// computed by one thread on the first call while the others wait for it.
    fn get<const N: usize>(&self, spec: TensorSpec) -> &PlaceOrbits {
        assert_small::<N>();
        let key = spec.rank().number() * IntrinsicSymmetry::ALL.len()
            + spec.intrinsic_symmetry().ordinal();
        self.0[N - 1][key].get_or_init(|| PlaceOrbits::computed::<N>(spec))
    }
}

/// The cache of the crate.
static ORBITS: OrbitCache = OrbitCache::new();

impl PlaceOrbits {
    /// The orbits of the places of a tensor of the specification in N dimensions under its
    /// intrinsic symmetry; its kind plays no part. Computed once for each rank, intrinsic symmetry
    /// and dimension, by one thread while the others wait for it.
    pub(crate) fn of<const N: usize>(spec: TensorSpec) -> &'static Self {
        ORBITS.get::<N>(spec)
    }

    /// The orbits computed from the signed permutations of the intrinsic symmetry.
    fn computed<const N: usize>(spec: TensorSpec) -> Self {
        let rank = spec.rank().number();
        let perms = spec.intrinsic_symmetry().permutations(spec.rank());
        let orbits: Box<[Orbit]> = (0..component_count::<N>(rank))
            .map(|flat| {
                let members = signed_orbit::<N>(flat, rank, &perms);
                Orbit {
                    vanishes: vanishes(&members),
                    members: members.into(),
                }
            })
            .collect();
        let seeds = orbits
            .iter()
            .enumerate()
            .filter(|(flat, orbit)| orbit.members.iter().all(|m| m.0 >= *flat))
            .map(|(flat, _)| flat)
            .collect();
        Self { orbits, seeds }
    }

    /// The orbit of a place, by its flat index.
    pub(crate) fn orbit(&self, flat: usize) -> &Orbit {
        &self.orbits[flat]
    }

    /// The lowest place of each orbit, ascending: one place of each orbit of the partition of the
    /// places.
    pub(crate) fn seeds(&self) -> &[usize] {
        &self.seeds
    }
}

/// The flat indices in base N reached from `flat` by the signed permutations of the intrinsic
/// symmetry, each with the product of the signs on the way, every pair of index and sign once,
/// depth first: the orbit of a component under the intrinsic symmetry. A component reached with
/// both signs vanishes.
///
/// It is not the engine of orbits of the symmetry groups (`group::action`), which takes a list of
/// all elements: the intrinsic symmetry is no symmetry group of the crystal but signed permutations
/// of the places of the tensor, given by generators.
pub(super) fn signed_orbit<const N: usize>(
    flat: usize,
    rank: usize,
    perms: &[(Vec<usize>, f64)],
) -> Vec<(usize, f64)> {
    let mut seen: Vec<(usize, f64)> = vec![(flat, 1.0)];
    let mut stack = vec![(flat, 1.0)];
    while let Some((cur, cur_sign)) = stack.pop() {
        let d = index_digits::<N>(cur, rank);
        for (perm, sign) in perms {
            let next = (0..rank).fold(0, |acc, k| acc * N + d[perm[k]]);
            // The signs are ±1 exactly.
            let entry = (next, cur_sign * sign);
            if !seen
                .iter()
                .any(|e| e.0 == entry.0 && e.1.to_bits() == entry.1.to_bits())
            {
                seen.push(entry);
                stack.push(entry);
            }
        }
    }
    seen
}

/// Whether an orbit of [`signed_orbit`] reaches a component with both signs, so that its
/// components vanish.
fn vanishes(orbit: &[(usize, f64)]) -> bool {
    orbit
        .iter()
        .enumerate()
        .any(|(i, a)| orbit[..i].iter().any(|b| b.0 == a.0))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Barrier;

    use super::{OrbitCache, PlaceOrbits, signed_orbit};
    use crate::tensor::form::{component_count, index_digits};
    use crate::tensor::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec};

    /// Every specification whose intrinsic symmetry applies at its rank, one per pair of a rank
    /// and an intrinsic symmetry: the whole domain of the cache in one dimension.
    fn keys() -> Vec<TensorSpec> {
        TensorRank::ALL
            .iter()
            .flat_map(|&rank| {
                IntrinsicSymmetry::ALL
                    .iter()
                    .filter_map(move |&s| TensorSpec::new(rank, TensorKind::Polar, s).ok())
            })
            .collect()
    }

    /// The group generated by the signed permutations of the intrinsic symmetry, every element
    /// once, as `(perm, sign)` with `out[k] = in[perm[k]]`: closed under products with the
    /// generators from the identity on.
    fn group(spec: TensorSpec) -> Vec<(Vec<usize>, i8)> {
        let rank = spec.rank().number();
        let generators = spec.intrinsic_symmetry().permutations(spec.rank());
        let mut elements = vec![((0..rank).collect::<Vec<usize>>(), 1_i8)];
        let mut next = 0;
        while next < elements.len() {
            let (p, s) = elements[next].clone();
            next += 1;
            for (q, t) in &generators {
                // q after p: out[k] = in[p[q[k]]].
                let product: Vec<usize> = (0..rank).map(|k| p[q[k]]).collect();
                let sign = if *t < 0.0 { -s } else { s };
                let element = (product, sign);
                if !elements.contains(&element) {
                    elements.push(element);
                }
            }
        }
        elements
    }

    /// The cached orbits against the orbits by the elements of the group, for every key of one
    /// dimension: each orbit, as a set of places with signs, is the image of its place under every
    /// element; it vanishes where a place is reached with both signs; the seeds are the places
    /// lowest in their orbits; and each orbit is the one [`signed_orbit`] computes, in its order.
    fn the_cached_orbits_are_those_of_the_group<const N: usize>() {
        for spec in keys() {
            let rank = spec.rank().number();
            let cached = PlaceOrbits::of::<N>(spec);
            assert!(std::ptr::eq(cached, PlaceOrbits::of::<N>(spec)), "{spec:?}");
            let elements = group(spec);
            let places = N.pow(u32::try_from(rank).expect("rank"));
            let perms = spec.intrinsic_symmetry().permutations(spec.rank());
            let mut seeds = Vec::new();
            for flat in 0..places {
                let d = index_digits::<N>(flat, rank);
                let expected: BTreeSet<(usize, i8)> = elements
                    .iter()
                    .map(|(p, s)| ((0..rank).fold(0, |acc, k| acc * N + d[p[k]]), *s))
                    .collect();
                let orbit = cached.orbit(flat);
                let members: BTreeSet<(usize, i8)> = orbit
                    .members()
                    .iter()
                    .map(|&(f, s)| (f, if s < 0.0 { -1 } else { 1 }))
                    .collect();
                assert_eq!(
                    members, expected,
                    "{spec:?} in {N} dimensions, place {flat}"
                );
                assert_eq!(
                    members.len(),
                    orbit.members().len(),
                    "{spec:?} place {flat}"
                );
                assert_eq!(orbit.members()[0], (flat, 1.0), "{spec:?} place {flat}");
                let both = expected.iter().any(|&(f, s)| expected.contains(&(f, -s)));
                assert_eq!(orbit.vanishes(), both, "{spec:?} place {flat}");
                assert_eq!(
                    orbit.members(),
                    &signed_orbit::<N>(flat, rank, &perms)[..],
                    "{spec:?} place {flat}"
                );
                if expected.iter().all(|&(f, _)| f >= flat) {
                    seeds.push(flat);
                }
            }
            assert_eq!(cached.seeds(), &seeds[..], "{spec:?} in {N} dimensions");
        }
    }

    #[test]
    fn the_cached_orbits_are_those_of_the_group_in_every_dimension() {
        the_cached_orbits_are_those_of_the_group::<1>();
        the_cached_orbits_are_those_of_the_group::<2>();
        the_cached_orbits_are_those_of_the_group::<3>();
    }

    #[test]
    fn the_domain_has_seventeen_keys_per_dimension() {
        assert_eq!(keys().len(), 17);
    }

    /// Threads that ask an empty cache for one key together, released at once by a barrier, all
    /// get the one entry, equal to the orbits computed alone. The cache is a fresh one of this
    /// test, not that of the crate, whose keys the other tests of the process fill in an order of
    /// their own, so that the entry is made while the threads ask for it; that one thread makes it
    /// and the others wait is what `OnceLock` guarantees. The references come back from the
    /// threads, so that the entries are `Sync`.
    #[test]
    fn threads_asking_an_empty_cache_together_share_one_entry() {
        const THREADS: usize = 8;
        let spec = TensorSpec::new(
            TensorRank::Four,
            TensorKind::Polar,
            IntrinsicSymmetry::TotallySymmetric,
        )
        .expect("a specification");
        let cache = OrbitCache::new();
        let barrier = Barrier::new(THREADS);
        let entries: Vec<&PlaceOrbits> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..THREADS)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        cache.get::<3>(spec)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("a thread"))
                .collect()
        });
        assert!(entries.iter().all(|&e| std::ptr::eq(e, entries[0])));
        assert!(std::ptr::eq(entries[0], cache.get::<3>(spec)));
        let alone = PlaceOrbits::computed::<3>(spec);
        assert_eq!(entries[0].seeds(), alone.seeds());
        for flat in 0..component_count::<3>(4) {
            assert_eq!(
                entries[0].orbit(flat).members(),
                alone.orbit(flat).members(),
                "place {flat}"
            );
        }
    }
}
