//! The Rust examples of the guide: each runs, succeeds and writes nothing to its standard error,
//! as the site runs it for the output it shows; and every file `docs/examples/*.rs` is a binary of
//! this package that runs here.

use std::path::Path;
use std::process::Command;

/// The binaries of the examples, each with its path as Cargo builds it for this test. A binary
/// that the manifest does not list does not compile here.
const EXAMPLES: &[(&str, &str)] = &[
    ("family_keys", env!("CARGO_BIN_EXE_family_keys")),
    ("getting_started", env!("CARGO_BIN_EXE_getting_started")),
    ("key_in_family", env!("CARGO_BIN_EXE_key_in_family")),
    ("key_properties", env!("CARGO_BIN_EXE_key_properties")),
    ("reading_keys", env!("CARGO_BIN_EXE_reading_keys")),
    (
        "selecting_a_setting",
        env!("CARGO_BIN_EXE_selecting_a_setting"),
    ),
    (
        "symbol_with_orientation",
        env!("CARGO_BIN_EXE_symbol_with_orientation"),
    ),
    ("setting_change", env!("CARGO_BIN_EXE_setting_change")),
    ("setting_refusals", env!("CARGO_BIN_EXE_setting_refusals")),
    ("setting_text", env!("CARGO_BIN_EXE_setting_text")),
    (
        "settings_of_a_group",
        env!("CARGO_BIN_EXE_settings_of_a_group"),
    ),
    ("symbol_positions", env!("CARGO_BIN_EXE_symbol_positions")),
    // The chapter "Operations and changes of coordinates".
    ("operation_parts", env!("CARGO_BIN_EXE_operation_parts")),
    ("operation_text", env!("CARGO_BIN_EXE_operation_text")),
    (
        "operations_in_decimals",
        env!("CARGO_BIN_EXE_operations_in_decimals"),
    ),
    (
        "operations_of_a_setting",
        env!("CARGO_BIN_EXE_operations_of_a_setting"),
    ),
    (
        "operation_products",
        env!("CARGO_BIN_EXE_operation_products"),
    ),
    ("operation_images", env!("CARGO_BIN_EXE_operation_images")),
    (
        "point_operation_descriptions",
        env!("CARGO_BIN_EXE_point_operation_descriptions"),
    ),
    (
        "affine_operation_descriptions",
        env!("CARGO_BIN_EXE_affine_operation_descriptions"),
    ),
    ("change_text", env!("CARGO_BIN_EXE_change_text")),
    (
        "change_composition",
        env!("CARGO_BIN_EXE_change_composition"),
    ),
    (
        "changed_quantities",
        env!("CARGO_BIN_EXE_changed_quantities"),
    ),
    (
        "changed_operations",
        env!("CARGO_BIN_EXE_changed_operations"),
    ),
    ("change_refusals", env!("CARGO_BIN_EXE_change_refusals")),
    (
        "change_from_floating_point",
        env!("CARGO_BIN_EXE_change_from_floating_point"),
    ),
    ("cartesian_frame", env!("CARGO_BIN_EXE_cartesian_frame")),
    // Point groups.
    (
        "point_group_operations",
        env!("CARGO_BIN_EXE_point_group_operations"),
    ),
    (
        "directions_and_faces",
        env!("CARGO_BIN_EXE_directions_and_faces"),
    ),
    (
        "face_site_symmetry",
        env!("CARGO_BIN_EXE_face_site_symmetry"),
    ),
    ("face_orbit", env!("CARGO_BIN_EXE_face_orbit")),
    ("polar_directions", env!("CARGO_BIN_EXE_polar_directions")),
    (
        "nonpolar_directions",
        env!("CARGO_BIN_EXE_nonpolar_directions"),
    ),
    ("crystal_forms", env!("CARGO_BIN_EXE_crystal_forms")),
    (
        "crystal_form_types",
        env!("CARGO_BIN_EXE_crystal_form_types"),
    ),
    (
        "edge_and_line_forms",
        env!("CARGO_BIN_EXE_edge_and_line_forms"),
    ),
    (
        "point_group_positions",
        env!("CARGO_BIN_EXE_point_group_positions"),
    ),
    ("angles_of_faces", env!("CARGO_BIN_EXE_angles_of_faces")),
    (
        "frieze_point_groups",
        env!("CARGO_BIN_EXE_frieze_point_groups"),
    ),
    (
        "point_group_elements",
        env!("CARGO_BIN_EXE_point_group_elements"),
    ),
    // The chapter "Groups with translations".
    (
        "group_with_translations",
        env!("CARGO_BIN_EXE_group_with_translations"),
    ),
    ("point_group_map", env!("CARGO_BIN_EXE_point_group_map")),
    (
        "directions_of_a_group",
        env!("CARGO_BIN_EXE_directions_of_a_group"),
    ),
    (
        "positions_of_a_group",
        env!("CARGO_BIN_EXE_positions_of_a_group"),
    ),
    (
        "site_symmetry_of_a_point",
        env!("CARGO_BIN_EXE_site_symmetry_of_a_point"),
    ),
    ("orbit_of_a_point", env!("CARGO_BIN_EXE_orbit_of_a_point")),
    (
        "point_in_floating_point",
        env!("CARGO_BIN_EXE_point_in_floating_point"),
    ),
    ("wyckoff_distances", env!("CARGO_BIN_EXE_wyckoff_distances")),
    ("asymmetric_units", env!("CARGO_BIN_EXE_asymmetric_units")),
    (
        "symmetry_elements_of_a_group",
        env!("CARGO_BIN_EXE_symmetry_elements_of_a_group"),
    ),
    (
        "element_of_an_operation",
        env!("CARGO_BIN_EXE_element_of_an_operation"),
    ),
    (
        "patterson_symmetry",
        env!("CARGO_BIN_EXE_patterson_symmetry"),
    ),
    // The chapter "Lattices and the classifications".
    ("crystal_systems", env!("CARGO_BIN_EXE_crystal_systems")),
    ("lattice_systems", env!("CARGO_BIN_EXE_lattice_systems")),
    (
        "classifications_of_a_class",
        env!("CARGO_BIN_EXE_classifications_of_a_class"),
    ),
    (
        "coordinate_systems",
        env!("CARGO_BIN_EXE_coordinate_systems"),
    ),
    (
        "trigonal_twofold_axes",
        env!("CARGO_BIN_EXE_trigonal_twofold_axes"),
    ),
    ("cell_restrictions", env!("CARGO_BIN_EXE_cell_restrictions")),
    ("lattice_basis", env!("CARGO_BIN_EXE_lattice_basis")),
    ("lattice_cells", env!("CARGO_BIN_EXE_lattice_cells")),
    // The chapter "Numbers, tolerances and errors".
    ("exact_numbers", env!("CARGO_BIN_EXE_exact_numbers")),
    (
        "exact_and_floating_points",
        env!("CARGO_BIN_EXE_exact_and_floating_points"),
    ),
    (
        "fractions_from_floating_point",
        env!("CARGO_BIN_EXE_fractions_from_floating_point"),
    ),
    (
        "tolerance_of_directions",
        env!("CARGO_BIN_EXE_tolerance_of_directions"),
    ),
    (
        "tolerance_of_operations",
        env!("CARGO_BIN_EXE_tolerance_of_operations"),
    ),
    (
        "tolerance_of_a_cell",
        env!("CARGO_BIN_EXE_tolerance_of_a_cell"),
    ),
    (
        "refused_tolerances",
        env!("CARGO_BIN_EXE_refused_tolerances"),
    ),
    ("same_numbers", env!("CARGO_BIN_EXE_same_numbers")),
    ("kinds_of_errors", env!("CARGO_BIN_EXE_kinds_of_errors")),
    // The chapter "Magnetic point groups".
    (
        "magnetic_groups_of_a_class",
        env!("CARGO_BIN_EXE_magnetic_groups_of_a_class"),
    ),
    (
        "family_and_unitary_subgroup",
        env!("CARGO_BIN_EXE_family_and_unitary_subgroup"),
    ),
    (
        "magnetic_operations",
        env!("CARGO_BIN_EXE_magnetic_operations"),
    ),
    (
        "magnetic_operation_text",
        env!("CARGO_BIN_EXE_magnetic_operation_text"),
    ),
    (
        "black_white_settings",
        env!("CARGO_BIN_EXE_black_white_settings"),
    ),
    (
        "magnetic_site_symmetry",
        env!("CARGO_BIN_EXE_magnetic_site_symmetry"),
    ),
    (
        "magnetic_positions",
        env!("CARGO_BIN_EXE_magnetic_positions"),
    ),
    (
        "moments_on_the_axis",
        env!("CARGO_BIN_EXE_moments_on_the_axis"),
    ),
    (
        "magnetic_point_group_of_a_crystal",
        env!("CARGO_BIN_EXE_magnetic_point_group_of_a_crystal"),
    ),
    // The chapter "Property tensors".
    ("tensor_kinds", env!("CARGO_BIN_EXE_tensor_kinds")),
    ("tensor_form", env!("CARGO_BIN_EXE_tensor_form")),
    ("scheme_of_a_form", env!("CARGO_BIN_EXE_scheme_of_a_form")),
    (
        "form_in_two_settings",
        env!("CARGO_BIN_EXE_form_in_two_settings"),
    ),
    (
        "magnetoelectric_forms",
        env!("CARGO_BIN_EXE_magnetoelectric_forms"),
    ),
    (
        "second_harmonic_tensors",
        env!("CARGO_BIN_EXE_second_harmonic_tensors"),
    ),
    (
        "allowed_properties",
        env!("CARGO_BIN_EXE_allowed_properties"),
    ),
    (
        "properties_of_a_space_group",
        env!("CARGO_BIN_EXE_properties_of_a_space_group"),
    ),
    (
        "piezoelectric_tensor_of_quartz",
        env!("CARGO_BIN_EXE_piezoelectric_tensor_of_quartz"),
    ),
    (
        "stiffness_along_a_direction",
        env!("CARGO_BIN_EXE_stiffness_along_a_direction"),
    ),
    ("tilted_crystal", env!("CARGO_BIN_EXE_tilted_crystal")),
    // The chapter "Groups of your own".
    (
        "general_position_of_a_list",
        env!("CARGO_BIN_EXE_general_position_of_a_list"),
    ),
    (
        "forgotten_centring",
        env!("CARGO_BIN_EXE_forgotten_centring"),
    ),
    (
        "generators_of_a_list",
        env!("CARGO_BIN_EXE_generators_of_a_list"),
    ),
    (
        "group_from_decimals",
        env!("CARGO_BIN_EXE_group_from_decimals"),
    ),
    (
        "point_group_of_a_list",
        env!("CARGO_BIN_EXE_point_group_of_a_list"),
    ),
    (
        "list_in_the_standard_setting",
        env!("CARGO_BIN_EXE_list_in_the_standard_setting"),
    ),
    ("points_of_a_list", env!("CARGO_BIN_EXE_points_of_a_list")),
    (
        "plane_group_of_a_list",
        env!("CARGO_BIN_EXE_plane_group_of_a_list"),
    ),
    ("list_refusals", env!("CARGO_BIN_EXE_list_refusals")),
    (
        "cartesian_matrices",
        env!("CARGO_BIN_EXE_cartesian_matrices"),
    ),
    (
        "directions_of_matrices",
        env!("CARGO_BIN_EXE_directions_of_matrices"),
    ),
    ("matrix_refusals", env!("CARGO_BIN_EXE_matrix_refusals")),
];

