use super::{
    Conventions, Letters, SetOrder, Sets, Symbol, WyckoffPosition, centred, flat_key,
    oriented_symbol, position_of, positions, written,
};
use crate::analysis::elements::fixed::tests::space_groups;
use crate::analysis::elements::fixed::{FixedSet, directions, flat};
use crate::basis::Coordinates;
use crate::catalogue::affine_group::sealed::Affine;
use crate::catalogue::point::CoordinateSystem;
use crate::catalogue::{CatalogueKey, LineGroup, PlaneGroup};
use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group};
use crate::math::exact::{self, BigFraction};
use crate::math::{Rational, Vector};

#[test]
fn lines_are_ordered_by_parameter_direction_and_constant() {
    let plane = &TranslationLattice::full();
    // The line along d through (0, y).
    let line = |d: [i64; 2], y: i64| {
        let on = [0, y].map(|y| BigFraction::of(Rational::new(y, 2).unwrap()));
        FixedSet::new(&flat(&on, &[d], "a test").unwrap(), plane).unwrap()
    };
    // x,0 · x,1/2 · x,x · x,-x · 0,y: the parameter, then fewer non-zero components, then
    // fewer minus signs, then the constant.
    let ordered = [
        line([1, 0], 0),
        line([1, 0], 1),
        line([1, 1], 0),
        line([1, -1], 0),
        line([0, 1], 0),
    ];
    for pair in ordered.windows(2) {
        assert!(
            flat_key(&pair[0], plane) < flat_key(&pair[1], plane),
            "{pair:?}"
        );
    }
    // x,2x has a larger component than x,x.
    assert!(flat_key(&line([1, 1], 0), plane) < flat_key(&line([1, 2], 0), plane));
}

#[test]
fn a_periodic_coordinate_is_centred_and_another_kept() {
    let r = |n, d| Rational::new(n, d).unwrap();
    assert_eq!(centred(r(3, 4), true), r(-1, 4));
    assert_eq!(centred(r(-1, 2), true), r(1, 2));
    assert_eq!(centred(r(3, 4), false), r(3, 4));
    assert_eq!(centred(r(-7, 2), false), r(-7, 2));
}

/// The positions of a plane group with the given conventions.
fn plane_positions(group: PlaneGroup, conventions: &Conventions<2>) -> Box<[WyckoffPosition<2>]> {
    positions(
        &PlaneGroup::affine_of(group.standard_setting()).group,
        group.centring_translations(),
        &TranslationLattice::full(),
        conventions,
    )
}

#[test]
fn without_the_convention_data_c2mm_prints_other_first_points() {
    for &group in PlaneGroup::ALL {
        let with = <PlaneGroup as Affine>::wyckoff_conventions(group.standard_setting());
        if with.first.is_empty() {
            continue;
        }
        let without = Conventions {
            first: Vec::new(),
            ..with.clone()
        };
        for point in &with.first {
            let first = |p: &[WyckoffPosition<2>]| {
                p.iter().any(|x| x.coordinates()[0].to_string() == *point)
            };
            assert!(first(&plane_positions(group, &with)), "{group:?} {point}");
            assert!(
                !first(&plane_positions(group, &without)),
                "{group:?} {point}"
            );
        }
    }
}

#[test]
fn every_position_lists_its_multiplicity_of_points_with_the_centring() {
    for &group in PlaneGroup::ALL {
        let setting = group.standard_setting();
        let centrings = 1 + group.centring_translations().len();
        let order = setting.operations().len();
        for p in setting.wyckoff_positions() {
            assert_eq!(
                p.coordinates().len() * centrings,
                p.multiplicity(),
                "{group:?}"
            );
            assert_eq!(p.multiplicity() * p.site_symmetry_operations().len(), order);
        }
    }
}

/// The rows of a block of special positions as printed: label (multiplicity and letter), site
/// symbol and coordinates.
pub(crate) type SpecialPositions = Vec<(String, String, Vec<String>)>;

