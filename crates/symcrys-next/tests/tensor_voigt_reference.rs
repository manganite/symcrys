//! Voigt's notation is that of print: the relations of ITC Vol. D (2013) § 1.1.4.10 (strain and
//! stress, § 1.1.4.10.2, p. 24; third-rank tensors, § 1.1.4.10.3, pp. 24–25; fourth-rank tensors,
//! § 1.1.4.10.5, p. 27), of the piezomagnetic tensor, eq. (1.5.7.4), p. 134, and the contraction of
//! the susceptibility of second-harmonic generation, § 1.7.2.2.1.3, p. 185, read from
//! `references/itc/vol-d-1.1.4.10-voigt.md`, are evaluated on tensors with the index symmetry of
//! each quantity and compared with `to_voigt` with the factors of that quantity; `from_voigt` takes
//! the Voigt array back. The printed forms in Voigt's notation are compared in
//! `tensor_form_reference.rs` and `tensor_magnetic_reference.rs`.

mod common;

use std::collections::BTreeMap;

use common::markdown::{Document, Table};
use symcrys_next::Tensor;
use symcrys_next::Tolerance;
use symcrys_next::magnetic::MagneticTensorSpec;
use symcrys_next::magnetic::{MagneticTensorProperty, TimeParity};
use symcrys_next::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec, Voigt, VoigtFactor};

const FILE: &str = "references/itc/vol-d-1.1.4.10-voigt.md";

/// The index pair of α = 1…6 (eq. (1.1.4.6)), 0-based.
const PAIR: [[usize; 2]; 6] = [[0, 0], [1, 1], [2, 2], [1, 2], [2, 0], [0, 1]];

/// The largest difference of a relation that holds: the values are sums of a few numbers below 40.
const CLOSE: f64 = 5e-13;

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < CLOSE, "{what}: {a} against {b}");
}

/// The digits of a flat index, the first index first.
fn digits(n: usize, rank: usize) -> Vec<usize> {
    (0..rank)
        .map(|k| (n / 3_usize.pow(u32::try_from(rank - 1 - k).unwrap())) % 3)
        .collect()
}

fn flat(d: &[usize]) -> usize {
    d.iter().fold(0, |s, &x| s * 3 + x)
}

/// A deterministic tensor with the index symmetry of a specification: pseudo-random numbers,
/// averaged over the permutations of the symmetric pairs.
fn tensor_of(spec: TensorSpec) -> Vec<f64> {
    let rank = spec.rank().value();
    let dim = 3_usize.pow(u32::try_from(rank).unwrap());
    #[allow(clippy::cast_precision_loss)]
    let raw: Vec<f64> = (0..dim)
        .map(|n| (1.7 * n as f64 + 0.3).sin() + 0.1 * n as f64)
        .collect();
    let last = matches!(
        spec.intrinsic(),
        IntrinsicSymmetry::SymmetricLastPair | IntrinsicSymmetry::SymmetricPairs
    );
    let first = matches!(
        spec.intrinsic(),
        IntrinsicSymmetry::SymmetricFirstPair | IntrinsicSymmetry::SymmetricPairs
    );
    (0..dim)
        .map(|n| {
            let mut variants = vec![digits(n, rank)];
            let swapped = |variants: &[Vec<usize>], a: usize| -> Vec<Vec<usize>> {
                variants
                    .iter()
                    .map(|v| {
                        let mut w = v.clone();
                        w.swap(a, a + 1);
                        w
                    })
                    .collect()
            };
            if last {
                let more = swapped(&variants, rank - 2);
                variants.extend(more);
            }
            if first {
                let more = swapped(&variants, 0);
                variants.extend(more);
            }
            #[allow(clippy::cast_precision_loss)]
            let count = variants.len() as f64;
            variants.iter().map(|v| raw[flat(v)]).sum::<f64>() / count
        })
        .collect()
}

/// A quantity of the transcription: the specification of its tensor and the factors of its pairs.
struct Quantity {
    spec: TensorSpec,
    factors: &'static [VoigtFactor],
}

