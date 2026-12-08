use super::{Measure, Near, dot, integer, lower_bound, nearest, per_coordinate, solve, zero};
use crate::group::translations::TranslationLattice;
use crate::math::exact::{self, Equation};
use crate::math::exact::{BigFraction, Rows};
use crate::math::normal_form::nullspace;
use crate::math::wide::BigInt;
use crate::math::{Rational, Vector};
use std::cmp::Ordering;

fn r(n: i64, d: i64) -> BigFraction {
    BigFraction::of(Rational::new(n, d).unwrap())
}

fn int(n: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(n))
}

fn eq(a: &BigFraction, b: &BigFraction) -> bool {
    a.cmp_value(b) == Ordering::Equal
}

fn eq_all<const N: usize>(a: &[BigFraction; N], b: &[BigFraction; N]) -> bool {
    a.iter().zip(b).all(|(x, y)| eq(x, y))
}

/// The point v of span `directions` nearest per coordinate to x, and the distance.
fn onto<const N: usize>(
    x: &[BigFraction; N],
    directions: &[[i64; N]],
) -> ([BigFraction; N], BigFraction) {
    per_coordinate(x, &nullspace(directions))
}

#[test]
fn per_coordinate_onto_a_point_is_the_largest_coordinate_difference() {
    let (v, d) = onto(&[r(-3, 7)], &[]);
    assert!(eq_all(&v, &[int(0)]) && eq(&d, &r(3, 7)));
    let (v, d) = onto(&[r(1, 5), r(-2, 7), r(1, 9)], &[]);
    assert!(eq_all(&v, &[int(0), int(0), int(0)]) && eq(&d, &r(2, 7)));
}

#[test]
fn per_coordinate_onto_a_line_along_an_axis_keeps_the_other_coordinates() {
    // The line 0,y: the distance |x|, the point 0,y.
    let (v, d) = onto(&[r(-1, 5), r(2, 3)], &[[0, 1]]);
    assert!(eq_all(&v, &[int(0), r(2, 3)]) && eq(&d, &r(1, 5)));
    // The line 0,0,z: the larger of |x| and |y|, the point 0,0,z.
    let (v, d) = onto(&[r(1, 5), r(-1, 4), r(7, 9)], &[[0, 0, 1]]);
    assert!(eq_all(&v, &[int(0), int(0), r(7, 9)]) && eq(&d, &r(1, 4)));
    // The plane x,y,0: the distance |z|, the point x,y,0.
    let (v, d) = onto(&[r(1, 5), r(-1, 4), r(-1, 9)], &[[1, 0, 0], [0, 1, 0]]);
    assert!(eq_all(&v, &[r(1, 5), r(-1, 4), int(0)]) && eq(&d, &r(1, 9)));
}

#[test]
fn per_coordinate_onto_an_oblique_line_moves_every_coordinate_by_the_same_amount() {
    // The line x,2x, normal n = (2, −1): the distance |n·x|/‖n‖₁, each coordinate moved by that
    // amount with the sign of its component of n.
    let x = [r(1, 3), r(1, 7)];
    let s = r(2, 1).mul(&x[0]).sub(&x[1]).div(&int(3)).unwrap();
    let (v, d) = onto(&x, &[[1, 2]]);
    assert!(eq(&d, &s.abs()));
    assert!(eq_all(&v, &[x[0].sub(&s), x[1].add(&s)]));
    // The line x,x,x: the distance (max − min)/2, the point t,t,t with t = (max + min)/2.
    let (v, d) = onto(&[r(1, 5), r(-1, 4), r(7, 9)], &[[1, 1, 1]]);
    let t = r(7, 9).add(&r(-1, 4)).div(&int(2)).unwrap();
    assert!(eq(&d, &r(7, 9).sub(&r(-1, 4)).div(&int(2)).unwrap()));
    assert!(eq_all(&v, &[t.clone(), t.clone(), t]));
}