#[test]
fn every_rust_file_of_the_examples_is_a_binary_run_here() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<String> = std::fs::read_dir(directory)
        .expect("the directory of the examples is readable")
        .map(|entry| entry.expect("an entry of the directory").path())
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .map(|path| {
            let stem = path.file_stem().expect("a file has a name");
            stem.to_str().expect("the name is UTF-8").to_owned()
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "the guide has examples in Rust");
    let mut listed: Vec<&str> = EXAMPLES.iter().map(|(name, _)| *name).collect();
    listed.sort_unstable();
    assert_eq!(
        files, listed,
        "the files docs/examples/*.rs and the binaries of `EXAMPLES` (each a [[bin]] of Cargo.toml)"
    );
}

#[test]
fn every_example_succeeds_without_a_word_on_its_standard_error() {
    for (name, binary) in EXAMPLES {
        let output = Command::new(binary)
            .output()
            .unwrap_or_else(|e| panic!("the example {name} starts: {e}"));
        let stderr = String::from_utf8(output.stderr).expect("the standard error is UTF-8");
        let stdout = String::from_utf8(output.stdout).expect("the standard output is UTF-8");
        assert!(
            output.status.success() && stderr.is_empty(),
            "the example {name}: {}\n{stderr}{stdout}",
            output.status
        );
    }
}
