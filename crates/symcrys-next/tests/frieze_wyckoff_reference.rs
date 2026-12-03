//! The Wyckoff positions of the frieze groups are as ITC Vol. E (2nd ed., 2010) prints them under
//! "Positions" on the page of each frieze group of Part 2 (pp. 32–38): multiplicity, letter,
//! oriented site-symmetry symbol and coordinates, general position first, in printed order; the
//! printed positions hold the points their coordinates name, with the orbits those coordinates
//! give; and the site symmetry of the origin is that of the line "Origin".

mod common;

use common::markdown::{Document, Section};
use symcrys_next::CatalogueKey;
use symcrys_next::frieze::FriezeGroup;
use symcrys_next::{Matrix, Rational, Vector};

const FRIEZE_GROUPS: &str = "references/itc/vol-e-2010-frieze-groups.md";

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// Printed coordinates such as `-x+1/2,y` or `1/2,0`, read independently of the crate: the
/// coefficients of x and y and the constant of each coordinate.
fn coordinates(s: &str) -> (Matrix<i64, 2>, Vector<Rational, 2>) {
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
fn pages(document: &Document) -> Vec<(FriezeGroup, Section<'_>)> {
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

/// The point of printed coordinates at the parameters x = 1/7, y = 3/11: on no symmetry element of
/// a frieze group but those the coordinates name.
fn at_parameters(w: &Matrix<i64, 2>, t: &Vector<Rational, 2>) -> Vector<Rational, 2> {
    let parameters = [r(1, 7), r(3, 11)];
    Vector::new([0, 1].map(|i| {
        let mut v = t[i];
        for (j, p) in parameters.iter().enumerate() {
            let c = Rational::integer(w.rows()[i][j]).unwrap();
            v = v.checked_add(c.checked_mul(*p).unwrap()).unwrap();
        }
        v
    }))
}

/// A point modulo ℤa: x in [0, 1), y as it is.
fn modulo_a(p: Vector<Rational, 2>) -> Vector<Rational, 2> {
    Vector::new([p[0].fract(), p[1]])
}

#[test]
fn every_frieze_group_has_the_positions_its_page_prints() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    let mut rows = 0;
    for (group, section) in pages(&document) {
        let table = section.tables().unwrap().remove(0);
        let got = group.default_setting().wyckoff_positions();
        assert_eq!(got.len(), table.rows.len(), "{group}");
        for (position, row) in got.iter().zip(&table.rows) {
            assert_eq!(position.multiplicity().to_string(), row[0], "{group}");
            assert_eq!(position.letter().to_string(), row[1], "{group}");
            assert_eq!(position.site_symmetry(), row[2], "{group} {}", row[1]);
            let printed: Vec<(Matrix<i64, 2>, Vector<Rational, 2>)> =
                row[3].split("; ").map(coordinates).collect();
            let computed: Vec<(Matrix<i64, 2>, Vector<Rational, 2>)> = position
                .coordinates()
                .iter()
                .map(|c| (c.linear, c.constant))
                .collect();
            assert_eq!(computed, printed, "{group} {}", row[1]);
            rows += 1;
        }
    }
    assert_eq!(rows, 1 + 3 + 3 + 2 + 1 + 6 + 3);
}

#[test]
fn every_printed_position_holds_the_points_its_coordinates_name_with_their_orbit() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    let mut points = 0;
    for (group, section) in pages(&document) {
        let setting = group.default_setting();
        let table = section.tables().unwrap().remove(0);
        for row in &table.rows {
            let printed: Vec<Vector<Rational, 2>> = row[3]
                .split("; ")
                .map(|c| {
                    let (w, t) = coordinates(c);
                    at_parameters(&w, &t)
                })
                .collect();
            // The operations of the position fix its first coordinates, and only they, modulo ℤa.
            let fixing: Vec<usize> = (0..setting.operations().len())
                .filter(|&i| {
                    let d = setting.operations()[i]
                        .point(&printed[0])
                        .unwrap()
                        .checked_sub(&printed[0])
                        .unwrap();
                    d[0].is_integer() && d[1] == Rational::ZERO
                })
                .collect();
            let first = setting.wyckoff_position(printed[0]).unwrap();
            assert_eq!(
                first.site_symmetry_operations(),
                fixing.as_slice(),
                "{group} {}",
                row[1]
            );
            for point in &printed {
                let position = setting.wyckoff_position(*point).unwrap();
                assert_eq!(position.letter().to_string(), row[1], "{group} {point:?}");
                let site = setting.site_symmetry(*point).unwrap();
                assert_eq!(site.multiplicity.to_string(), row[0], "{group} {point:?}");
                // The orbit is the printed coordinates at the same parameters, modulo ℤa.
                let mut orbit: Vec<Vector<Rational, 2>> = setting
                    .orbit(*point)
                    .unwrap()
                    .into_iter()
                    .map(|e| e.image)
                    .collect();
                let mut expected: Vec<Vector<Rational, 2>> =
                    printed.iter().copied().map(modulo_a).collect();
                orbit.sort_by_key(|p| *p.components());
                expected.sort_by_key(|p| *p.components());
                assert_eq!(orbit, expected, "{group} {point:?}");
                points += 1;
            }
        }
    }
    assert_eq!(points, 1 + 4 + 4 + 3 + 2 + 12 + 8);
}

/// The site-symmetry symbol the line "Origin" names: "at" with one element per position, m kept
/// and g and 1 a dot, the rotation first; "on" one element of unprinted orientation; "arbitrary"
/// none. The elements, and for "at" their positions.
fn origin(line: &str) -> (String, Option<String>) {
    if line == "arbitrary" {
        return ("1".into(), Some("1".into()));
    }
    if let Some(element) = line.strip_prefix("on ") {
        let symbol = if element == "g" { "1" } else { element };
        return (symbol.into(), None);
    }
    let positions: Vec<&str> = line
        .strip_prefix("at ")
        .expect("at, on or arbitrary")
        .split(' ')
        .collect();
    let oriented: String = positions
        .iter()
        .map(|&p| match p {
            "m" | "2" => p,
            "1" | "g" => ".",
            _ => panic!("no element {p} of a frieze group"),
        })
        .collect();
    (oriented.replace('.', ""), Some(oriented))
}

#[test]
fn the_site_symmetry_of_the_origin_is_that_of_the_line_origin() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    for (group, section) in pages(&document) {
        let (elements, oriented) = origin(section.field("Origin").unwrap());
        let own = group.origin_site_symmetry();
        let without_dots = own.replace('.', "");
        assert_eq!(
            if without_dots.is_empty() {
                "1".into()
            } else {
                without_dots
            },
            elements,
            "{group}"
        );
        if let Some(oriented) = oriented {
            assert_eq!(own, oriented, "{group}");
        }
    }
    assert_eq!(FriezeGroup::ALL.len(), 7);
}