#[test]
fn per_coordinate_onto_a_plane_of_three_dimensions_is_no_farther_than_any_point_of_it() {
    // The plane spanned by (1, 1, 0) and (0, 1, 2): the point found lies in it at the distance
    // found, and no point on a grid of it is nearer.
    let directions = [[1, 1, 0], [0, 1, 2]];
    let x = [r(2, 5), r(-1, 3), r(5, 7)];
    let (v, d) = onto(&x, &directions);
    let n = nullspace(&directions)[0];
    let on = n
        .iter()
        .zip(&v)
        .fold(int(0), |s, (&a, b)| s.add(&int(a).mul(b)));
    assert!(on.is_zero());
    let deviation = |p: &[BigFraction; 3]| {
        x.iter()
            .zip(p)
            .map(|(a, b)| a.sub(b).abs())
            .max_by(BigFraction::cmp_value)
            .unwrap()
    };
    assert!(eq(&deviation(&v), &d));
    for i in -40..=40 {
        for j in -40..=40 {
            let (a, b) = (r(i, 40), r(j, 40));
            let p = [a.clone(), a.add(&b), int(2).mul(&b)];
            assert_ne!(deviation(&p).cmp_value(&d), Ordering::Less, "{i} {j}");
        }
    }
}

#[test]
fn per_coordinate_is_the_optimum_of_its_linear_program_in_one_two_and_three_dimensions() {
    // Against the vertices of the linear program ‖x − v‖∞ ≤ t and the faces of the box of its
    // optimum, an algorithm of its own for every dimension, at points with ties and without. The
    // whole space keeps every point, at distance 0.
    let (v, d) = per_coordinate(&[r(1, 3), r(-2, 7)], &[]);
    assert!(eq_all(&v, &[r(1, 3), r(-2, 7)]) && d.is_zero());
    let values = [
        r(0, 1),
        r(1, 3),
        r(-2, 7),
        r(1, 2),
        r(-1, 2),
        r(5, 11),
        r(3, 4),
    ];
    for a in &values {
        let x = [a.clone()];
        let (v, d) = per_coordinate(&x, &[[1]]);
        let (w, e) = by_vertices(&x, &[[1]]);
        assert!(eq_all(&v, &w) && eq(&d, &e));
    }
    let two: [&[[i64; 2]]; 7] = [
        &[[1, 0], [0, 1]],
        &[[1, 0]],
        &[[0, 1]],
        &[[1, 1]],
        &[[1, -1]],
        &[[2, -1]],
        &[[1, 3]],
    ];
    for a in &values {
        for b in &values {
            let x = [a.clone(), b.clone()];
            for normals in two {
                let (v, d) = per_coordinate(&x, normals);
                let (w, e) = by_vertices(&x, normals);
                assert!(eq_all(&v, &w) && eq(&d, &e), "{normals:?}");
            }
        }
    }
    let three: [&[[i64; 3]]; 11] = [
        &[[1, 0, 0], [0, 1, 0], [0, 0, 1]],
        &[[0, 0, 1]],
        &[[1, 1, 1]],
        &[[1, -1, 0]],
        &[[2, 1, -3]],
        // Lines: x,0,0; x,x,0; x,x,x; x,−x,0; 2x,x,0; x,2x,3x.
        &[[0, 1, 0], [0, 0, 1]],
        &[[1, -1, 0], [0, 0, 1]],
        &[[1, -1, 0], [0, 1, -1]],
        &[[1, 1, 0], [0, 0, 1]],
        &[[1, -2, 0], [0, 0, 1]],
        &[[2, -1, 0], [3, 0, -1]],
    ];
    for a in &values {
        for b in &values {
            for c in &values[..5] {
                let x = [a.clone(), b.clone(), c.clone()];
                for normals in three {
                    let (v, d) = per_coordinate(&x, normals);
                    let (w, e) = by_vertices(&x, normals);
                    assert!(eq_all(&v, &w) && eq(&d, &e), "{normals:?}");
                }
            }
        }
    }
}

/// The point of the affine set a·v = b nearest to x in the Euclidean norm, none where the set is
/// empty: v = x − aᵀ·μ with (a·aᵀ)·μ = a·x − b, the rows of a made independent first.
fn projection<const N: usize>(
    x: &[BigFraction; N],
    system: Vec<Equation<N>>,
) -> Option<[BigFraction; N]> {
    let (rows, _) = exact::reduced(system)?;
    if rows.is_empty() {
        return Some(x.clone());
    }
    let gram: Vec<Vec<BigFraction>> = rows
        .iter()
        .map(|(a, _)| rows.iter().map(|(b, _)| dot(a, b)).collect())
        .collect();
    let rhs: Vec<BigFraction> = rows.iter().map(|(a, b)| dot(a, x).sub(b)).collect();
    let mu = solve::<N>(&gram, &rhs).expect("independent rows have a regular Gram matrix");
    Some(std::array::from_fn(|i| {
        rows.iter()
            .zip(&mu)
            .fold(x[i].clone(), |s, ((a, _), m)| s.sub(&a[i].mul(m)))
            .lowest()
    }))
}

