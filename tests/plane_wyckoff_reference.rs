//! The Wyckoff positions of the plane groups are as ITA prints them under "Positions" on the page
//! of each plane group of Chapter 2.2 (pp. 176–192): multiplicity, letter, oriented site-symmetry
//! symbol and the coordinates of the (0,0)+ set, general position first, in printed order; and the
//! printed positions hold the points their coordinates name.

mod common;

use common::keys::plane_group;
use common::markdown::Document;
use symcrys::{Matrix, Rational, Vector};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// Printed coordinates such as `x,x+1/2` or `1/2,0`, read independently of the crate: the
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
            let (coefficient, letter) = match body.char_indices().find(|(_, c)| c.is_alphabetic()) {
                Some((at, c)) => (body[..at].parse::<i64>().unwrap_or(1), Some(c)),
                None => (0, None),
            };
            match letter {
                Some('x') => w[i][0] += sign * coefficient,
                Some('y') => w[i][1] += sign * coefficient,
                Some(c) => panic!("no coordinate {c} in the plane: {s}"),
                None => {
                    let (n, d) = body.split_once('/').unwrap_or((body, "1"));
                    let v = r(sign * n.parse::<i64>().unwrap(), d.parse().unwrap());
                    t[i] = t[i].checked_add(v).unwrap();
                }
            }
        }
    }
    (Matrix::new(w), Vector::new(t))
}

#[test]
fn every_plane_group_has_the_positions_its_page_prints() {
    let text = common::read("references/itc/vol-a-2016-plane-groups.md");
    let document = Document::parse(&text);
    let mut groups = 0;
    let mut rows = 0;
    for section in document.sections().into_iter().filter(|s| s.level == 2) {
        let (_, rest) = section.heading.split_once(" — ").expect("n — symbol");
        let symbol = rest.split_once(',').expect("symbol, page").0;
        let group = plane_group(symbol).unwrap().standard_setting();
        let tables = section.tables().unwrap();
        let table = tables
            .iter()
            .find(|t| t.header.first().map(String::as_str) == Some("Multiplicity"))
            .expect("the table of positions");
        let got = group.wyckoff_positions();
        assert_eq!(got.len(), table.rows.len(), "{symbol}");
        for (position, row) in got.iter().zip(&table.rows) {
            assert_eq!(position.multiplicity().to_string(), row[0], "{symbol}");
            assert_eq!(position.letter().to_string(), row[1], "{symbol}");
            assert_eq!(
                position.site_symmetry_symbol(),
                row[2],
                "{symbol} {}",
                row[1]
            );
            let printed: Vec<(Matrix<i64, 2>, Vector<Rational, 2>)> =
                row[3].split("; ").map(coordinates).collect();
            let computed: Vec<(Matrix<i64, 2>, Vector<Rational, 2>)> = position
                .coordinates()
                .iter()
                .map(|c| (c.linear, c.constant))
                .collect();
            assert_eq!(computed, printed, "{symbol} {}", row[1]);
            rows += 1;
        }
        groups += 1;
    }
    assert_eq!((groups, rows), (17, 72));
}

#[test]
fn every_printed_special_position_holds_the_points_its_coordinates_name() {
    let text = common::read("references/itc/vol-a-2016-plane-groups.md");
    let document = Document::parse(&text);
    for section in document.sections().into_iter().filter(|s| s.level == 2) {
        let (_, rest) = section.heading.split_once(" — ").expect("n — symbol");
        let symbol = rest.split_once(',').expect("symbol, page").0;
        let group = plane_group(symbol).unwrap().standard_setting();
        let tables = section.tables().unwrap();
        let table = &tables[0];
        for row in &table.rows {
            for printed in row[3].split("; ") {
                // The point of the coordinates at the parameters x = 1/7, y = 3/11: on no rotation
                // point or mirror line of a plane group but those the coordinates name (y = 2x,
                // x = 2y, x = ±y + c for c in ℤ/2 hold for none of them).
                let (w, t) = coordinates(printed);
                let parameters = [r(1, 7), r(3, 11)];
                let point = Vector::new([0, 1].map(|i| {
                    let mut v = t[i];
                    for (j, p) in parameters.iter().enumerate() {
                        let c = Rational::try_from(w.rows()[i][j]).unwrap();
                        v = v.checked_add(c.checked_mul(*p).unwrap()).unwrap();
                    }
                    v
                }));
                let position = group.wyckoff_position(point).unwrap();
                assert_eq!(position.letter().to_string(), row[1], "{symbol} {printed}");
            }
        }
    }
}