/// The special positions of the space groups of the transcription, as printed: per group its
/// heading and its rows, each letter with multiplicity, site symbol and the coordinates of the
/// (0,0,0)+ set (ITA 2006, Part 7, pp. 299, 469, 601, 717, and of Pm3̄m p. 673), in the order of
/// the transcription.
pub(crate) fn printed_special_positions() -> Vec<(String, SpecialPositions)> {
    const OPERATIONS: &str =
        include_str!("../../../references/itc/vol-a-2006-space-group-operations.md");
    let mut groups: Vec<(String, SpecialPositions)> = Vec::new();
    let mut reading = false;
    for line in OPERATIONS.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            groups.push((heading.to_string(), Vec::new()));
            reading = false;
        } else if line.starts_with("Special positions") {
            reading = true;
        } else if line.starts_with("Symmetry operations") {
            reading = false;
        } else if reading && !line.trim().is_empty() {
            let mut parts = line.splitn(3, ' ');
            let label = parts.next().unwrap().to_string();
            let site = parts.next().unwrap().to_string();
            let coordinates = parts
                .next()
                .unwrap()
                .split("; ")
                .map(str::to_string)
                .collect();
            groups
                .last_mut()
                .unwrap()
                .1
                .push((label, site, coordinates));
        }
    }
    groups
}

/// The conventional coordinate systems of the four space groups of the transcription, in its
/// order.
pub(crate) const SYSTEMS: [CoordinateSystem; 4] = [
    CoordinateSystem::Orthorhombic,
    CoordinateSystem::Tetragonal,
    CoordinateSystem::Hexagonal,
    CoordinateSystem::Cubic,
];

#[test]
fn the_special_positions_of_four_space_groups_are_those_printed() {
    let lattice = TranslationLattice::<3>::full();
    for ((group, (heading, printed)), system) in space_groups()
        .into_iter()
        .zip(printed_special_positions())
        .zip(SYSTEMS)
    {
        let name = &group.heading;
        assert_eq!(&heading, name);
        let conventions = Conventions {
            symbol: Symbol::oriented(system, SetOrder::Kind),
            letters: Letters::Rule,
            first: Vec::new(),
        };
        let elements =
            Group::from_elements(AffineLaw::new(lattice.clone()), &group.ops, group.ops.len())
                .unwrap();
        let found = positions(&elements, &group.centring, &lattice, &conventions);
        // One special position per printed row: the letters may differ, a space group brings
        // them with its family.
        assert_eq!(found.len(), printed.len() + 1, "{name}");
        let shifts: Vec<_> = std::iter::once(Vector::zero())
            .chain(group.centring.iter().copied())
            .collect();
        let sets = Sets {
            group: &elements,
            ops: elements.elements(),
            own: group.ops.len() / shifts.len(),
            shifts,
            lattice: &lattice,
        };
        let mut matched: Vec<usize> = Vec::new();
        for (label, site, coordinates) in &printed {
            let first: Coordinates<3> = coordinates[0].parse().unwrap();
            let point = exact::components(first.constant.components());
            let set = FixedSet::new(
                &flat(&point, &directions(&first), "a test").unwrap(),
                &lattice,
            )
            .unwrap();
            let index = position_of(&found, &set);
            matched.push(index);
            let position = &found[index];
            let multiplicity: usize = label[..label.len() - 1].parse().unwrap();
            assert_eq!(position.multiplicity(), multiplicity, "{name} {label}");
            assert_eq!(position.site_symmetry_symbol(), site, "{name} {label}");
            // The printed first coordinates are written by the rule of the parameters.
            assert_eq!(
                written(&set, &lattice).to_string(),
                coordinates[0],
                "{name} {label}"
            );
            // Its images under the (0,0,0)+ set are the printed coordinates, in their order.
            let images: Vec<String> = sets
                .coordinates(written(&set, &lattice))
                .0
                .iter()
                .map(ToString::to_string)
                .collect();
            assert_eq!(&images, coordinates, "{name} {label}");
        }
        matched.sort_unstable();
        matched.dedup();
        assert_eq!(
            matched.len(),
            printed.len(),
            "{name}: two rows in one position"
        );
    }
}

/// A row of a table of positions: multiplicity, letter, site symmetry and coordinates.
pub(crate) type Row = (usize, char, String, Vec<String>);