/// The oracle of [`per_coordinate`], by the linear program for every dimension: the point v of
/// the subspace with the integer normals `normals` nearest to x per coordinate, and the distance
/// ‖x − v‖∞; of the points equally near, the one nearest in the Euclidean norm.
///
/// The distance is the least t of the linear program ‖x − v‖∞ ≤ t over v in the subspace, of
/// dimension k = N − `normals.len()`: at a vertex k + 1 of the constraints ±(xᵢ − vᵢ) ≤ t hold with
/// equality, so it is the least t ≥ 0 of the solutions of those systems that keep every other
/// constraint. The points at that distance form a polytope, the subspace within the box
/// |xᵢ − vᵢ| ≤ t; the one nearest to x lies in the relative interior of a face, and is the
/// projection of x onto the affine hull of that face: of the projections of x onto the sets
/// vᵢ = xᵢ − sᵢ·t for the coordinates i with sᵢ = ±1, within the subspace, the nearest that lies in
/// the box.
fn by_vertices<const N: usize>(
    x: &[BigFraction; N],
    normals: &[[i64; N]],
) -> ([BigFraction; N], BigFraction) {
    let k = N - normals.len();
    let in_subspace = || -> Vec<Equation<N>> {
        normals
            .iter()
            .map(|n| (n.map(integer), integer(0)))
            .collect()
    };
    if k == 0 {
        let d = x
            .iter()
            .map(BigFraction::abs)
            .max_by(BigFraction::cmp_value)
            .unwrap_or_else(|| integer(0));
        return (zero(), d);
    }
    let one = integer(1);
    let deviation = |v: &[BigFraction; N]| {
        x.iter()
            .zip(v)
            .map(|(a, b)| a.sub(b).abs())
            .max_by(BigFraction::cmp_value)
            .expect("a dimension of at least 1")
    };
    // The vertices: k + 1 coordinates S with |xᵢ − vᵢ| = t, each other with xᵢ − vᵢ equal to that
    // of the first or its negative.
    let mut best: Option<BigFraction> = None;
    for subset in subsets(N, k + 1) {
        for signs in 0..(1_usize << k) {
            let mut system = in_subspace();
            let s0 = subset[0];
            for (j, &i) in subset[1..].iter().enumerate() {
                // (x_{s0} − v_{s0}) = σ (xᵢ − vᵢ): −v_{s0} + σ·vᵢ = −x_{s0} + σ·xᵢ.
                let sigma = if signs >> j & 1 == 1 {
                    integer(-1)
                } else {
                    one.clone()
                };
                let mut row = zero::<N>();
                row[s0] = integer(-1);
                row[i] = sigma.clone();
                let value = sigma.mul(&x[i]).sub(&x[s0]);
                system.push((row, value));
            }
            let Some(v) = unique(system) else {
                continue;
            };
            let t = x[s0].sub(&v[s0]).abs();
            if deviation(&v).cmp_value(&t) == Ordering::Greater {
                continue;
            }
            if best
                .as_ref()
                .is_none_or(|b| t.cmp_value(b) == Ordering::Less)
            {
                best = Some(t);
            }
        }
    }
    let d = best.expect("a linear program bounded below has an optimal vertex");
    if d.is_zero() {
        return (x.clone(), d);
    }
    // The faces of the box: sᵢ ∈ {−1, 0, 1} per coordinate.
    let mut nearest: Option<([BigFraction; N], BigFraction)> = None;
    let faces = 3_usize.pow(u32::try_from(N).expect("a small dimension"));
    for face in 0..faces {
        let mut system = in_subspace();
        let mut code = face;
        for i in 0..N {
            let s = code % 3;
            code /= 3;
            if s == 0 {
                continue;
            }
            let mut row = zero::<N>();
            row[i] = one.clone();
            let value = if s == 1 { x[i].sub(&d) } else { x[i].add(&d) };
            system.push((row, value));
        }
        let Some(v) = projection(x, system) else {
            continue;
        };
        if deviation(&v).cmp_value(&d) == Ordering::Greater {
            continue;
        }
        let r: Vec<BigFraction> = x.iter().zip(&v).map(|(a, b)| a.sub(b)).collect();
        let squared = dot(&r, &r);
        if nearest
            .as_ref()
            .is_none_or(|(_, s)| squared.cmp_value(s) == Ordering::Less)
        {
            nearest = Some((v, squared));
        }
    }
    let (v, _) = nearest.expect("the point at the least distance lies on a face of the box");
    (v, d)
}