fn quantity(name: &str) -> Quantity {
    use IntrinsicSymmetry as I;
    use TensorKind::{Axial, Polar};
    use TensorRank::{Four, Three, Two};
    use VoigtFactor::{One, Two as Twice};
    let spec = |rank, kind, intrinsic| TensorSpec::new(rank, kind, intrinsic).unwrap();
    let (spec, factors): (TensorSpec, &'static [VoigtFactor]) = match name {
        "strain" => (spec(Two, Polar, I::SymmetricLastPair), &[Twice]),
        "stress" => (spec(Two, Polar, I::SymmetricLastPair), &[One]),
        "d" => (spec(Three, Polar, I::SymmetricLastPair), &[Twice]),
        "e" => (spec(Three, Polar, I::SymmetricFirstPair), &[One]),
        "s" | "Q" => (spec(Four, Polar, I::SymmetricPairs), &[Twice, Twice]),
        "c" | "p" => (spec(Four, Polar, I::SymmetricPairs), &[One, One]),
        "π" => (spec(Four, Polar, I::SymmetricPairs), &[One, Twice]),
        "Λ" => (spec(Three, Axial, I::SymmetricLastPair), &[Twice]),
        _ => panic!("no quantity {name}"),
    };
    Quantity { spec, factors }
}

/// The value of a printed term (`2S23`, `d_ikj`, `s_jilk`, `2Λ_i23`) for an assignment of the
/// index letters: a coefficient, one letter, an optional `_`, the indices (digits 1–3 or letters).
fn term(text: &str, t: &[f64], assign: &BTreeMap<char, usize>) -> f64 {
    let text = text.trim();
    let coefficient: String = text.chars().take_while(char::is_ascii_digit).collect();
    let mut rest = text[coefficient.len()..].chars();
    let letter = rest.next();
    assert!(
        letter.is_some_and(char::is_alphabetic),
        "unreadable term: {text}"
    );
    let rest: String = rest.collect();
    let indices = rest.strip_prefix('_').unwrap_or(&rest);
    assert!(
        !indices.is_empty()
            && indices
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
        "unreadable term: {text}"
    );
    let d: Vec<usize> = indices
        .chars()
        .map(|c| match c.to_digit(10) {
            Some(n) => usize::try_from(n).unwrap() - 1,
            None => *assign
                .get(&c)
                .unwrap_or_else(|| panic!("{text}: no value for the index {c}")),
        })
        .collect();
    let factor = if coefficient.is_empty() {
        1.0
    } else {
        coefficient.parse().unwrap()
    };
    factor * t[flat(&d)]
}

/// The value of a printed side: terms joined by `+`.
fn side(text: &str, t: &[f64], assign: &BTreeMap<char, usize>) -> f64 {
    text.split('+').map(|x| term(x, t, assign)).sum()
}

fn assign(pairs: &[(char, usize)]) -> BTreeMap<char, usize> {
    pairs.iter().copied().collect()
}

fn tables_of(heading: &str) -> Vec<Table> {
    let doc = Document::parse(&common::read(FILE));
    doc.section(heading)
        .unwrap_or_else(|| panic!("no section {heading}"))
        .tables()
        .unwrap()
}

/// The tensor of a specification and the components, checked.
fn tensor(spec: TensorSpec, components: &[f64]) -> Tensor {
    Tensor::new(spec, components.to_vec(), Tolerance::default()).unwrap()
}

/// `from_voigt` gives the tensor back.
fn check_back(name: &str, q: &Quantity, t: &[f64], v: &Voigt) {
    let back = Tensor::from_voigt(q.spec, v, q.factors, Tolerance::default()).unwrap();
    for (n, (&x, &y)) in back.components().iter().zip(t).enumerate() {
        close(x, y, &format!("{name}: from_voigt at {n}"));
    }
}

