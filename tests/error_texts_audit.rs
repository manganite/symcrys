//! Every reason of [`Error::InvalidInput`] and every expectation of [`Error::Parse`] a caller
//! meets, with the full text of the error: every error names the public method the caller
//! called; a reason says what is wrong and how to pass the input, an expectation what is
//! read; besides the operation, a text names values and the crate's concepts, not items of Rust.

#[path = "../src/error/tests/items_of_rust.rs"]
mod items_of_rust;

use std::fmt::Debug;
use std::str::FromStr;

use symcrys::crystal_classes::{
    CrystalClass, CrystalFamily, CrystalFormType, CrystalSystem, Eigensymmetry, HhlCondition,
};
use symcrys::frieze_groups::FriezeGroup;
use symcrys::lattices::{
    AxialSystem, BravaisLattice, CellAngle, CellChoice, CellParameter, CellParameters, LatticeCell,
    LatticeSystem, OrthorhombicSetting, PlaneBravaisLattice, PlaneCellParameters,
    PlaneLatticeSystem, RhombohedralSetting, UniqueAxis,
};
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::{LineCrystalFormType, LinePointGroup};
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::{
    PlaneCrystalFamily, PlaneCrystalFormType, PlaneCrystalSystem, PlanePointGroup,
};
use symcrys::{
    AffineOp, CoordinateChange, Coordinates, Hkil, Hkl, IntrinsicSymmetry, Magnetic,
    MagneticTensorProperty, Matrix, NonMagnetic, OperationDescription, PointOp, Rational, Setting,
    SettingQuery, SymbolicDirection, SymbolicIndex, SymbolicIndices, Tensor, TensorKind,
    TensorProperty, TensorRank, TensorSpec, TimeParity, Tolerance, Uvtw, Uvw, Vector, Voigt,
    VoigtFactor, WyckoffDistanceOptions,
};

/// The text of the error of `result`.
fn text<T: Debug>(result: Result<T, symcrys::Error>) -> String {
    result.expect_err("the input is refused").to_string()
}

/// The text of the error of reading `input` as a `T`.
fn read<T: FromStr<Err = symcrys::Error> + Debug>(input: &str) -> String {
    text(input.parse::<T>())
}

/// A text without the operation it begins with, a path `Type::method` before the first `: `, and
/// without the input of the caller that follows the operation, quoted as by `Debug`: what it says
/// in its own words; `None` for a text that does not begin with an operation, which every error
/// names.
fn own_words(text: &str) -> Option<&str> {
    let (head, text) = text.split_once(": ")?;
    let path = head.contains("::")
        && head
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':');
    if !path {
        return None;
    }
    if let Some(quoted) = text.strip_prefix('"') {
        let mut escaped = false;
        for (i, c) in quoted.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => return Some(&quoted[i + 1..]),
                _ => {}
            }
        }
    }
    Some(text)
}