/// The one solution of a square system of N equations, none where it has none or many.
fn unique<const N: usize>(system: Vec<Equation<N>>) -> Option<[BigFraction; N]> {
    let (equations, pivots) = exact::reduced(system)?;
    if pivots.len() != N {
        return None;
    }
    let mut v = zero::<N>();
    for ((_, value), p) in equations.into_iter().zip(pivots) {
        v[p] = value.lowest();
    }
    Some(v)
}

/// The subsets of {0, …, n − 1} of `size` elements, each ascending.
fn subsets(n: usize, size: usize) -> Vec<Vec<usize>> {
    if size == 0 {
        return vec![Vec::new()];
    }
    if size > n {
        return Vec::new();
    }
    let mut out = subsets(n - 1, size);
    for mut s in subsets(n - 1, size - 1) {
        s.push(n - 1);
        out.push(s);
    }
    out
}

/// The lattice vectors with coefficients in −3..=3 of the basis.
fn box_of<const N: usize>(lattice: &TranslationLattice<N>) -> Vec<[i64; N]> {
    let basis = lattice.basis();
    let mut out = vec![[0_i64; N]];
    for b in basis {
        let b = b.components();
        out = out
            .into_iter()
            .flat_map(|v| (-3..=3).map(move |c| std::array::from_fn(|i| v[i] + c * b[i])))
            .collect();
    }
    out
}

/// The points nearest per coordinate among the translates of the box, of those the Euclidean
/// nearest, by brute force, reduced modulo the lattice, with the distance.
fn brute_per_coordinate<const N: usize>(
    q: &[BigFraction; N],
    through: &[BigFraction; N],
    directions: &[[i64; N]],
    lattice: &TranslationLattice<N>,
) -> (BigFraction, Vec<[BigFraction; N]>) {
    let mut best: Option<(BigFraction, BigFraction, Vec<[BigFraction; N]>)> = None;
    for l in box_of(lattice) {
        let x: [BigFraction; N] = std::array::from_fn(|i| q[i].sub(&through[i]).sub(&int(l[i])));
        let (v, d) = onto(&x, directions);
        let e = (0..N).fold(int(0), |s, i| {
            let r = x[i].sub(&v[i]);
            s.add(&r.mul(&r))
        });
        let point: [BigFraction; N] = std::array::from_fn(|i| q[i].sub(&x[i].sub(&v[i])));
        let point = lattice.reduce_exact(point);
        let order = best
            .as_ref()
            .map(|b| d.cmp_value(&b.0).then_with(|| e.cmp_value(&b.1)));
        match order {
            Some(Ordering::Greater) => {}
            Some(Ordering::Equal) => {
                let points = &mut best.as_mut().unwrap().2;
                if !points.iter().any(|p| eq_all(p, &point)) {
                    points.push(point);
                }
            }
            _ => best = Some((d, e, vec![point])),
        }
    }
    let (d, _, points) = best.unwrap();
    (d, points)
}

fn reduced_points<const N: usize>(
    found: &[Near<N>],
    lattice: &TranslationLattice<N>,
) -> Vec<[BigFraction; N]> {
    let mut out: Vec<[BigFraction; N]> = Vec::new();
    for n in found {
        let p = lattice.reduce_exact(n.point.clone());
        if !out.iter().any(|o| eq_all(o, &p)) {
            out.push(p);
        }
    }
    out
}

fn same_sets<const N: usize>(a: &[[BigFraction; N]], b: &[[BigFraction; N]]) -> bool {
    a.len() == b.len() && a.iter().all(|p| b.iter().any(|o| eq_all(o, p)))
}

fn lattices_2() -> Vec<TranslationLattice<2>> {
    vec![
        TranslationLattice::full(),
        TranslationLattice::new(&[Vector::new([1, 0])]).unwrap(),
    ]
}

fn lattices_3() -> Vec<TranslationLattice<3>> {
    vec![
        TranslationLattice::full(),
        TranslationLattice::new(&[Vector::new([1, 0, 0]), Vector::new([0, 1, 0])]).unwrap(),
        TranslationLattice::new(&[Vector::new([0, 0, 1])]).unwrap(),
    ]
}

