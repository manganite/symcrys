use super::{Measure, Near, nearest, per_coordinate};
use crate::group::translations::TranslationLattice;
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
