//! The bases of the settings of the catalogue in the Cartesian frame, each once, with its exact
//! metric and reciprocal metric: what a lattice basis that is one of them answers its angles with
//! exactly ([`LatticeBasis`](crate::lattices::LatticeBasis)).

use crate::basis::ExactMetric;
use crate::cartesian::{CartesianFamily, exact_metric, to_matrix};
use crate::catalogue::{CrystalClass, LinePointGroup, PlanePointGroup};
use crate::op::TimeReversal;
use std::sync::OnceLock;

static METRICS: OnceLock<Box<[ExactMetric]>> = OnceLock::new();

/// The bases of every setting of the families whose settings have a basis in the Cartesian frame
/// (`Setting::lattice_basis`), each once, with their exact metrics: made once. The magnetic point
/// groups are not read: the basis of each of their settings is that of a setting of its family
/// group, a crystal class, so that reading them would only resolve their settings, several times
/// the time of the rest; the test `every_basis_of_the_catalogue_has_its_exact_metric` finds the
/// basis of each of their settings here.
pub(crate) fn exact_metrics() -> &'static [ExactMetric] {
    METRICS.get_or_init(|| {
        let mut metrics = Vec::new();
        bases_of::<CrystalClass, _, _>(&mut metrics);
        bases_of::<PlanePointGroup, _, _>(&mut metrics);
        bases_of::<LinePointGroup, _, _>(&mut metrics);
        metrics.into_boxed_slice()
    })
}

/// Adds the basis of each setting of the family `K` with its exact metric, unless it is there.
fn bases_of<K, const N: usize, T>(metrics: &mut Vec<ExactMetric>)
where
    K: CartesianFamily<N, T>,
    T: TimeReversal,
{
    for &key in K::ALL {
        for &setting in K::settings_of(key) {
            let basis = K::exact_basis_of(setting);
            let rounded = to_matrix(&basis);
            if !metrics.iter().any(|m| m.is_of(&rounded)) {
                metrics.push(exact_metric(&basis));
            }
        }
    }
}