#[test]
fn the_translates_nearest_per_coordinate_are_those_a_search_of_the_box_finds() {
    let q1 = [r(5, 7)];
    for through in [[r(0, 1)], [r(1, 2)], [r(1, 3)]] {
        let lattice = TranslationLattice::<1>::full();
        let found = nearest(&q1, &through, &[], &lattice, Measure::PerCoordinate).unwrap();
        let (d, points) = brute_per_coordinate(&q1, &through, &[], &lattice);
        assert!(eq(&found[0].distance, &d));
        assert!(same_sets(&reduced_points(&found, &lattice), &points));
    }
    let q2 = [r(5, 7), r(-4, 9)];
    let through2 = [r(1, 4), r(1, 3)];
    for lattice in lattices_2() {
        for directions in [
            vec![],
            vec![[1, 0]],
            vec![[0, 1]],
            vec![[1, 1]],
            vec![[1, -1]],
            vec![[1, 2]],
            vec![[2, 1]],
        ] {
            let found = nearest(
                &q2,
                &through2,
                &directions,
                &lattice,
                Measure::PerCoordinate,
            )
            .unwrap();
            let (d, points) = brute_per_coordinate(&q2, &through2, &directions, &lattice);
            assert!(found.iter().all(|f| eq(&f.distance, &d)), "{directions:?}");
            assert!(
                same_sets(&reduced_points(&found, &lattice), &points),
                "{directions:?}"
            );
        }
    }
    let q3 = [r(5, 7), r(-4, 9), r(13, 11)];
    let through3 = [r(1, 4), r(1, 3), r(-1, 8)];
    for lattice in lattices_3() {
        let all: Vec<Vec<[i64; 3]>> = vec![
            vec![],
            vec![[0, 0, 1]],
            vec![[1, 1, 1]],
            vec![[1, -1, 0]],
            vec![[1, 2, 0]],
            vec![[1, 0, 0], [0, 1, 0]],
            vec![[1, 1, 0], [0, 0, 1]],
            vec![[1, 0, -1], [0, 1, 1]],
        ];
        for directions in all {
            let found = nearest(
                &q3,
                &through3,
                &directions,
                &lattice,
                Measure::PerCoordinate,
            )
            .unwrap();
            let (d, points) = brute_per_coordinate(&q3, &through3, &directions, &lattice);
            assert!(found.iter().all(|f| eq(&f.distance, &d)), "{directions:?}");
            assert!(
                same_sets(&reduced_points(&found, &lattice), &points),
                "{directions:?}"
            );
        }
    }
}

/// The squared distance in the metric g of x to span `directions`, by the normal equations
/// (DᵀGD)·λ = DᵀG·x in the directions, and the foot.
fn metric_onto<const N: usize>(
    x: &[BigFraction; N],
    directions: &[[i64; N]],
    g: &Rows<N>,
) -> (BigFraction, [BigFraction; N]) {
    let gv = |v: &[BigFraction; N]| -> [BigFraction; N] {
        std::array::from_fn(|i| (0..N).fold(int(0), |s, j| s.add(&g[i][j].mul(&v[j]))))
    };
    let dot = |a: &[BigFraction; N], b: &[BigFraction; N]| {
        (0..N).fold(int(0), |s, i| s.add(&a[i].mul(&b[i])))
    };
    let d: Vec<[BigFraction; N]> = directions.iter().map(|d| d.map(int)).collect();
    let k = d.len();
    // Solve the k×k system by Cramer's rule for k ≤ 2, enough for the tests.
    let a: Vec<Vec<BigFraction>> = (0..k)
        .map(|i| (0..k).map(|j| dot(&d[i], &gv(&d[j]))).collect())
        .collect();
    let b: Vec<BigFraction> = (0..k).map(|i| dot(&d[i], &gv(x))).collect();
    let lambda: Vec<BigFraction> = match k {
        0 => vec![],
        1 => vec![b[0].div(&a[0][0]).unwrap()],
        2 => {
            let det = a[0][0].mul(&a[1][1]).sub(&a[0][1].mul(&a[1][0]));
            vec![
                b[0].mul(&a[1][1])
                    .sub(&a[0][1].mul(&b[1]))
                    .div(&det)
                    .unwrap(),
                a[0][0]
                    .mul(&b[1])
                    .sub(&b[0].mul(&a[1][0]))
                    .div(&det)
                    .unwrap(),
            ]
        }
        _ => unreachable!(),
    };
    let foot: [BigFraction; N] = std::array::from_fn(|i| {
        d.iter()
            .zip(&lambda)
            .fold(int(0), |s, (di, l)| s.add(&di[i].mul(l)))
    });
    let rest: [BigFraction; N] = std::array::from_fn(|i| x[i].sub(&foot[i]));
    (dot(&rest, &gv(&rest)), foot)
}