/// The Wyckoff positions of the line groups as Litvin, _Magnetic Space Groups_ (2007), Table
/// 3 - 1D prints them (pages "TABLE 3 - 1D -1" and "-4"): per group its rows of multiplicity,
/// letter, site symmetry and coordinates.
pub(crate) fn printed_line_group_positions() -> Vec<Vec<Row>> {
    const LINE_GROUPS: &str =
        include_str!("../../../references/litvin/magnetic-space-groups-2007-line-groups.md");
    let mut groups = Vec::new();
    let mut reading = false;
    for line in LINE_GROUPS.lines() {
        if line.starts_with("Positions:") {
            groups.push(Vec::new());
            reading = true;
        } else if reading && line.starts_with("| ") && !line.starts_with("| Multiplicity") {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            groups.last_mut().unwrap().push((
                cells[1].parse().unwrap(),
                cells[2].chars().next().unwrap(),
                cells[3].to_string(),
                cells[4].split(", ").map(str::to_string).collect(),
            ));
        } else if line.starts_with("## ") {
            reading = false;
        }
    }
    groups
}

#[test]
fn the_line_groups_have_the_positions_printed() {
    // p1: the general position x alone; pm (≡ p-1): 1a m at 0, 1b m at 1/2, 2c 1 at x, -x.
    let printed = printed_line_group_positions();
    assert_eq!(printed.len(), LineGroup::ALL.len());
    for (&group, printed) in LineGroup::ALL.iter().zip(printed) {
        let rows: Vec<Row> = group
            .standard_setting()
            .wyckoff_positions()
            .iter()
            .map(|p| {
                (
                    p.multiplicity(),
                    p.letter(),
                    p.site_symmetry_symbol().to_string(),
                    p.coordinates().iter().map(ToString::to_string).collect(),
                )
            })
            .collect();
        assert_eq!(rows, printed, "{group:?}");
    }
}

/// The signed permutation matrices of three dimensions that `keep` admits.
fn signed_permutations(keep: impl Fn(&[[i64; 3]; 3]) -> bool) -> Vec<[[i64; 3]; 3]> {
    const PERMUTATIONS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut out = Vec::new();
    for p in PERMUTATIONS {
        for signs in 0..8 {
            let w: [[i64; 3]; 3] = std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    if j == p[i] {
                        if signs >> i & 1 == 1 { -1 } else { 1 }
                    } else {
                        0
                    }
                })
            });
            if keep(&w) {
                out.push(w);
            }
        }
    }
    out
}

#[test]
fn an_entry_n_over_m_is_shortened_as_the_short_symbol_of_the_site_group_writes_it() {
    // The site symbols of Pm-3m (ITA 2006, No. 221, p. 673): of 1a at 0,0,0, a cubic
    // site-symmetry group whose 4/m is written m; of 3c at 0,1/2,1/2, a tetragonal site-symmetry
    // group 4/mmm along x whose 4/m stays and whose 2/m is written m; of 6e at x,0,0, the group
    // 4mm along x, without an entry n/m.
    let pm3m = printed_special_positions()
        .into_iter()
        .find(|(heading, _)| heading.starts_with("221 "))
        .unwrap()
        .1;
    let site = |label: &str| {
        pm3m.iter()
            .find(|(l, _, _)| l == label)
            .map(|(_, site, _)| site.as_str())
            .unwrap()
    };
    let symbol = Symbol::oriented(CoordinateSystem::Cubic, SetOrder::Kind);
    let cubic = signed_permutations(|_| true);
    let along_x = signed_permutations(|w| w[0][0] != 0);
    let fourfold_along_x = signed_permutations(|w| w[0][0] == 1);
    assert_eq!(
        (cubic.len(), along_x.len(), fourfold_along_x.len()),
        (48, 16, 8)
    );
    assert_eq!(oriented_symbol(symbol, &cubic), site("1a"));
    assert_eq!(oriented_symbol(symbol, &along_x), site("3c"));
    assert_eq!(oriented_symbol(symbol, &fourfold_along_x), site("6e"));
}