/// Each actual text equals the expected one and names no item of Rust in its own words; every
/// difference is reported.
fn check(cases: &[(String, &str)]) {
    let wrong: Vec<String> = cases
        .iter()
        .filter(|(actual, expected)| actual != expected)
        .map(|(actual, expected)| format!("expected: {expected}\n  actual: {actual}"))
        .chain(cases.iter().filter_map(|(actual, _)| {
            let Some(own) = own_words(actual) else {
                return Some(format!("no operation at the beginning of: {actual}"));
            };
            let items = items_of_rust::items_of_rust(own);
            (!items.is_empty()).then(|| format!("items of Rust {items:?} in: {actual}"))
        }))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn r(n: i64) -> Rational {
    Rational::try_from(n).expect("a small integer")
}

#[test]
fn the_texts_of_cells_say_what_is_wrong_and_how_to_pass_it() {
    // The texts give the bound of a degenerate cell as its value.
    assert_eq!(
        format!("{:e}", symcrys::tolerances::FLAT_CELL_RATIO),
        "1e-6"
    );
    let cases = [
        (
            text(
                CellParameters {
                    a: 0.0,
                    b: 1.0,
                    c: 1.0,
                    alpha: 90.0,
                    beta: 90.0,
                    gamma: 90.0,
                }
                .lattice_basis(),
            ),
            "CellParameters::lattice_basis: an edge length is not above 0: pass positive edge \
             lengths",
        ),
        // An angle of 180°, outside (0°, 180°).
        (
            text(
                CellParameters {
                    a: 1.0,
                    b: 1.0,
                    c: 1.0,
                    alpha: 90.0,
                    beta: 90.0,
                    gamma: 180.0,
                }
                .lattice_basis(),
            ),
            "CellParameters::lattice_basis: the angles give no cell: each must lie between 0° and \
             180°, and V/(abc) = √(1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ) above 1e-6, at \
             or below which a cell is degenerate; pass the angles of a cell that is not degenerate",
        ),
        // Three angles of 120° put the edges in one plane: V/(abc) = 0.
        (
            text(
                CellParameters {
                    a: 1.0,
                    b: 1.0,
                    c: 1.0,
                    alpha: 120.0,
                    beta: 120.0,
                    gamma: 120.0,
                }
                .lattice_basis(),
            ),
            "CellParameters::lattice_basis: the angles give no cell: each must lie between 0° and \
             180°, and V/(abc) = √(1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ) above 1e-6, at \
             or below which a cell is degenerate; pass the angles of a cell that is not degenerate",
        ),
        (
            text(
                PlaneCellParameters {
                    a: 1.0,
                    b: 1.0,
                    gamma: 0.0,
                }
                .lattice_basis(),
            ),
            "PlaneCellParameters::lattice_basis: the angle gives no cell: γ must lie between 0° \
             and 180°, and sin γ above 1e-6, at or below which a cell is degenerate; pass the \
             angle of a cell that is not degenerate",
        ),
        (
            text(CellChoice::try_from(4)),
            "CellChoice::try_from: the number is no cell choice: pass 1, 2 or 3",
        ),
        (
            text(LatticeCell::AP.change_to(LatticeCell::CP)),
            "LatticeCell::change_to: the two cells are cells of different Bravais lattices, and a \
             change between cells is defined only for cells of one lattice: pass two cells of one \
             Bravais lattice",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_the_vocabulary_of_cells_list_what_is_read() {
    let cases = [
        (
            read::<BravaisLattice>("xP"),
            "BravaisLattice::from_str: \"xP\" is not a Bravais lattice: aP, mP, mS, oP, oS, oI, \
             oF, tP, tI, hP, hR, cP, cI or cF",
        ),
        (
            read::<PlaneBravaisLattice>("xp"),
            "PlaneBravaisLattice::from_str: \"xp\" is not a Bravais lattice of the plane: mp, op, \
             oc, tp or hp",
        ),
        (
            read::<AxialSystem>("hexagonal"),
            "AxialSystem::from_str: \"hexagonal\" is not an axial system: hexagonal axes or \
             rhombohedral axes",
        ),
        (
            read::<LatticeSystem>("trigonal"),
            "LatticeSystem::from_str: \"trigonal\" is not a lattice system: triclinic, \
             monoclinic, orthorhombic, tetragonal, hexagonal, rhombohedral or cubic",
        ),
        (
            read::<PlaneLatticeSystem>("monoclinic"),
            "PlaneLatticeSystem::from_str: \"monoclinic\" is not a lattice system of the plane: \
             oblique, rectangular, square or hexagonal",
        ),
        (
            read::<CrystalSystem>("rhombohedral"),
            "CrystalSystem::from_str: \"rhombohedral\" is not a crystal system: triclinic, \
             monoclinic, orthorhombic, tetragonal, trigonal, hexagonal or cubic",
        ),
        (
            read::<PlaneCrystalSystem>("orthorhombic"),
            "PlaneCrystalSystem::from_str: \"orthorhombic\" is not a crystal system of the \
             plane: oblique, rectangular, square or hexagonal",
        ),
        (
            read::<CrystalFamily>("trigonal"),
            "CrystalFamily::from_str: \"trigonal\" is not a crystal family: triclinic, \
             monoclinic, orthorhombic, tetragonal, hexagonal or cubic",
        ),
        (
            read::<PlaneCrystalFamily>("cubic"),
            "PlaneCrystalFamily::from_str: \"cubic\" is not a crystal family of the plane: \
             oblique, rectangular, square or hexagonal",
        ),
        (
            read::<UniqueAxis>("d"),
            "UniqueAxis::from_str: \"d\" is not a unique axis: a, b or c",
        ),
        (
            read::<CellChoice>("4"),
            "CellChoice::from_str: \"4\" is not a cell choice: 1, 2 or 3",
        ),
        (
            read::<OrthorhombicSetting>("abd"),
            "OrthorhombicSetting::from_str: \"abd\" is not an orthorhombic setting: abc, ba-c, \
             cab, -cba, bca or a-cb",
        ),
        (
            read::<RhombohedralSetting>("inverse"),
            "RhombohedralSetting::from_str: \"inverse\" is not a setting of a rhombohedral \
             lattice: obverse or reverse",
        ),
        (
            read::<CellParameter>("d"),
            "CellParameter::from_str: \"d\" is not a cell parameter: a, b, c, α (alpha), β (beta) \
             or γ (gamma)",
        ),
        (
            read::<CellAngle>("a"),
            "CellAngle::from_str: \"a\" is not an angle of a cell: α (alpha), β (beta) or γ \
             (gamma)",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_indices_say_what_is_wrong_and_how_to_pass_it() {
    let cases = [
        (
            text(Hkil::new([1, 0, 0, 0])),
            "Hkil::new: the third index i is not −(h + k): pass i = −(h + k)",
        ),
        (
            text(Uvtw::new([1, 0, 0, 0])),
            "Uvtw::new: the third index t is not −(u + v): pass t = −(u + v)",
        ),
        (
            text("h,k,h,l".parse::<SymbolicIndices<3>>()),
            "SymbolicIndices::from_str: the third index, i of hexagonal axes, is not the negative \
             sum of the first two: pass that sum, such as -2h after h,h, or i after h,k",
        ),
        (
            text(
                "h,k,l"
                    .parse::<SymbolicIndices<3>>()
                    .unwrap()
                    .substitute(Hkl([0, 0, 0])),
            ),
            "SymbolicIndices::substitute: the values make every index zero, and indices that are \
             all zero name no face or edge: pass values that leave an index not zero",
        ),
        (
            read::<Hkl<3>>("(1)"),
            "Hkl::from_str: \"(1)\" is not one Miller index per axis (3 in all) in (), such as \
             (1-10) or (10,-1,0)",
        ),
        (
            read::<Uvw<3>>("[1]"),
            "Uvw::from_str: \"[1]\" is not one index of a lattice direction per axis (3 in all) in \
             [], such as [1-10] or [10,-1,0]",
        ),
        (
            read::<Hkl<2>>("(1)"),
            "Hkl::from_str: \"(1)\" is not one Miller index per axis (2 in all) in (), such as \
             (1-1) or (10,-1)",
        ),
        (
            read::<Uvw<2>>("[1]"),
            "Uvw::from_str: \"[1]\" is not one index of a lattice direction per axis (2 in all) in \
             [], such as [1-1] or [10,-1]",
        ),
        (
            read::<Hkl<1>>("(1,1)"),
            "Hkl::from_str: \"(1,1)\" is not one Miller index per axis (1 in all) in (), such as \
             (1) or (10)",
        ),
        (
            read::<Uvw<1>>("[1,1]"),
            "Uvw::from_str: \"[1,1]\" is not one index of a lattice direction per axis (1 in all) \
             in [], such as [1] or [10]",
        ),
        (
            read::<Hkil>("(100)"),
            "Hkil::from_str: \"(100)\" is not four Bravais–Miller indices of a face in (), such as \
             (1-100) or (10,-10,0,0)",
        ),
        (
            read::<Uvtw>("[100]"),
            "Uvtw::from_str: \"[100]\" is not four Bravais–Miller indices of a direction in [], \
             such as [2-1-10] or [20,-10,-10,0]",
        ),
        (
            read::<SymbolicIndex<3>>("x"),
            "SymbolicIndex::from_str: \"x\" is not a Miller index in the letters hkl and i = −(h + \
             k), such as h, -2h, 0 or 2k-h",
        ),
        (
            read::<SymbolicIndex<1>>("k"),
            "SymbolicIndex::from_str: \"k\" is not a Miller index in the letter h, such as h, -2h \
             or 0; k is no letter of dimension 1",
        ),
        (
            read::<SymbolicIndices<3>>("hk"),
            "SymbolicIndices::from_str: \"hk\" is not one Miller index for each of the letters \
             hkl, separated by commas, or with hexagonal axes i = −(h + k) third, such as h,k,l or \
             h,k,i,l",
        ),
        (
            read::<SymbolicIndices<2>>("hkl"),
            "SymbolicIndices::from_str: \"hkl\" is not one Miller index for each of the letters \
             hk, separated by commas, or with hexagonal axes i = −(h + k) third, such as h,k or \
             h,k,i",
        ),
        (
            read::<SymbolicIndices<1>>("hk"),
            "SymbolicIndices::from_str: \"hk\" is not one Miller index for each of the letters h, \
             separated by commas where there are several, such as h or -2h",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_directions_in_letters_say_what_is_wrong_and_how_to_pass_it() {
    let cases = [
        (
            text(
                "[u,2u,w]"
                    .parse::<SymbolicDirection<3>>()
                    .unwrap()
                    .substitute(Uvw([0, 1, 0])),
            ),
            "SymbolicDirection::substitute: the values make every index zero, and indices that are \
             all zero name no direction: pass values that leave an index not zero",
        ),
        (
            read::<SymbolicDirection<3>>("[u,v]"),
            "SymbolicDirection::from_str: \"[u,v]\" is not one index per axis (3 in all) in [], in \
             letters (u, v, w) or all of them numbers, such as [u,v,w] or [100]",
        ),
        (
            read::<SymbolicDirection<3>>("[1,v,w]"),
            "SymbolicDirection::from_str: \"[1,v,w]\" is not one index per axis (3 in all) in [], in \
             letters (u, v, w) or all of them numbers, such as [u,v,w] or [100]; 1 holds a \
             number other than 0, which does not stand beside letters: write every index in letters \
             or as 0, or every one as a number",
        ),
        (
            read::<SymbolicDirection<3>>("[-0,1,0]"),
            "SymbolicDirection::from_str: \"[-0,1,0]\" is not one index per axis (3 in all) in [], in \
             letters (u, v, w) or all of them numbers, such as [u,v,w] or [100]; an index 0 has no \
             sign: write 0",
        ),
        (
            read::<SymbolicDirection<2>>("[u,w]"),
            "SymbolicDirection::from_str: \"[u,w]\" is not one index per axis (2 in all) in [], in \
             letters (u, v) or all of them numbers, such as [u,v] or [10]; w is no letter of \
             dimension 2",
        ),
        (
            read::<SymbolicDirection<1>>("[u,v]"),
            "SymbolicDirection::from_str: \"[u,v]\" is not one index per axis (1 in all) in [], in \
             letters (u) or all of them numbers, such as [u] or [1]",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_settings_say_what_is_wrong_and_how_to_pass_it() {
    let cases = [
        (
            text(
                CrystalClass::_32
                    .setting_with(SettingQuery::new().axes(AxialSystem::Hexagonal).symbol("2")),
            ),
            "CrystalClass::setting_with: \"2\" is not the symbol of a setting of 32",
        ),
        (
            text(CrystalClass::_2.setting_with(SettingQuery::new().axes(AxialSystem::Hexagonal))),
            "CrystalClass::setting_with: the choice of axes exists for the trigonal and hexagonal \
             groups only: leave it out for this group",
        ),
        (
            text(CrystalClass::_4.setting_with(SettingQuery::new().unique_axis(UniqueAxis::B))),
            "CrystalClass::setting_with: the choice of a unique axis exists for the monoclinic \
             groups only: leave it out for this group",
        ),
        (
            text(
                CrystalClass::_6.setting_with(SettingQuery::new().axes(AxialSystem::Rhombohedral)),
            ),
            "CrystalClass::setting_with: no setting of the group meets the choice: pass the axes \
             or the unique axis of one of its settings, which the list of its settings gives",
        ),
        (
            text(
                CrystalClass::_32.setting_with(
                    SettingQuery::new()
                        .symbol("321")
                        .axes(AxialSystem::Rhombohedral),
                ),
            ),
            "CrystalClass::setting_with: \"321\" is not the symbol of a setting of 32 with \
             rhombohedral axes",
        ),
        (
            read::<Setting<CrystalClass>>("D3"),
            "Setting::from_str: \"D3\" is not the symbol of a setting: a Schoenflies symbol names \
             a group but none of its settings; write the Hermann–Mauguin symbol of the setting",
        ),
        (
            read::<Setting<CrystalClass>>("5"),
            "Setting::from_str: \"5\" is not the symbol of a crystal class",
        ),
        (
            read::<Setting<CrystalClass>>("32, monoclinic axes"),
            "Setting::from_str: \"32, monoclinic axes\" is not a symbol, and after a comma a \
             qualifier of the family: hexagonal axes, rhombohedral axes, unique axis a, unique \
             axis b or unique axis c",
        ),
        (
            read::<Setting<PlaneGroup>>("p2, axes"),
            "Setting::from_str: \"p2, axes\" is not the symbol of a setting without a qualifier: \
             the family has none",
        ),
    ];
    check(&cases);
}

#[test]
fn the_text_of_a_tolerance_without_a_lattice_basis_says_what_to_pass() {
    check(&[(
        text(PlaneGroup::P2.standard_setting().wyckoff_distances_with(
            Vector::new([0.1, 0.2]),
            WyckoffDistanceOptions::default().tolerance(Tolerance::default()),
        )),
        "Setting::wyckoff_distances_with: no lattice basis is given, and the tolerance says \
             only how closely the cell of a basis must have the symmetry of the group: pass a \
             lattice basis too, or leave the tolerance out",
    )]);
}

#[test]
fn the_texts_that_refuse_shubnikov_symbols_say_what_to_write() {
    let cases = [
        (
            read::<MagneticPointGroup>("6\u{305}"),
            "MagneticPointGroup::from_str: \"6\u{305}\" is not a symbol of one group: it is -3 in \
             Shubnikov's notation and -6 in Hermann–Mauguin's; write the symbol -3 or -6",
        ),
        (
            read::<CrystalClass>("2\u{305}"),
            "CrystalClass::from_str: \"2\u{305}\" is not a Hermann–Mauguin symbol: it is -1 in \
             Shubnikov's notation, which is written but not read; write the symbol -1",
        ),
        (
            read::<CrystalClass>("\\bar{6}"),
            "CrystalClass::from_str: \"\\\\bar{6}\" is not a symbol of one group: it is -3 in \
             Shubnikov's notation and -6 in Hermann–Mauguin's; write the symbol -3 or -6",
        ),
        (
            read::<Setting<CrystalClass>>("6\u{305}, rhombohedral axes"),
            "Setting::from_str: \"6\u{305}, rhombohedral axes\" is not a symbol of one group: it \
             is -3 in Shubnikov's notation and -6 in Hermann–Mauguin's; write the symbol -3 or -6",
        ),
        (
            read::<CrystalClass>("4:2"),
            "CrystalClass::from_str: \"4:2\" is not a Hermann–Mauguin symbol: it is 422 in \
             Shubnikov's notation, which is written but not read; write the symbol 422",
        ),
        (
            read::<CrystalClass>("4:5"),
            "CrystalClass::from_str: \"4:5\" is not a Hermann–Mauguin symbol: an underline, a \
             colon and a middle dot belong to Shubnikov's notation, which is written but not read; \
             write the symbol of a crystal class in Hermann–Mauguin's",
        ),
        (
            read::<MagneticPointGroup>("6\u{305}\u{332}"),
            "MagneticPointGroup::from_str: \"6\u{305}\u{332}\" is not a Hermann–Mauguin symbol: \
             it is -3' in Shubnikov's notation, which is written but not read; write the symbol \
             -3'",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_operations_say_what_is_wrong_and_how_to_pass_it() {
    let quarter = PointOp::new(Matrix::new([[0, -1], [1, 0]]), (), NonMagnetic).unwrap();
    // P = diag(2, 1) carries the quarter turn to entries 1/2 and 2.
    let doubling = CoordinateChange::new(
        Matrix::new([[r(2), r(0)], [r(0), r(1)]]),
        Vector::new([r(0), r(0)]),
    )
    .unwrap();
    // A shear of determinant 1, of infinite order.
    let shear = AffineOp::new(
        Matrix::new([[1, 1], [0, 1]]),
        Vector::new([r(0), r(0)]),
        NonMagnetic,
    )
    .unwrap();
    let cases = [
        (
            text(
                AffineOp::new(
                    Matrix::new([[0, -1], [1, 0]]),
                    Vector::new([r(0), r(0)]),
                    NonMagnetic,
                )
                .unwrap()
                .transformed(&doubling),
            ),
            "AffineOp::transformed: in the new basis the linear part has entries that are no \
             integers, so that the operation does not keep the lattice of the new basis vectors; \
             pass a P for which P⁻¹WP is an integer matrix",
        ),
        (
            text(quarter.transformed(&doubling)),
            "PointOp::transformed: in the new basis the linear part has entries that are no \
             integers, so that the operation does not keep the lattice of the new basis vectors; \
             pass a P for which P⁻¹WP is an integer matrix",
        ),
        (
            text(shear.describe()),
            "AffineOp::describe: the matrix is no operation of a crystallographic point group, \
             which is a rotation of order 1, 2, 3, 4 or 6 or the product of one with a reflection: \
             pass such a matrix",
        ),
        (
            text(
                PlaneGroup::P4
                    .standard_setting()
                    .symmetry_elements_in(Vector::new([r(1), r(0)]), Vector::new([r(0), r(1)])),
            ),
            "Setting::symmetry_elements_in: the box is empty: its lower corner lies above its \
             upper corner in a coordinate; pass the corners in order",
        ),
        (
            read::<Rational>("1/x"),
            "Rational::from_str: \"1/x\" is not an integer n or a fraction n/d of integers",
        ),
        (
            read::<Coordinates<1>>("x,y"),
            "Coordinates::from_str: \"x,y\" is not one coordinate for each of the parameters \
                                         x, each a sum of terms in them and a constant, separated \
                                         by commas where there are several, such as -x+1/2",
        ),
        (
            read::<Coordinates<2>>("x"),
            "Coordinates::from_str: \"x\" is not one coordinate for each of the parameters x, \
                                       y, each a sum of terms in them and a constant, separated by \
                                       commas where there are several, such as -x+1/2,y",
        ),
        (
            read::<Coordinates<3>>("x,y"),
            "Coordinates::from_str: \"x,y\" is not one coordinate for each of the parameters x, y, \
             z, each a sum of terms in them and a constant, separated by commas where there are \
             several, such as -x+1/2,y,z",
        ),
        (
            read::<OperationDescription<3>>("5"),
            "OperationDescription::from_str: \"5\" is not a Seitz symbol of a point operation of \
             dimension 3, such as 1, 1' or m_100",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_linear_forms_and_indices_say_what_is_wrong() {
    // A letter or the constant twice, a coefficient that is zero, a letter of another dimension,
    // and digits side by side with a leading zero read as a single index of a line.
    let cases = [
        (
            read::<SymbolicIndex<3>>("2k-h+k"),
            "SymbolicIndex::from_str: \"2k-h+k\" is not a Miller index in the letters hkl and i = \
             −(h + k), such as h, -2h, 0 or 2k-h; k stands twice in 2k-h+k, where each letter \
             stands once: write it once, with the sum of its coefficients, or leave it out \
             where the sum is zero",
        ),
        (
            read::<SymbolicIndices<2>>("h,k,1+i-1"),
            "SymbolicIndices::from_str: \"h,k,1+i-1\" is not one Miller index for each of the \
             letters hk, separated by commas, or with hexagonal axes i = −(h + k) third, such as \
             h,k or h,k,i; 1+i-1 has two constants, where there is one at most: write their \
             sum, or none where the sum is zero",
        ),
        (
            read::<Uvw<1>>("[001]"),
            "Uvw::from_str: \"[001]\" is not one index of a lattice direction per axis (1 in all) \
             in [], such as [1] or [10]; an index of several digits does not begin with 0, and \
             001 are 3 indices of one digit each",
        ),
        (
            read::<OperationDescription<1>>("m_001"),
            "OperationDescription::from_str: \"m_001\" is not a Seitz symbol of a point operation \
             of dimension 1, such as 1, 1' or m_1; an index of several digits does not begin with \
             0, and 001 are 3 indices of one digit each",
        ),
        (
            read::<Uvw<2>>("[1-0]"),
            "Uvw::from_str: \"[1-0]\" is not one index of a lattice direction per axis (2 in all) \
             in [], such as [1-1] or [10,-1]; an index 0 has no sign: write 0",
        ),
        (
            read::<Coordinates<2>>("x,z"),
            "Coordinates::from_str: \"x,z\" is not one coordinate for each of the parameters x, \
             y, each a sum of terms in them and a constant, separated by commas where there are \
             several, such as -x+1/2,y; z is no letter of dimension 2",
        ),
        (
            read::<Coordinates<1>>("0x+1/2"),
            "Coordinates::from_str: \"0x+1/2\" is not one coordinate for each of the parameters \
             x, each a sum of terms in them and a constant, separated by commas where there are \
             several, such as -x+1/2; 0x+1/2 has a coefficient that is zero: leave out its term, \
             and write a form that is zero as 0",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_operations_read_from_text_say_what_is_read() {
    let cases = [
        (
            read::<PointOp<3>>("x,y"),
            "SymOp::from_str: \"x,y\" is not an operation: the coordinates, without constant \
             terms, of the image of the point x, y, z, separated by commas where there are \
             several, such as -x,y,-z",
        ),
        (
            read::<AffineOp<1, Magnetic>>("x"),
            "SymOp::from_str: \"x\" is not an operation of a magnetic group: the coordinates of \
             the image of the point x, separated by commas where there are several, then in \
             brackets the image of the magnetic moment u, such as -x+1/2 [u] or -x+1/2 [-u]; or \
             the coordinates followed by a last entry +1 or -1 for time reversal, such as \
             -x+1/2,-1",
        ),
        (
            read::<AffineOp<3>>("-x,y,-z [u,-v,w]"),
            "SymOp::from_str: \"-x,y,-z [u,-v,w]\" is not an operation of a group without time \
             reversal, which has no magnetic moment and no entry for time reversal: the \
             coordinates alone, such as -x,y,-z+1/2",
        ),
        (
            read::<PointOp<3>>("x+1/2,y,z"),
            "SymOp::from_str: \"x+1/2,y,z\" is not a point operation, which has no translation: \
             the coordinates without constant terms, such as -x,y,-z",
        ),
        (
            read::<PointOp<3>>("y-x+y,x,z"),
            "SymOp::from_str: \"y-x+y,x,z\" is not an operation: the coordinates, without \
             constant terms, of the image of the point x, y, z, separated by commas where there \
             are several, such as -x,y,-z; y stands twice in y-x+y, where each letter stands \
             once: write it once, with the sum of its coefficients, or leave it out where the \
             sum is zero",
        ),
        (
            read::<PointOp<3, Magnetic>>("-x,y,-z [u,v,w]"),
            "SymOp::from_str: \"-x,y,-z [u,v,w]\" is not an operation whose magnetic moment, an \
             axial time-odd vector, is carried by W times its determinant without time reversal \
             and by minus that with it: after -x,y,-z the moment is [-u,v,-w] or [u,-v,w]",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_tensors_say_what_is_wrong_and_how_to_pass_it() {
    let general = TensorSpec::new(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::General,
    )
    .unwrap();
    let symmetric = TensorSpec::new(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::TotallySymmetric,
    )
    .unwrap();
    let one_pair = TensorSpec::new(
        TensorRank::Four,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricFirstPair,
    )
    .unwrap();
    let cases = [
        // A rank-4 tensor with one symmetric pair has no Voigt form.
        (
            text(
                Tensor::<3>::new(one_pair, vec![0.0; 81])
                    .unwrap()
                    .to_voigt(&[VoigtFactor::One, VoigtFactor::One]),
            ),
            "Tensor::to_voigt: Voigt's notation does not contract the specification: it applies at \
             rank 2 symmetric, rank 3 symmetric in one pair or totally, rank 4 symmetric in both \
             pairs or totally; pass such a specification",
        ),
        (
            text(TensorRank::try_from(5)),
            "TensorRank::try_from: symcrys has tensors of 0 to 4 indices: pass a rank of 0 to 4",
        ),
        (
            text(TensorSpec::new(
                TensorRank::One,
                TensorKind::Polar,
                IntrinsicSymmetry::Antisymmetric,
            )),
            "TensorSpec::new: the intrinsic symmetry does not apply at the rank: a symmetric pair \
             or total symmetry needs rank 2 or more, symmetric pairs rank 4, antisymmetry rank 2; \
             pass one that applies",
        ),
        (
            text(Tensor::<3>::new(general, vec![0.0; 3])),
            "Tensor::new: the number of components is not Nⁿ for a tensor of rank n in N \
             dimensions: pass all Nⁿ of them, the first index the slowest",
        ),
        (
            text(
                Tensor::<3>::new(general, vec![0.0; 9])
                    .unwrap()
                    .to_voigt(&[VoigtFactor::One]),
            ),
            "Tensor::to_voigt: Voigt's notation does not contract the specification: it applies at \
             rank 2 symmetric, rank 3 symmetric in one pair or totally, rank 4 symmetric in both \
             pairs or totally; pass such a specification",
        ),
        (
            text(
                Tensor::<3>::new(symmetric, vec![0.0; 9])
                    .unwrap()
                    .to_voigt(&[]),
            ),
            "Tensor::to_voigt: the number of factors is not the number of pairs of indices that \
             Voigt's notation contracts, one at rank 2 and 3 and two at rank 4: pass one factor \
             for rank 2 and 3, two for rank 4",
        ),
        (
            text(Tensor::<3>::read_voigt(
                symmetric,
                &Voigt::SixBySix([[0.0; 6]; 6]),
                &[VoigtFactor::One],
            )),
            "Tensor::read_voigt: the shape of the Voigt array is not that of the specification: \
             pass 6 entries for rank 2, 3 × 6 or 6 × 3 for rank 3 (symmetric in the last or the \
             first pair), 6 × 6 for rank 4",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_the_names_of_tensors_list_what_is_read() {
    let cases = [
        (
            read::<TensorKind>("x"),
            "TensorKind::from_str: \"x\" is not a kind of tensor: polar or axial",
        ),
        (
            read::<TimeParity>("x"),
            "TimeParity::from_str: \"x\" is not a parity under time reversal: even or odd",
        ),
        (
            read::<IntrinsicSymmetry>("x"),
            "IntrinsicSymmetry::from_str: \"x\" is not an intrinsic symmetry: general, \
             symmetric first pair, symmetric last pair, totally symmetric, antisymmetric, \
             symmetric pairs or symmetric pairs exchangeable",
        ),
        (
            read::<TensorProperty>("x"),
            "TensorProperty::from_str: \"x\" is not a time-even tensor property: pyroelectric, \
             ferroaxial, gyrotropic or piezoelectric",
        ),
        (
            read::<MagneticTensorProperty>("x"),
            "MagneticTensorProperty::from_str: \"x\" is not a tensor property: pyroelectric, \
             ferroaxial, gyrotropic, piezoelectric, ferrotoroidic, ferromagnetic, magnetoelectric \
             or piezomagnetic",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_crystal_forms_list_what_is_read() {
    let cases = [
        (
            read::<CrystalFormType>("prism"),
            "CrystalFormType::from_str: \"prism\" is not the name of a type of crystal form, such \
             as tetragonal prism",
        ),
        (
            read::<PlaneCrystalFormType>("prism"),
            "PlaneCrystalFormType::from_str: \"prism\" is not a type of edge form: single edge, \
             pair of parallel edges, pair of edges, rhomb, square, ditetragon, trigon, ditrigon, \
             hexagon or dihexagon",
        ),
        (
            read::<LineCrystalFormType>("prism"),
            "LineCrystalFormType::from_str: \"prism\" is not a type of crystal form of the line: \
             pedion or pinacoid",
        ),
        (
            read::<Eigensymmetry>("∞"),
            "Eigensymmetry::from_str: \"∞\" is not an eigensymmetry: ∞m, ∞/mm or the symbol of a \
             crystal class",
        ),
        (
            read::<HhlCondition>("|h|=|l|"),
            "HhlCondition::from_str: \"|h|=|l|\" is not a condition on the indices of (hhl): \
             |h|<|l| or |h|>|l|",
        ),
    ];
    check(&cases);
}

#[test]
fn the_texts_of_the_families_list_what_is_read() {
    let cases = [
        (
            read::<CrystalClass>("5"),
            "CrystalClass::from_str: \"5\" is not the symbol of a crystal class",
        ),
        (
            read::<MagneticPointGroup>("5"),
            "MagneticPointGroup::from_str: \"5\" is not the symbol of a magnetic point group",
        ),
        (
            read::<BlackWhitePointGroup>("4"),
            "BlackWhitePointGroup::from_str: \"4\" is not the symbol of a black-and-white point \
             group",
        ),
        (
            read::<PlaneGroup>("p5"),
            "PlaneGroup::from_str: \"p5\" is not the symbol of a plane group: its lattice letter \
             lower case, then the full or short symbol (p2mg, p 2 m g, pm), or a short symbol of \
             1952 (pmg)",
        ),
        (
            read::<PlanePointGroup>("5"),
            "PlanePointGroup::from_str: \"5\" is not the symbol of a plane point group or of a \
             setting of one, without a lattice letter (2mm, 3m, 3m1, 31m)",
        ),
        (
            read::<FriezeGroup>("p5"),
            "FriezeGroup::from_str: \"p5\" is not the symbol of a frieze group in the setting \
             (ab): the lattice letter p, or pa, then the rotation and the characters of [10] and \
             [01] (p1, p211, p1m1, p11m, p11g, p2mm, p2mg; p 2 m g, pa2mg), or p2, in common \
             use for p211",
        ),
        (
            read::<LinePointGroup>("2"),
            "LinePointGroup::from_str: \"2\" is not the symbol of a point group of one dimension: \
             1, or m, which is also written -1",
        ),
        (
            read::<LineGroup>("p2"),
            "LineGroup::from_str: \"p2\" is not the symbol of a line group: p1, or pm, which is \
             also written p-1",
        ),
    ];
    check(&cases);
}

#[test]
fn the_examples_of_a_seitz_symbol_are_read_in_every_dimension() {
    fn examples<const N: usize>() {
        let text = read::<OperationDescription<N>>("5");
        let list = text
            .split_once("such as ")
            .expect("the text gives examples")
            .1;
        for example in list.split(", ").flat_map(|part| part.split(" or ")) {
            assert!(
                example.parse::<OperationDescription<N>>().is_ok(),
                "{example} in dimension {N}"
            );
        }
    }
    examples::<1>();
    examples::<2>();
    examples::<3>();
}

/// The operation of an error, of the variants these cases meet.
fn operation<T: Debug>(result: Result<T, symcrys::Error>) -> &'static str {
    match result.expect_err("the input is refused") {
        symcrys::Error::Overflow { operation }
        | symcrys::Error::Singular { operation }
        | symcrys::Error::InvalidInput { operation, .. } => operation,
        other => panic!("a variant the cases do not meet: {other:?}"),
    }
}

#[test]
fn an_error_names_the_method_the_caller_called_not_one_it_calls_inside() {
    // The product of the linear parts overflows inside the composition.
    let shear = AffineOp::new(
        Matrix::new([[1, 1 << 62], [0, 1]]),
        Vector::new([r(0), r(0)]),
        NonMagnetic,
    )
    .unwrap();
    assert_eq!(operation(shear.compose(&shear)), "SymOp::compose");
    // Reading builds the indices with `Hkil::new`.
    assert_eq!(operation("(1000)".parse::<Hkil>()), "Hkil::from_str");
    // The conversion builds the lattice with `CellParameters::lattice_basis`.
    let flat = CellParameters {
        a: 0.0,
        b: 1.0,
        c: 1.0,
        alpha: 90.0,
        beta: 90.0,
        gamma: 90.0,
    };
    assert_eq!(
        operation(symcrys::lattices::LatticeBasis::try_from(flat)),
        "LatticeBasis::try_from"
    );
    // The change of basis is built with `CoordinateChange::new`, which inverts P.
    let singular = Matrix::new([[r(1), r(1)], [r(1), r(1)]]);
    assert_eq!(
        operation(CoordinateChange::from_linear(singular)),
        "CoordinateChange::from_linear"
    );
    // The operation of the composed changes is the composition, whatever overflows inside.
    let big = CoordinateChange::from_linear(Matrix::new([
        [Rational::try_from(1_i64 << 62).unwrap(), r(0)],
        [r(0), r(1)],
    ]))
    .unwrap();
    assert_eq!(operation(big.then(&big)), "CoordinateChange::then");
}

#[test]
fn the_texts_of_the_kinds_of_operations_and_elements_of_the_senses_and_of_the_cells() {
    use symcrys::lattices::{HexagonalCell, TripleHexagonalCell};
    use symcrys::{AffineOperationKind, OperationKind, Sense, SymmetryElementKind};
    let cases = [
        (
            read::<Sense>("+"),
            "Sense::from_str: \"+\" is not a sense of rotation: positive or negative",
        ),
        (
            read::<TripleHexagonalCell>("R4"),
            "TripleHexagonalCell::from_str: \"R4\" is not a triple hexagonal cell: R1, R2 or R3",
        ),
        (
            read::<HexagonalCell>("R1"),
            "HexagonalCell::from_str: \"R1\" is not a cell of an hP lattice: conventional, C1, \
             C2, C3, H1, H2, H3, D1 or D2",
        ),
        (
            read::<OperationKind>("translation"),
            "OperationKind::from_str: \"translation\" is not a kind of point operation: identity, \
             inversion, rotation, rotoinversion or reflection",
        ),
        (
            read::<AffineOperationKind>("screw_rotation"),
            "AffineOperationKind::from_str: \"screw_rotation\" is not a kind of operation: \
             identity, translation, rotation, screw rotation, inversion, rotoinversion, \
             reflection or glide reflection",
        ),
        (
            read::<SymmetryElementKind>("mirror axis"),
            "SymmetryElementKind::from_str: \"mirror axis\" is not a kind of symmetry element: \
             mirror, glide, rotation, screw, rotoinversion or inversion centre",
        ),
    ];
    check(&cases);
}