fn brute_metric<const N: usize>(
    q: &[BigFraction; N],
    through: &[BigFraction; N],
    directions: &[[i64; N]],
    lattice: &TranslationLattice<N>,
    g: &Rows<N>,
) -> (BigFraction, Vec<[BigFraction; N]>) {
    let mut best: Option<(BigFraction, Vec<[BigFraction; N]>)> = None;
    for l in box_of(lattice) {
        let x: [BigFraction; N] = std::array::from_fn(|i| q[i].sub(&through[i]).sub(&int(l[i])));
        let (d, foot) = metric_onto(&x, directions, g);
        let point: [BigFraction; N] =
            std::array::from_fn(|i| through[i].add(&int(l[i])).add(&foot[i]));
        let point = lattice.reduce_exact(point);
        match best.as_ref().map(|b| d.cmp_value(&b.0)) {
            Some(Ordering::Greater) => {}
            Some(Ordering::Equal) => {
                let points = &mut best.as_mut().unwrap().1;
                if !points.iter().any(|p| eq_all(p, &point)) {
                    points.push(point);
                }
            }
            _ => best = Some((d, vec![point])),
        }
    }
    best.unwrap()
}

#[test]
fn the_translates_nearest_in_a_metric_are_those_a_search_of_the_box_finds() {
    // Hexagonal and oblique metrics in two dimensions, an oblique one in three.
    let hexagonal: Rows<2> = [[int(2), int(-1)], [int(-1), int(2)]];
    let oblique: Rows<2> = [[int(3), int(1)], [int(1), int(5)]];
    let q2 = [r(5, 7), r(-4, 9)];
    let through2 = [r(1, 4), r(1, 3)];
    for g in [&hexagonal, &oblique] {
        for lattice in lattices_2() {
            for directions in [
                vec![],
                vec![[1, 0]],
                vec![[0, 1]],
                vec![[1, 1]],
                vec![[1, 2]],
            ] {
                let found =
                    nearest(&q2, &through2, &directions, &lattice, Measure::Metric(g)).unwrap();
                let (d, points) = brute_metric(&q2, &through2, &directions, &lattice, g);
                assert!(found.iter().all(|f| eq(&f.distance, &d)), "{directions:?}");
                assert!(
                    same_sets(&reduced_points(&found, &lattice), &points),
                    "{directions:?}"
                );
            }
        }
    }
    let g3: Rows<3> = [
        [int(4), int(1), int(-1)],
        [int(1), int(3), int(1)],
        [int(-1), int(1), int(5)],
    ];
    let q3 = [r(5, 7), r(-4, 9), r(13, 11)];
    let through3 = [r(1, 4), r(1, 3), r(-1, 8)];
    for lattice in lattices_3() {
        let all: Vec<Vec<[i64; 3]>> = vec![
            vec![],
            vec![[0, 0, 1]],
            vec![[1, 1, 1]],
            vec![[1, 2, 0]],
            vec![[1, 0, 0], [0, 1, 0]],
            vec![[1, 0, -1], [0, 1, 1]],
        ];
        for directions in all {
            let found =
                nearest(&q3, &through3, &directions, &lattice, Measure::Metric(&g3)).unwrap();
            let (d, points) = brute_metric(&q3, &through3, &directions, &lattice, &g3);
            assert!(found.iter().all(|f| eq(&f.distance, &d)), "{directions:?}");
            assert!(
                same_sets(&reduced_points(&found, &lattice), &points),
                "{directions:?}"
            );
        }
    }
}

