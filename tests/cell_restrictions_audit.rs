//! Every setting of every magnetic point group has the restrictions on its cell of the setting of
//! its family group: time reversal does not act on the metric.

use symcrys::CatalogueKey;
use symcrys::magnetic_point_groups::MagneticPointGroup;

#[test]
fn a_magnetic_point_group_has_the_restrictions_of_its_family_group_map() {
    for &g in MagneticPointGroup::ALL {
        for s in g.settings() {
            assert_eq!(
                s.cell_restrictions(),
                s.family_group_map().setting().cell_restrictions(),
                "{g:?} {s:?}"
            );
        }
    }
}
