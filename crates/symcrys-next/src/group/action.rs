//! One engine for orbits and stabilisers of a finite group acting on a set: directions, faces,
//! edges, linear subspaces, points modulo a lattice and Cartesian directions alike, for every
//! dimension. The orbit–stabiliser theorem holds for every action (ITA 2016 § 1.1.7, p. 9): the
//! elements that map x onto one image y form a left coset gH of the stabiliser H of x, so that
//! the orbit is in one-to-one correspondence with the left cosets of H.
//!
//! The elements are given as a list, their indices those of the list. Where images are compared
//! exactly, the orbit is found by its images ([`orbit`]); where they can be compared only within a
//! tolerance, which is not transitive, by the left cosets of the stabiliser in the group
//! ([`cosets`]). The action may fail with an error of its own type, `Infallible` where it cannot.

/// The indices of the elements that fix x, in order: the stabiliser H of x, where `fixes` decides
/// whether an element fixes it.
///
/// # Errors
///
/// The first error of `fixes`.
pub(crate) fn stabiliser<E, F>(
    elements: &[E],
    mut fixes: impl FnMut(&E) -> Result<bool, F>,
) -> Result<Vec<usize>, F> {
    let mut out = Vec::new();
    for (i, e) in elements.iter().enumerate() {
        if fixes(e)? {
            out.push(i);
        }
    }
    Ok(out)
}

/// The orbit of x: its distinct images `image(g)` = g·x in the order in which the elements reach
/// them, each with the indices of the elements that map x onto it, a left coset gH of the
/// stabiliser, ascending. Images are compared by equality, which must be exact.
///
/// # Errors
///
/// The first error of `image`.
pub(crate) fn orbit<E, X: PartialEq, F>(
    elements: &[E],
    mut image: impl FnMut(&E) -> Result<X, F>,
) -> Result<Vec<(X, Vec<usize>)>, F> {
    let mut out: Vec<(X, Vec<usize>)> = Vec::new();
    for (i, e) in elements.iter().enumerate() {
        let y = image(e)?;
        match out.iter_mut().find(|(seen, _)| *seen == y) {
            Some((_, coset)) => coset.push(i),
            None => out.push((y, vec![i])),
        }
    }
    Ok(out)
}

/// The distinct images g·x in the order in which the elements reach them ([`orbit`] without the
/// elements).
///
/// # Errors
///
/// The first error of `image`.
pub(crate) fn images<E, X: PartialEq, F>(
    elements: &[E],
    image: impl FnMut(&E) -> Result<X, F>,
) -> Result<Vec<X>, F> {
    Ok(orbit(elements, image)?
        .into_iter()
        .map(|(y, _)| y)
        .collect())
}

/// The left cosets gH of the subgroup H with indices `subgroup` in a group of `order` elements
/// whose product of the elements a and b is `product(a, b)`: one per element g that lies in no
/// coset before, in the order of the elements, given with g and its elements ascending. The
/// orbit of x is then one image g·x per coset. This is the path where images can be compared only
/// within a tolerance, which is not transitive, and wherever the image is computed once per coset.
///
/// `subgroup` must be a subgroup, the stabiliser of x for an orbit: then the cosets partition the
/// group.
///
/// # Errors
///
/// The first error of `product`.
pub(crate) fn cosets<F>(
    order: usize,
    subgroup: &[usize],
    mut product: impl FnMut(usize, usize) -> Result<usize, F>,
) -> Result<Vec<(usize, Vec<usize>)>, F> {
    debug_assert!(!subgroup.is_empty(), "a subgroup holds the identity");
    let mut done = vec![false; order];
    let mut out = Vec::new();
    for g in 0..order {
        if done[g] {
            continue;
        }
        let mut coset = subgroup
            .iter()
            .map(|&h| product(g, h))
            .collect::<Result<Vec<usize>, F>>()?;
        coset.sort_unstable();
        coset.dedup();
        for &k in &coset {
            done[k] = true;
        }
        out.push((g, coset));
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
