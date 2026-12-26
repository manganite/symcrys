//! The asymmetric unit of every plane group is as its page of Chapter 2.2 (pp. 176–192) prints
//! it, its inequalities in their printed order and, where printed, its vertices.

mod common;

use common::keys::plane_group;
use common::markdown::Document;
use common::plane_groups::PLANE_GROUPS;
use symcrys::plane_groups::PlaneGroup;
use symcrys::{CatalogueKey, Rational, Vector};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// A linear expression in x and y as printed in an asymmetric unit (`0`, `2/3`, `2y`, `x/2`,
/// `1/2 - x`, `(1 + y)/2`): its coefficients of x and y and its constant.
fn expression(text: &str) -> [Rational; 3] {
    let text: String = text.chars().filter(|c| *c != ' ').collect();
    if let Some(inner) = text.strip_prefix('(') {
        let (inner, divisor) = inner.split_once(")/").expect("(expression)/divisor");
        let d = r(divisor.parse().unwrap(), 1);
        return expression(inner).map(|v| v.checked_div(d).unwrap());
    }
    let mut terms: Vec<String> = Vec::new();
    for c in text.chars() {
        if (c == '+' || c == '-') && terms.last().is_some_and(|t| !t.is_empty()) {
            terms.push(String::new());
        }
        if terms.is_empty() {
            terms.push(String::new());
        }
        terms.last_mut().unwrap().push(c);
    }
    let mut sum = [Rational::ZERO; 3];
    for term in terms {
        let (sign, body) = match term.strip_prefix('-') {
            Some(b) => (-1, b),
            None => (1, term.trim_start_matches('+')),
        };
        let slot = if body.contains('x') {
            0
        } else if body.contains('y') {
            1
        } else {
            2
        };
        // "2y" and "x/2": a factor before the variable, a divisor after it.
        let (before, after) = match slot {
            0 => body.split_once('x').unwrap(),
            1 => body.split_once('y').unwrap(),
            _ => body.split_once('/').map_or((body, ""), |(n, d)| (n, d)),
        };
        let factor: i64 = if before.is_empty() {
            1
        } else {
            before.parse().unwrap()
        };
        let divisor: i64 = match after.strip_prefix('/') {
            Some(d) => d.parse().unwrap(),
            None if after.is_empty() => 1,
            None => after.parse().unwrap(),
        };
        sum[slot] = sum[slot].checked_add(r(sign * factor, divisor)).unwrap();
    }
    sum
}

/// The inequality lhs ≤ rhs as integers [a, b, c] of a·x + b·y ≤ c without a common factor.
fn inequality(lhs: &str, rhs: &str) -> [i64; 3] {
    let (l, h) = (expression(lhs), expression(rhs));
    let d: [Rational; 3] = std::array::from_fn(|i| l[i].checked_sub(h[i]).unwrap());
    let terms = [d[0], d[1], -d[2]];
    let lcm = terms
        .iter()
        .fold(1, |m, v| m / gcd(m, v.denom()) * v.denom());
    let integers = terms.map(|v| v.numer() * (lcm / v.denom()));
    let g = integers.iter().fold(0, |g, &v| gcd(g, v));
    integers.map(|v| v / g)
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// The printed asymmetric unit, "0 <= x <= 2/3; ...; y <= min(1 - x, (1 + x)/2)": one inequality
/// per bound of a chain, one per argument of a `min`, in the printed order.
fn printed_unit(line: &str) -> Vec<[i64; 3]> {
    let mut all = Vec::new();
    for chain in line.split("; ") {
        let sides: Vec<&str> = chain.split(" <= ").collect();
        for pair in sides.windows(2) {
            match pair[1].strip_prefix("min(") {
                Some(arguments) => {
                    let arguments = arguments.strip_suffix(')').unwrap();
                    // The arguments are split at the comma outside parentheses.
                    let mut depth = 0;
                    let at = arguments
                        .char_indices()
                        .find(|&(_, c)| {
                            depth += i32::from(c == '(') - i32::from(c == ')');
                            c == ',' && depth == 0
                        })
                        .unwrap()
                        .0;
                    all.push(inequality(pair[0], &arguments[..at]));
                    all.push(inequality(pair[0], &arguments[at + 1..]));
                }
                None => all.push(inequality(pair[0], pair[1])),
            }
        }
    }
    all
}

fn printed_vertices(line: &str) -> Vec<Vector<Rational, 2>> {
    line.split("; ")
        .map(|v| {
            let (x, y) = v.split_once(',').unwrap();
            Vector::new([x.parse().unwrap(), y.parse().unwrap()])
        })
        .collect()
}

#[test]
fn every_asymmetric_unit_is_as_its_page_of_chapter_2_2_prints_it() {
    let document = Document::parse(&common::read(PLANE_GROUPS));
    let (mut groups, mut inequalities, mut vertices) = (Vec::new(), 0, 0);
    for page in common::plane_groups::pages(&document) {
        let section = &page.section;
        let g = plane_group(page.symbol).unwrap();
        let unit = g.standard_setting().asymmetric_unit();
        let printed = printed_unit(section.field("Asymmetric unit").unwrap());
        let got: Vec<[i64; 3]> = unit
            .inequalities()
            .iter()
            .map(|e| [e.coefficients[0], e.coefficients[1], e.bound])
            .collect();
        assert_eq!(got, printed, "{g:?}");
        // The text of the unit is the printed one, that of its conditions the printed conditions;
        // each has the inequalities it states.
        let line = section.field("Asymmetric unit").unwrap();
        assert_eq!(unit.to_string().replace('≤', "<="), line, "{g:?}");
        let conditions = unit.conditions();
        assert_eq!(conditions.len(), line.split("; ").count(), "{g:?}");
        for (condition, part) in conditions.iter().zip(line.split("; ")) {
            assert_eq!(condition.to_string().replace('≤', "<="), part, "{g:?}");
            let stated: Vec<[i64; 3]> = condition
                .inequalities()
                .iter()
                .map(|e| [e.coefficients[0], e.coefficients[1], e.bound])
                .collect();
            assert_eq!(stated, printed_unit(part), "{g:?}");
        }
        inequalities += printed.len();
        if let Some(line) = section.field("Vertices") {
            assert_eq!(unit.vertices(), printed_vertices(line), "{g:?}");
            vertices += 1;
        }
        groups.push(g);
    }
    assert_eq!(groups, PlaneGroup::ALL);
    assert_eq!(inequalities, 84);
    assert_eq!(vertices, 5);
}