#[test]
fn the_lower_bound_is_never_above_the_distance_and_is_it_for_a_hyperplane_per_coordinate() {
    // Against the search of the box, per coordinate and in a metric, in one, two and three
    // dimensions: per coordinate a hyperplane (one normal) is at the bound exactly.
    let check = |below: BigFraction, d: &BigFraction, hyperplane: bool, case: &str| {
        assert_ne!(below.cmp_value(d), Ordering::Greater, "{case}");
        if hyperplane {
            assert!(eq(&below, d), "{case}");
        }
    };
    let q1 = [r(5, 7)];
    for through in [[r(0, 1)], [r(1, 2)], [r(1, 3)]] {
        let lattice = TranslationLattice::<1>::full();
        let below = lower_bound(&q1, &through, &[], &lattice, Measure::PerCoordinate);
        let (d, _) = brute_per_coordinate(&q1, &through, &[], &lattice);
        check(below, &d, true, "1D");
    }
    let hexagonal: Rows<2> = [[int(2), int(-1)], [int(-1), int(2)]];
    let q2 = [r(5, 7), r(-4, 9)];
    let through2 = [r(1, 4), r(1, 3)];
    for lattice in lattices_2() {
        for directions in [
            vec![],
            vec![[1, 0]],
            vec![[0, 1]],
            vec![[1, 1]],
            vec![[1, -1]],
            vec![[1, 2]],
        ] {
            let case = format!("{directions:?} {:?}", lattice.basis());
            let below = lower_bound(
                &q2,
                &through2,
                &directions,
                &lattice,
                Measure::PerCoordinate,
            );
            let (d, _) = brute_per_coordinate(&q2, &through2, &directions, &lattice);
            check(below, &d, directions.len() == 1, &case);
            let metric = Measure::Metric(&hexagonal);
            let below = lower_bound(&q2, &through2, &directions, &lattice, metric);
            let (d, _) = brute_metric(&q2, &through2, &directions, &lattice, &hexagonal);
            check(below, &d, false, &case);
        }
    }
    let g3: Rows<3> = [
        [int(4), int(1), int(-1)],
        [int(1), int(3), int(1)],
        [int(-1), int(1), int(5)],
    ];
    let q3 = [r(5, 7), r(-4, 9), r(13, 11)];
    let through3 = [r(1, 4), r(1, 3), r(-1, 8)];
    for lattice in lattices_3() {
        let all: Vec<Vec<[i64; 3]>> = vec![
            vec![],
            vec![[0, 0, 1]],
            vec![[1, 1, 1]],
            vec![[1, 2, 0]],
            vec![[1, 0, 0], [0, 1, 0]],
            vec![[1, 1, 0], [0, 0, 1]],
            vec![[1, 0, -1], [0, 1, 1]],
        ];
        for directions in all {
            let case = format!("{directions:?} {:?}", lattice.basis());
            let below = lower_bound(
                &q3,
                &through3,
                &directions,
                &lattice,
                Measure::PerCoordinate,
            );
            let (d, _) = brute_per_coordinate(&q3, &through3, &directions, &lattice);
            check(below, &d, directions.len() == 2, &case);
            let below = lower_bound(&q3, &through3, &directions, &lattice, Measure::Metric(&g3));
            let (d, _) = brute_metric(&q3, &through3, &directions, &lattice, &g3);
            check(below, &d, false, &case);
        }
    }
}

#[test]
fn far_from_the_span_of_the_lattice_the_translate_nearest_along_it_is_taken() {
    // ℤa in the plane, the point 0,0: q = (0.3, 10¹⁰⁰) is 10¹⁰⁰ per coordinate from every
    // translate k,0 with |k − 0.3| ≤ 10¹⁰⁰; of them the Euclidean nearest, the origin.
    let lattice = TranslationLattice::new(&[Vector::new([1, 0])]).unwrap();
    let far = BigFraction::integer(
        &(0..100).fold(BigInt::from_i64(1), |p, _| p.mul(&BigInt::from_i64(10))),
    );
    let found = nearest(
        &[r(3, 10), far.clone()],
        &[int(0), int(0)],
        &[],
        &lattice,
        Measure::PerCoordinate,
    )
    .unwrap();
    assert_eq!(found.len(), 1);
    assert!(eq(&found[0].distance, &far));
    assert!(eq_all(&found[0].point, &[int(0), int(0)]));
    // A line along b through the origin, its translates k,y: q = (0.7, ·) goes onto 1,y.
    let found = nearest(
        &[r(7, 10), far.clone()],
        &[int(0), int(0)],
        &[[0, 1]],
        &lattice,
        Measure::PerCoordinate,
    )
    .unwrap();
    assert_eq!(found.len(), 1);
    assert!(eq_all(&found[0].point, &[int(1), far]));
}

#[test]
fn equally_near_translates_are_all_found() {
    // The point 1/2 lies halfway between the points 0 and 1 of the lattice ℤ.
    let lattice = TranslationLattice::<1>::full();
    let found = nearest(&[r(1, 2)], &[int(0)], &[], &lattice, Measure::PerCoordinate).unwrap();
    assert_eq!(found.len(), 2);
    let g: Rows<1> = [[int(1)]];
    let found = nearest(&[r(1, 2)], &[int(0)], &[], &lattice, Measure::Metric(&g)).unwrap();
    assert_eq!(found.len(), 2);
}

