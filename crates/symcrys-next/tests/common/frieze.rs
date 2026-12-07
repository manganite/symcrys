//! The transcription of the frieze-group tables of ITC Vol. E, read independently of the crate.

use super::markdown::{Document, Section};
use symcrys_next::frieze_groups::FriezeGroup;
use symcrys_next::{Matrix, Rational, Vector};

/// The transcription of ITC Vol. E (2nd ed., 2010) Part 2, pp. 32–38, and the tables of Chapter
/// 1.2 it carries.
pub const FRIEZE_GROUPS: &str = "references/itc/vol-e-2010-frieze-groups.md";

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// Printed coordinates such as `-x+1/2,y` or `1/2,0`: the coefficients of x and y and the
/// constant of each coordinate.
pub fn coordinates(s: &str) -> (Matrix<i64, 2>, Vector<Rational, 2>) {
    let mut w = [[0; 2]; 2];
    let mut t = [Rational::ZERO; 2];
    for (i, component) in s.split(',').enumerate() {
        let mut terms: Vec<String> = Vec::new();
        for c in component.chars() {
            if (c == '+' || c == '-') && terms.last().is_some_and(|t| !t.is_empty()) {
                terms.push(String::new());
            }
            if terms.is_empty() {
                terms.push(String::new());
            }
            terms.last_mut().unwrap().push(c);
        }
        for term in terms {
            let (sign, body) = match term.strip_prefix('-') {
                Some(b) => (-1, b),
                None => (1, term.trim_start_matches('+')),
            };
            match body {
                "x" => w[i][0] += sign,
                "y" => w[i][1] += sign,
                f => {
                    let (n, d) = f.split_once('/').unwrap_or((f, "1"));
                    let v = r(sign * n.parse::<i64>().unwrap(), d.parse().unwrap());
                    t[i] = t[i].checked_add(v).unwrap();
                }
            }
        }
    }
    (Matrix::new(w), Vector::new(t))
}

/// The pages of the frieze groups, in the order of their numbers.
pub fn pages(document: &Document) -> Vec<(FriezeGroup, Section<'_>)> {
    let pages: Vec<(FriezeGroup, Section<'_>)> = document
        .sections()
        .into_iter()
        .filter(|s| s.level == 2 && !s.heading.starts_with("Table"))
        .map(|section| {
            let (_, rest) = section.heading.split_once(" — ").expect("n — symbol");
            let symbol = rest.split_once(',').expect("symbol, page").0;
            (symbol.parse().unwrap(), section)
        })
        .collect();
    assert_eq!(pages.len(), 7);
    pages
}
