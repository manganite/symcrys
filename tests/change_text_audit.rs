//! Every change of coordinates of the catalogue, the change of every setting of every family from
//! the standard setting of its group (`Setting::change_from_standard`) and its inverse, is
//! written in the text form of `docs/process/conventions.md`, "Text form of changes of
//! coordinates", and read back as itself.

use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CatalogueKey, CoordinateChange};

/// Whether the change is written without spaces, with the basis and the shift, and read back as
/// itself.
fn reads_back<const N: usize>(change: &CoordinateChange<N>, setting: &str) {
    let text = change.to_string();
    assert!(!text.contains(char::is_whitespace), "{setting}: {text}");
    assert_eq!(text.matches(';').count(), 1, "{setting}: {text}");
    assert_eq!(text.parse(), Ok(*change), "{setting}: {text}");
}

/// The number of settings of the family `$key` whose change and its inverse read back.
macro_rules! every_setting {
    ($key:ty) => {{
        let mut checked = 0;
        for &key in <$key>::ALL {
            for &setting in key.settings() {
                let change = setting.change_from_standard();
                reads_back(change, &setting.to_string());
                reads_back(&change.inverse().unwrap(), &setting.to_string());
                checked += 1;
            }
        }
        checked
    }};
}

#[test]
fn every_change_of_the_catalogue_and_its_inverse_read_back_from_their_text() {
    let counts = [
        every_setting!(CrystalClass),
        every_setting!(MagneticPointGroup),
        every_setting!(PlanePointGroup),
        every_setting!(PlaneGroup),
        every_setting!(FriezeGroup),
        every_setting!(LinePointGroup),
        every_setting!(LineGroup),
    ];
    assert!(counts.iter().all(|&n| n > 0), "{counts:?}");
}
