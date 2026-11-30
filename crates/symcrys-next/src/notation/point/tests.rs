//! A symbol read along any representative of a set of symmetry directions is the one read along
//! the printed representative, for every setting of every magnetic point group.

use super::*;
use crate::analysis::elements::direction;

#[test]
fn every_representative_of_a_set_of_directions_gives_the_same_entry() {
    for &group in MagneticPointGroup::ALL {
        let system = group.crystal_system();
        for setting in group.settings() {
            let elements = elements(setting.operations());
            let rhombohedral = setting.axes() == Some(LatticeAxes::Rhombohedral);
            for set in symmetry_directions(system, rhombohedral) {
                let first = position(&elements, direction(set[0]));
                for &d in *set {
                    assert_eq!(
                        position(&elements, direction(d)),
                        first,
                        "{group:?} {} {d:?}",
                        setting.index()
                    );
                }
            }
        }
    }
}
