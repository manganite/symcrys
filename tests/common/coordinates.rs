//! Printed coordinates of the plane, read independently of the crate.

use symcrys::{Matrix, Rational, Vector};

/// Printed coordinates such as `-x+1/2,y`, `x,2x` or `1/2,0`: the coefficients of x and y and the
/// constant of each coordinate.
pub fn coordinates(s: &str) -> (Matrix<i64, 2>, Vector<Rational, 2>) {
    let mut w = [[0; 2]; 2];
    let mut t = [Rational::ZERO; 2];
    let components: Vec<&str> = s.split(',').collect();
    assert_eq!(components.len(), 2, "two coordinates: {s}");
    for (i, component) in components.into_iter().enumerate() {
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
                // A coefficient printed before the letter, 1 where none is printed.
                Some((0, c)) => (1, Some(c)),
                Some((at, c)) => (
                    body[..at]
                        .parse::<i64>()
                        .unwrap_or_else(|_| panic!("a coefficient: {s}")),
                    Some(c),
                ),
                None => (0, None),
            };
            match letter {
                Some('x') => w[i][0] += sign * coefficient,
                Some('y') => w[i][1] += sign * coefficient,
                Some(c) => panic!("no coordinate {c} in the plane: {s}"),
                None => {
                    let (n, d) = body.split_once('/').unwrap_or((body, "1"));
                    let v = Rational::new(sign * n.parse::<i64>().unwrap(), d.parse().unwrap())
                        .unwrap();
                    t[i] = t[i].checked_add(v).unwrap();
                }
            }
        }
    }
    (Matrix::new(w), Vector::new(t))
}

/// Printed coordinates such as `-x+1/2,y+1/2` as the affine operation that maps x, y onto them.
pub fn operation(s: &str) -> symcrys::AffineOp<2> {
    let (w, t) = coordinates(s);
    symcrys::AffineOp::new(w, t, symcrys::NonMagnetic).unwrap()
}
