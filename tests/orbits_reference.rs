//! The orbit of a general face is ITA's general form: for the 21 entries of ITA 2016 Table 3.2.3.2
//! with hexagonal or rhombohedral axes (pp. 752–764), in which a face transforms otherwise than a
//! lattice direction, the faces of the general form in printed order, but where print orders them
//! otherwise than its general position: in 6/m and 6mm the third and fourth rows exchanged, in 32,
//! 3m and -3m with rhombohedral axes the row of the coset of the twofold rotations or reflections
//! shifted by one (head note of the transcription).

mod common;

use common::markdown::Document;
use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::AxialSystem;
use symcrys::{Hkl, Setting, SettingQuery};

/// General values of h, k, l: no face of the form lies on a symmetry element.
const H: i64 = 7;
const K: i64 = 3;
const L: i64 = 1;

/// A printed face such as `-k,-h,-i,l` with the values of h, k, i = −(h + k), l; four indices read
/// as (hkl), the third checked to be −(h + k).
fn face(text: &str) -> [i64; 3] {
    let value = |t: &str| {
        let (sign, letter) = t.strip_prefix('-').map_or((1, t), |r| (-1, r));
        sign * match letter {
            "h" => H,
            "k" => K,
            "i" => -(H + K),
            "l" => L,
            _ => panic!("no index {t}"),
        }
    };
    let v: Vec<i64> = text.split(',').map(value).collect();
    match v[..] {
        [h, k, l] => [h, k, l],
        [h, k, i, l] => {
            assert_eq!(i, -(h + k), "{text}");
            [h, k, l]
        }
        _ => panic!("three or four indices: {text}"),
    }
}

fn setting(short: &str, axes: &str) -> Setting<CrystalClass> {
    if axes == "rhombohedral axes" {
        short
            .parse::<CrystalClass>()
            .unwrap()
            .setting_with(SettingQuery::new().axes(AxialSystem::Rhombohedral))
            .unwrap()
    } else {
        short.parse().unwrap()
    }
}

#[test]
fn every_general_form_with_hexagonal_or_rhombohedral_axes_has_the_printed_faces() {
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-general-faces.md",
    ));
    let rows = doc.tables().unwrap().remove(0).rows;
    assert_eq!(rows.len(), 21);
    for row in rows {
        let (short, axes, faces) = (row[0].as_str(), row[1].as_str(), &row[3]);
        let s = setting(short, axes);
        let printed: Vec<[i64; 3]> = faces.split(' ').map(face).collect();
        let orbit = s.orbit(Hkl([H, K, L])).unwrap();
        assert_eq!(
            orbit.len(),
            s.operations().len(),
            "{short} {axes}: a general face"
        );
        let mut ours: Vec<[i64; 3]> = orbit.iter().map(|e| e.image.0).collect();
        match (short, axes) {
            ("6/m" | "6mm", _) => ours[6..12].rotate_left(3),
            ("32" | "3m", "rhombohedral axes") => ours[3..6].rotate_left(1),
            ("-3m", "rhombohedral axes") => {
                ours[3..6].rotate_left(1);
                ours[9..12].rotate_left(1);
            }
            _ => {}
        }
        assert_eq!(ours, printed, "{short} {axes}");
    }
}