/// ITC Vol. D § 1.1.4.10.2, eq. (1.1.4.6), p. 24: each printed relation of the strain and the
/// stress holds for `to_voigt` with the factor 2 and 1.
#[test]
fn strain_and_stress_have_the_printed_voigt_components() {
    let tables = tables_of("Voigt indices");
    assert_eq!(tables.len(), 2);
    for (name, table, count) in [("strain", &tables[0], 9), ("stress", &tables[1], 6)] {
        let q = quantity(name);
        let t = tensor_of(q.spec);
        let v = tensor(q.spec, &t).to_voigt(q.factors).unwrap();
        let Voigt::Vector(v) = v else {
            panic!("{name}: not a vector")
        };
        let mut checked = 0;
        for row in &table.rows {
            assert_eq!(row[0], name);
            let relation = &row[1];
            let mut sides = relation.split(" = ");
            let lhs = sides.next().unwrap();
            let alpha: usize = lhs[1..].parse().unwrap();
            for r in sides {
                close(
                    v[alpha - 1],
                    side(r, &t, &BTreeMap::new()),
                    &format!("{name}: {relation}"),
                );
                checked += 1;
            }
        }
        assert_eq!(table.rows.len(), count, "{name}");
        assert_eq!(checked, if name == "strain" { 12 } else { 9 }, "{name}");
        check_back(name, &q, &t, &Voigt::Vector(v));
    }
}

/// The relations of the transcription for the quantities of rank 3 and 4: the third-rank tensors
/// (§ 1.1.4.10.3, pp. 24–25), the fourth-rank tensors (§ 1.1.4.10.5, p. 27) and the piezomagnetic
/// tensor (eq. (1.5.7.4), p. 134), as (quantity, relation).
fn relations() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for heading in ["Third-rank", "Fourth-rank", "The piezomagnetic"] {
        let table = tables_of(heading).remove(0);
        assert_eq!(table.header[..2], ["Quantity", "Relation"], "{heading}");
        out.extend(table.rows.into_iter().map(|r| (r[0].clone(), r[1].clone())));
    }
    out
}

/// The printed relations of one quantity; Q has "the same relation as for the elastic
/// compliances", read as those of s with `s_` written `Q_`.
fn own_relations(name: &str, all: &[(String, String)]) -> Vec<String> {
    let of = |n: &str| -> Vec<String> {
        all.iter()
            .filter(|(q, _)| q.starts_with(&format!("{n} (")))
            .map(|(_, r)| r.clone())
            .collect()
    };
    let own = of(name);
    if own == ["same relation as for the elastic compliances"] {
        of("s").iter().map(|r| r.replace("s_", "Q_")).collect()
    } else {
        own
    }
}

/// Checks the printed relations of a third-rank quantity; the number of comparisons.
fn check_rank_3(name: &str, own: &[String], q: &Quantity, t: &[f64], v: &Voigt) -> usize {
    let at = |i: usize, a: usize| match v {
        Voigt::ThreeBySix(m) => m[i][a],
        Voigt::SixByThree(m) => m[a][i],
        _ => panic!("{name}: not of rank 3"),
    };
    assert_eq!(
        matches!(v, Voigt::SixByThree(_)),
        q.spec.intrinsic() == IntrinsicSymmetry::SymmetricFirstPair
    );
    let mut checked = 0;
    for relation in own {
        // A relation for some α: "d_ijj = d_iα (α = 1, 2, 3)".
        let generic = relation
            .rfind("(α = ")
            .filter(|_| relation.ends_with(')'))
            .map(|start| {
                relation[start + "(α = ".len()..relation.len() - 1]
                    .split(", ")
                    .map(|x| x.parse::<usize>().unwrap())
                    .collect::<Vec<_>>()
            });
        for i in 0..3 {
            for (a, &[j, k]) in PAIR.iter().enumerate() {
                let voigt = at(i, a);
                let what = format!("{name}: {relation} at i = {}, α = {}", i + 1, a + 1);
                if let Some(alphas) = &generic {
                    if !alphas.contains(&(a + 1)) {
                        continue;
                    }
                    // The left side, up to the first parenthesis: "d_ijk + d_ikj (j ≠ k) = …"
                    // is d_ijk + d_ikj.
                    let left = relation[..relation.find(" (").unwrap()]
                        .split(" = ")
                        .next()
                        .unwrap();
                    let value = side(left, t, &assign(&[('i', i), ('j', j), ('k', k)]));
                    close(voigt, value, &what);
                    checked += 1;
                } else if relation == "e_αk = e_ijk" {
                    // α is the pair ij, k the free index.
                    let value = side("e_ijk", t, &assign(&[('i', j), ('j', k), ('k', i)]));
                    close(voigt, value, &what);
                    checked += 1;
                } else if relation == "Λ_ij = Λ_ijj for j = 1, 2, 3" {
                    if a < 3 {
                        close(
                            voigt,
                            side("Λ_ijj", t, &assign(&[('i', i), ('j', a)])),
                            &what,
                        );
                        checked += 1;
                    }
                } else {
                    let (lhs, rhs) = relation
                        .split_once(" = ")
                        .unwrap_or_else(|| panic!("unread relation: {relation}"));
                    let alpha: usize = lhs
                        .strip_prefix("Λ_i")
                        .and_then(|x| x.parse().ok())
                        .unwrap_or_else(|| panic!("unread relation: {relation}"));
                    if alpha == a + 1 {
                        close(voigt, side(rhs, t, &assign(&[('i', i)])), &what);
                        checked += 1;
                    }
                }
            }
        }
    }
    checked
}

