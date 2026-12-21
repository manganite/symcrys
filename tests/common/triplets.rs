//! Printed coordinates without constant terms, `-x+y,-x,z` or `y,-x`, read independently of the
//! crate and without its types, so that the unit tests include this file as they include
//! `markdown.rs`: one parser for the integration and the unit tests.

/// The linear part of printed coordinates in the letters x, y, z without constant terms: the rows
/// of coefficients of x, y and z of each of the N coordinates.
pub fn linear<const N: usize>(coordinates: &str) -> [[i64; N]; N] {
    let components: Vec<&str> = coordinates.split(',').collect();
    assert_eq!(components.len(), N, "{N} coordinates: {coordinates}");
    let mut rows = [[0; N]; N];
    for (row, component) in rows.iter_mut().zip(components) {
        let mut sign = 1;
        let mut letters = 0;
        for c in component.chars() {
            match c {
                '-' => sign = -1,
                '+' => sign = 1,
                'x' | 'y' | 'z' if usize::from(c as u8 - b'x') < N => {
                    row[usize::from(c as u8 - b'x')] += sign;
                    sign = 1;
                    letters += 1;
                }
                _ => panic!("coordinates of {N} letters without constants: {coordinates}"),
            }
        }
        assert!(letters > 0, "a coordinate without a letter: {coordinates}");
    }
    rows
}