#[test]
fn in_a_basis_of_any_obliquity_the_nearest_translate_is_that_of_the_cartesian_lattice() {
    // The basis a = (1, 0), b = (F, 1) spans the Cartesian lattice ℤ²: the translate of the origin
    // nearest to q is the Cartesian point B·q rounded, at its Cartesian distance.
    for f in [1_i64, 89, 1_000_003, 2_971_215_073, i64::MAX / 3] {
        let ff = BigInt::from_i64(f);
        let fb = BigFraction::integer(&ff);
        let g: Rows<2> = [
            [int(1), fb.clone()],
            [fb.clone(), BigFraction::integer(&ff.mul(&ff)).add(&int(1))],
        ];
        let q = [r(2, 7), r(-3, 11)];
        // Cartesian c = (q₀ + F·q₁, q₁) and its rounded point p.
        let c = [q[0].add(&fb.mul(&q[1])), q[1].clone()];
        let half = r(1, 2);
        let p: [BigFraction; 2] =
            std::array::from_fn(|i| BigFraction::integer(&c[i].add(&half).floor_quotient(1)));
        let squared = c
            .iter()
            .zip(&p)
            .fold(int(0), |s, (x, y)| s.add(&x.sub(y).mul(&x.sub(y))));
        // The lattice coordinates of p: z₁ = p₁, z₀ = p₀ − F·p₁.
        let z = [p[0].sub(&fb.mul(&p[1])), p[1].clone()];
        let found = nearest(
            &q,
            &[int(0), int(0)],
            &[],
            &TranslationLattice::full(),
            Measure::Metric(&g),
        )
        .unwrap();
        assert_eq!(found.len(), 1, "{f}");
        assert!(eq(&found[0].distance, &squared), "{f}");
        assert!(eq_all(&found[0].point, &z), "{f}");
    }
}

/// The determinant of a small integer matrix, by expansion along the first row.
fn determinant(u: &[Vec<BigInt>]) -> BigInt {
    if u.len() == 1 {
        return u[0][0].clone();
    }
    (0..u.len()).fold(BigInt::from_i64(0), |s, j| {
        let minor: Vec<Vec<BigInt>> = u[1..]
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .filter(|&(k, _)| k != j)
                    .map(|(_, x)| x.clone())
                    .collect()
            })
            .collect();
        let term = u[0][j].mul(&determinant(&minor));
        if j % 2 == 0 {
            s.add(&term)
        } else {
            s.sub(&term)
        }
    })
}

#[test]
fn a_basis_is_reduced_by_a_unimodular_change_to_one_lll_reduced() {
    // Size-reduced, |μᵢⱼ| ≤ 1/2, and Lovász's condition dₖ ≥ (3/4 − μₖ,ₖ₋₁²)·dₖ₋₁, whatever
    // the basis given, by a change of determinant ±1; in two dimensions a basis of Lagrange and
    // Gauss, |g₁₂| ≤ g₁₁/2.
    use super::{decomposition, reduced_basis};
    let gram = |b: &[[i64; 3]]| -> Vec<Vec<BigFraction>> {
        b.iter()
            .map(|x| {
                b.iter()
                    .map(|y| int(x.iter().zip(y).map(|(p, q)| p * q).sum()))
                    .collect()
            })
            .collect()
    };
    let bases: Vec<Vec<[i64; 3]>> = vec![
        vec![[1, 0, 0], [8, 1, 0]],
        vec![[3, 1, 0], [7, 2, 0]],
        vec![[1, 0, 0], [987, 1, 0]],
        vec![[1, 0, 0], [5, 1, 0], [17, 3, 1]],
        vec![[2, 1, 1], [9, 5, 4], [6, -7, 3]],
        vec![[1, 0, 0], [832_040, 1, 0], [514_229, 317_811, 1]],
    ];
    let half = r(1, 2);
    let three_quarters = r(3, 4);
    for b in bases {
        let a = gram(&b);
        let (u, g) = reduced_basis(&a);
        assert_eq!(determinant(&u).abs(), BigInt::from_i64(1), "{b:?}");
        let (d, l) = decomposition(&g);
        for k in 1..g.len() {
            for coefficient in &l[k][..k] {
                assert_ne!(
                    coefficient.abs().cmp_value(&half),
                    Ordering::Greater,
                    "{b:?}"
                );
            }
            let mu = &l[k][k - 1];
            let bound = three_quarters.sub(&mu.mul(mu)).mul(&d[k - 1]);
            assert_ne!(d[k].cmp_value(&bound), Ordering::Less, "{b:?}");
        }
    }
}