/// Checks the printed relations of a fourth-rank quantity (`i = j; k ≠ l; s_αβ = …`, or
/// `c_αβ = c_ijkl` for every α, β): each of the 36 elements is given by exactly one relation.
/// The number of comparisons.
fn check_rank_4(name: &str, own: &[String], t: &[f64], v: &Voigt) -> usize {
    let Voigt::SixBySix(m) = v else {
        panic!("{name}: not of rank 4")
    };
    let mut given = [[0; 6]; 6];
    let mut checked = 0;
    for relation in own {
        let parts: Vec<&str> = relation.split(';').map(str::trim).collect();
        let (conditions, last) = parts.split_at(parts.len() - 1);
        let mut sides = last[0].split(" = ");
        let lhs = sides.next().unwrap();
        assert_eq!(lhs, format!("{name}_αβ"), "{relation}");
        let rhs: Vec<&str> = sides.collect();
        assert!(!rhs.is_empty(), "{relation}");
        for (a, &[i, j]) in PAIR.iter().enumerate() {
            for (b, &[k, l]) in PAIR.iter().enumerate() {
                let holds = conditions.iter().all(|c| {
                    let (same, relation) = match c.split(' ').collect::<Vec<_>>().as_slice() {
                        ["i", r, "j"] => (i == j, *r),
                        ["k", r, "l"] => (k == l, *r),
                        _ => panic!("unread condition: {c}"),
                    };
                    match relation {
                        "=" => same,
                        "≠" => !same,
                        _ => panic!("unread condition: {c}"),
                    }
                });
                if !holds {
                    continue;
                }
                given[a][b] += 1;
                let letters = assign(&[('i', i), ('j', j), ('k', k), ('l', l)]);
                for r in &rhs {
                    let what = format!("{name}: {relation} at {}{}", a + 1, b + 1);
                    close(m[a][b], side(r, t, &letters), &what);
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(given, [[1; 6]; 6], "{name}: every element by one relation");
    checked
}

/// ITC Vol. D § 1.1.4.10.3 (pp. 24–25), § 1.1.4.10.5 (p. 27) and eq. (1.5.7.4) (p. 134): each
/// printed relation of d, e, s, c, p, π, Q and Λ holds for `to_voigt` with the factors of the
/// quantity, and `from_voigt` gives the tensor back.
#[test]
fn third_and_fourth_rank_tensors_have_the_printed_voigt_components() {
    let all = relations();
    assert_eq!(all.len(), 18);
    let mut total = 0;
    for (name, expected) in [
        ("d", 18),
        ("e", 18),
        ("s", 36),
        ("c", 36),
        ("p", 36),
        ("π", 54),
        ("Q", 36),
        ("Λ", 18),
    ] {
        let q = quantity(name);
        let t = tensor_of(q.spec);
        let v = tensor(q.spec, &t).to_voigt(q.factors).unwrap();
        let own = own_relations(name, &all);
        assert!(!own.is_empty(), "{name}");
        let checked = if q.spec.rank() == TensorRank::Three {
            check_rank_3(name, &own, &q, &t, &v)
        } else {
            check_rank_4(name, &own, &t, &v)
        };
        assert_eq!(checked, expected, "{name}: comparisons");
        check_back(name, &q, &t, &v);
        total += checked;
    }
    assert_eq!(total, 252);
}

/// The piezomagnetic tensor's own factors are those of eq. (1.5.7.4), p. 134 (`Λ_i4 = 2Λ_i23`), and
/// its specification that of Λ above, time-odd.
#[test]
fn the_piezomagnetic_property_has_the_printed_voigt_factor() {
    let p = MagneticTensorProperty::Piezomagnetic;
    assert_eq!(p.voigt_factors(), Some(quantity("Λ").factors));
    assert_eq!(
        p.spec(),
        MagneticTensorSpec::new(quantity("Λ").spec, TimeParity::Odd)
    );
}

/// ITC Vol. D § 1.7.2.2.1.3, p. 185: the susceptibility of second-harmonic generation is
/// contracted without factors: `to_voigt` with the factor 1 gives `χ_μm = χ_μαβ` for each printed
/// pair of m.
#[test]
fn the_second_harmonic_susceptibility_has_the_printed_contraction() {
    let table = tables_of("The susceptibility").remove(0);
    let letter = |c: char| "xyz".find(c).unwrap();
    let spec = TensorSpec::new(
        TensorRank::Three,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricLastPair,
    )
    .unwrap();
    let t = tensor_of(spec);
    let chi = tensor(spec, &t);
    let Voigt::ThreeBySix(v) = chi.to_voigt(&[VoigtFactor::One]).unwrap() else {
        panic!("not 3 × 6")
    };
    let contraction = |text: &str| -> (String, usize) {
        let (left, right) = text
            .split_once(" → ")
            .unwrap_or_else(|| panic!("unread contraction: {text}"));
        (left.to_string(), right.parse().unwrap())
    };
    let mu: Vec<(char, usize)> = table
        .rows
        .iter()
        .filter(|r| r[0] == "μ")
        .map(|r| {
            let (axis, row) = contraction(&r[1]);
            let mut axis = axis.chars();
            let c = axis.next().unwrap();
            assert!(axis.next().is_none() && "xyz".contains(c), "{}", r[1]);
            (c, row)
        })
        .collect();
    let m: Vec<(String, usize)> = table
        .rows
        .iter()
        .filter(|r| r[0] == "m")
        .map(|r| contraction(&r[1]))
        .collect();
    assert_eq!((mu.len(), m.len()), (3, 6));
    assert_eq!(table.rows.len(), 9);
    let mut checked = 0;
    for &(axis, row) in &mu {
        for (pairs, column) in &m {
            for pair in pairs.split(" = ") {
                let p: Vec<usize> = pair.chars().map(letter).collect();
                assert_eq!(p.len(), 2, "{pair}");
                let value = t[letter(axis) * 9 + p[0] * 3 + p[1]];
                assert_eq!(
                    v[row - 1][column - 1],
                    value,
                    "χ_{row}{column} = χ_{axis}{pair}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 27);
    // Eq. (1.7.2.41): χ₂₅ multiplies e_x e_z + e_z e_x, so it is χ_yxz itself, half of d_25 of the
    // piezoelectric convention (d_iα = d_ijk + d_ikj).
    let Voigt::ThreeBySix(d) = chi.to_voigt(&[VoigtFactor::Two]).unwrap() else {
        panic!("not 3 × 6")
    };
    assert_eq!(v[1][4], t[9 + 2], "χ_25 = χ_yxz");
    close(d[1][4], 2.0 * v[1][4], "d_25 = 2χ_25");
}
