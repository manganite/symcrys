//! The vocabulary of lattices and cells (`crates/MAPPING.md`, the module `lattices`): the
//! enumerations of rule E by the names of their variants, the cells of the Bravais lattices of rule
//! D as objects told apart by `kind`, and their functions, each the crate's.

use serde::Serialize;
use symcrys::lattices::{
    AxialSystem, BodyCentredTetragonalCell, BravaisLattice, CellAngle, CellChoice, CellParameter,
    CentredCubicCell, CentredOrthorhombicCell, HexagonalCell, LatticeCell, LatticeSystem,
    MonoclinicCell, OrthorhombicSetting, PlaneBravaisLattice, PlaneLatticeSystem,
    PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting, TripleHexagonalCell,
    UniqueAxis,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{integers_result, rationals_result};
use crate::boundary::{Refusal, integer, to_js};
use crate::flat::Flat;
use crate::names::{
    Member, Named, compare_function, default_function, format_function, member, named,
    parse_function,
};
use crate::objects::Object;

named!(CellAngle { Alpha, Beta, Gamma });
named!(CellParameter {
    A,
    B,
    C,
    Alpha,
    Beta,
    Gamma
});
named!(BravaisLattice {
    AP,
    MP,
    MS,
    OP,
    OS,
    OI,
    OF,
    TP,
    TI,
    HP,
    HR,
    CP,
    CI,
    CF
});
named!(PlaneBravaisLattice { Mp, Op, Oc, Tp, Hp });
named!(LatticeSystem {
    Triclinic,
    Monoclinic,
    Orthorhombic,
    Tetragonal,
    Hexagonal,
    Rhombohedral,
    Cubic
});
named!(PlaneLatticeSystem {
    Oblique,
    Rectangular,
    Square,
    Hexagonal
});
named!(CellChoice { One, Two, Three });
named!(UniqueAxis { A, B, C });
named!(OrthorhombicSetting {
    Abc,
    BaMinusC,
    Cab,
    MinusCba,
    Bca,
    AMinusCb
});
named!(RhombohedralSetting { Obverse, Reverse });
named!(AxialSystem {
    Hexagonal,
    Rhombohedral
});
named!(TripleHexagonalCell { R1, R2, R3 });
named!(PrimitiveTetragonalCell {
    Conventional,
    C1,
    C2
});
named!(BodyCentredTetragonalCell {
    Conventional,
    F1,
    F2,
    Primitive
});
named!(HexagonalCell {
    Conventional,
    C1,
    C2,
    C3,
    H1,
    H2,
    H3,
    D1,
    D2
});
named!(CentredCubicCell {
    Conventional,
    Primitive
});

format_function!(cell_angle_format, CellAngle, "CellAngle.format");
parse_function!(cell_angle_parse, CellAngle, "CellAngle.parse");
compare_function!(cell_angle_compare, CellAngle, "CellAngle.compare");
format_function!(cell_parameter_format, CellParameter, "CellParameter.format");
parse_function!(cell_parameter_parse, CellParameter, "CellParameter.parse");
compare_function!(
    cell_parameter_compare,
    CellParameter,
    "CellParameter.compare"
);
format_function!(
    bravais_lattice_format,
    BravaisLattice,
    "BravaisLattice.format"
);
parse_function!(
    bravais_lattice_parse,
    BravaisLattice,
    "BravaisLattice.parse"
);
format_function!(
    plane_bravais_lattice_format,
    PlaneBravaisLattice,
    "PlaneBravaisLattice.format"
);
parse_function!(
    plane_bravais_lattice_parse,
    PlaneBravaisLattice,
    "PlaneBravaisLattice.parse"
);
compare_function!(
    lattice_system_compare,
    LatticeSystem,
    "LatticeSystem.compare"
);
compare_function!(
    plane_lattice_system_compare,
    PlaneLatticeSystem,
    "PlaneLatticeSystem.compare"
);
format_function!(lattice_system_format, LatticeSystem, "LatticeSystem.format");
parse_function!(lattice_system_parse, LatticeSystem, "LatticeSystem.parse");
format_function!(
    plane_lattice_system_format,
    PlaneLatticeSystem,
    "PlaneLatticeSystem.format"
);
parse_function!(
    plane_lattice_system_parse,
    PlaneLatticeSystem,
    "PlaneLatticeSystem.parse"
);
format_function!(cell_choice_format, CellChoice, "CellChoice.format");
parse_function!(cell_choice_parse, CellChoice, "CellChoice.parse");
default_function!(cell_choice_default, CellChoice);
format_function!(axial_system_format, AxialSystem, "AxialSystem.format");
parse_function!(axial_system_parse, AxialSystem, "AxialSystem.parse");
format_function!(unique_axis_format, UniqueAxis, "UniqueAxis.format");
parse_function!(unique_axis_parse, UniqueAxis, "UniqueAxis.parse");
default_function!(unique_axis_default, UniqueAxis);
format_function!(
    orthorhombic_setting_format,
    OrthorhombicSetting,
    "OrthorhombicSetting.format"
);
parse_function!(
    orthorhombic_setting_parse,
    OrthorhombicSetting,
    "OrthorhombicSetting.parse"
);
default_function!(orthorhombic_setting_default, OrthorhombicSetting);
format_function!(
    rhombohedral_setting_format,
    RhombohedralSetting,
    "RhombohedralSetting.format"
);
parse_function!(
    rhombohedral_setting_parse,
    RhombohedralSetting,
    "RhombohedralSetting.parse"
);
default_function!(rhombohedral_setting_default, RhombohedralSetting);
default_function!(triple_hexagonal_cell_default, TripleHexagonalCell);
default_function!(primitive_tetragonal_cell_default, PrimitiveTetragonalCell);
default_function!(
    body_centred_tetragonal_cell_default,
    BodyCentredTetragonalCell
);
default_function!(hexagonal_cell_default, HexagonalCell);
default_function!(centred_cubic_cell_default, CentredCubicCell);
format_function!(
    triple_hexagonal_cell_format,
    TripleHexagonalCell,
    "TripleHexagonalCell.format"
);
parse_function!(
    triple_hexagonal_cell_parse,
    TripleHexagonalCell,
    "TripleHexagonalCell.parse"
);
format_function!(
    primitive_tetragonal_cell_format,
    PrimitiveTetragonalCell,
    "PrimitiveTetragonalCell.format"
);
parse_function!(
    primitive_tetragonal_cell_parse,
    PrimitiveTetragonalCell,
    "PrimitiveTetragonalCell.parse"
);
format_function!(
    body_centred_tetragonal_cell_format,
    BodyCentredTetragonalCell,
    "BodyCentredTetragonalCell.format"
);
parse_function!(
    body_centred_tetragonal_cell_parse,
    BodyCentredTetragonalCell,
    "BodyCentredTetragonalCell.parse"
);
format_function!(hexagonal_cell_format, HexagonalCell, "HexagonalCell.format");
parse_function!(hexagonal_cell_parse, HexagonalCell, "HexagonalCell.parse");
format_function!(
    centred_cubic_cell_format,
    CentredCubicCell,
    "CentredCubicCell.format"
);
parse_function!(
    centred_cubic_cell_parse,
    CentredCubicCell,
    "CentredCubicCell.parse"
);

/// `CellAngle.symbol(x)`: ITA's symbol of the angle.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn cell_angle_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(member::<CellAngle>(x, "x", "CellAngle.symbol")?
        .symbol()
        .to_owned())
}

/// `CellParameter.symbol(x)`: ITA's symbol of the parameter.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn cell_parameter_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(member::<CellParameter>(x, "x", "CellParameter.symbol")?
        .symbol()
        .to_owned())
}

/// `BravaisLattice.symbol(x)`: the symbol of the Bravais lattice.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn bravais_lattice_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(member::<BravaisLattice>(x, "x", "BravaisLattice.symbol")?
        .symbol()
        .to_owned())
}

/// `BravaisLattice.isCentred(x)`: whether the lattice is centred.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn bravais_lattice_is_centred(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<bool, JsValue> {
    Ok(member::<BravaisLattice>(x, "x", "BravaisLattice.isCentred")?.is_centred())
}

/// `BravaisLattice.conventionalCell(x)`: the conventional cell in the standard setting.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn bravais_lattice_conventional_cell(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<JsValue, JsValue> {
    let lattice = member::<BravaisLattice>(x, "x", "BravaisLattice.conventionalCell")?;
    Ok(to_js(&Cell::from(lattice.conventional_cell())))
}

/// `PlaneBravaisLattice.symbol(x)`: the symbol of the Bravais lattice of the plane.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn plane_bravais_lattice_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(
        member::<PlaneBravaisLattice>(x, "x", "PlaneBravaisLattice.symbol")?
            .symbol()
            .to_owned(),
    )
}

/// `PlaneBravaisLattice.isCentred(x)`: whether the lattice is centred.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn plane_bravais_lattice_is_centred(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<bool, JsValue> {
    Ok(member::<PlaneBravaisLattice>(x, "x", "PlaneBravaisLattice.isCentred")?.is_centred())
}

/// `LatticeSystem.bravaisLattices(x)`: the Bravais lattices of the lattice system, by their names.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn lattice_system_bravais_lattices(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<String>, JsValue> {
    let system = member::<LatticeSystem>(x, "x", "LatticeSystem.bravaisLattices")?;
    Ok(system
        .bravais_lattices()
        .iter()
        .map(|l| l.name().to_owned())
        .collect())
}

/// `PlaneLatticeSystem.bravaisLattices(x)`: the Bravais lattices of the lattice system of the
/// plane, by their names.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn plane_lattice_system_bravais_lattices(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<String>, JsValue> {
    let system = member::<PlaneLatticeSystem>(x, "x", "PlaneLatticeSystem.bravaisLattices")?;
    Ok(system
        .bravais_lattices()
        .iter()
        .map(|l| l.name().to_owned())
        .collect())
}

/// `CellChoice.number(x)`: the number of the cell choice.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn cell_choice_number(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<u8, JsValue> {
    Ok(member::<CellChoice>(x, "x", "CellChoice.number")?.number())
}

/// `CellChoice.from(n)`: the cell choice of a number (`TryFrom<u8>`).
///
/// # Errors
///
/// The refusals of the boundary for `n` (a `TypeError` for no integer, an `Overflow` beyond
/// ±(2⁵³ − 1)); for any other integer than 1, 2 and 3 a refusal whose text names the cell choices
/// 1, 2 and 3: the crate's `InvalidInput` where the crate reads the number (as a `u8`), a
/// `RangeError` of the binding otherwise.
#[wasm_bindgen]
pub fn cell_choice_from(
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "CellChoice.from";
    let n = integer(n, "n", OPERATION)?;
    let byte = u8::try_from(n).map_err(|_| {
        Refusal::Range(format!(
            "{OPERATION}: n must be 1, 2 or 3, the numbers of the cell choices, not {n}"
        ))
    })?;
    let choice = CellChoice::try_from(byte).map_err(Refusal::of(OPERATION))?;
    Ok(choice.name().to_owned())
}

/// `UniqueAxis.letter(x)`: the letter of the axis.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn unique_axis_letter(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(member::<UniqueAxis>(x, "x", "UniqueAxis.letter")?
        .letter()
        .to_string())
}

/// `OrthorhombicSetting.basis(x)`: the basis of the setting, its vectors as columns.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn orthorhombic_setting_basis(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "OrthorhombicSetting.basis";
    let setting = member::<OrthorhombicSetting>(x, "x", OPERATION)?;
    let rows = setting
        .basis()
        .rows()
        .iter()
        .map(|row| integers_result(*row, OPERATION))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Flat::of(&rows, OPERATION)?)
}

/// `OrthorhombicSetting.symbol(x)`: the symbol of the setting.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn orthorhombic_setting_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(
        member::<OrthorhombicSetting>(x, "x", "OrthorhombicSetting.symbol")?
            .symbol()
            .to_owned(),
    )
}

/// [`MonoclinicCell`] at the boundary: its fields by name.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Monoclinic {
    unique_axis: Member<UniqueAxis>,
    cell_choice: Member<CellChoice>,
}

/// [`CentredOrthorhombicCell`] at the boundary, told apart by `kind`.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
enum Centred {
    Conventional {
        orthorhombic_setting: Member<OrthorhombicSetting>,
    },
    Primitive,
}

/// [`RhombohedralCell`] at the boundary, told apart by `kind`; its variants are those of the crate.
#[derive(Serialize)]
#[allow(clippy::enum_variant_names)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
enum Rhombohedral {
    Rhombohedral,
    Hexagonal {
        triple_hexagonal_cell: Member<TripleHexagonalCell>,
        rhombohedral_setting: Member<RhombohedralSetting>,
    },
    C1,
    C2,
    C3,
    A1,
    A2,
    A3,
}

/// [`LatticeCell`] at the boundary, told apart by `kind`, the field of a variant named after its
/// type (rule D).
#[derive(Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
enum Cell {
    AP,
    MP {
        monoclinic_cell: Monoclinic,
    },
    MS {
        monoclinic_cell: Monoclinic,
    },
    OP {
        orthorhombic_setting: Member<OrthorhombicSetting>,
    },
    OS {
        orthorhombic_setting: Member<OrthorhombicSetting>,
    },
    OI {
        centred_orthorhombic_cell: Centred,
    },
    OF {
        centred_orthorhombic_cell: Centred,
    },
    TP {
        primitive_tetragonal_cell: Member<PrimitiveTetragonalCell>,
    },
    TI {
        body_centred_tetragonal_cell: Member<BodyCentredTetragonalCell>,
    },
    HP {
        hexagonal_cell: Member<HexagonalCell>,
    },
    HR {
        rhombohedral_cell: Rhombohedral,
    },
    CP,
    CI {
        centred_cubic_cell: Member<CentredCubicCell>,
    },
    CF {
        centred_cubic_cell: Member<CentredCubicCell>,
    },
}

impl From<MonoclinicCell> for Monoclinic {
    fn from(cell: MonoclinicCell) -> Self {
        Self {
            unique_axis: Member(cell.unique_axis),
            cell_choice: Member(cell.cell_choice),
        }
    }
}

impl From<CentredOrthorhombicCell> for Centred {
    fn from(cell: CentredOrthorhombicCell) -> Self {
        match cell {
            CentredOrthorhombicCell::Conventional(s) => Self::Conventional {
                orthorhombic_setting: Member(s),
            },
            CentredOrthorhombicCell::Primitive => Self::Primitive,
        }
    }
}

impl From<RhombohedralCell> for Rhombohedral {
    fn from(cell: RhombohedralCell) -> Self {
        match cell {
            RhombohedralCell::Rhombohedral => Self::Rhombohedral,
            RhombohedralCell::Hexagonal(triple, setting) => Self::Hexagonal {
                triple_hexagonal_cell: Member(triple),
                rhombohedral_setting: Member(setting),
            },
            RhombohedralCell::C1 => Self::C1,
            RhombohedralCell::C2 => Self::C2,
            RhombohedralCell::C3 => Self::C3,
            RhombohedralCell::A1 => Self::A1,
            RhombohedralCell::A2 => Self::A2,
            RhombohedralCell::A3 => Self::A3,
        }
    }
}

impl From<LatticeCell> for Cell {
    fn from(cell: LatticeCell) -> Self {
        match cell {
            LatticeCell::AP => Self::AP,
            LatticeCell::MP(c) => Self::MP {
                monoclinic_cell: c.into(),
            },
            LatticeCell::MS(c) => Self::MS {
                monoclinic_cell: c.into(),
            },
            LatticeCell::OP(s) => Self::OP {
                orthorhombic_setting: Member(s),
            },
            LatticeCell::OS(s) => Self::OS {
                orthorhombic_setting: Member(s),
            },
            LatticeCell::OI(c) => Self::OI {
                centred_orthorhombic_cell: c.into(),
            },
            LatticeCell::OF(c) => Self::OF {
                centred_orthorhombic_cell: c.into(),
            },
            LatticeCell::TP(c) => Self::TP {
                primitive_tetragonal_cell: Member(c),
            },
            LatticeCell::TI(c) => Self::TI {
                body_centred_tetragonal_cell: Member(c),
            },
            LatticeCell::HP(c) => Self::HP {
                hexagonal_cell: Member(c),
            },
            LatticeCell::HR(c) => Self::HR {
                rhombohedral_cell: c.into(),
            },
            LatticeCell::CP => Self::CP,
            LatticeCell::CI(c) => Self::CI {
                centred_cubic_cell: Member(c),
            },
            LatticeCell::CF(c) => Self::CF {
                centred_cubic_cell: Member(c),
            },
        }
    }
}

/// The monoclinic cell of the object `value`: its unique axis and its cell choice.
fn monoclinic(value: &JsValue) -> Result<MonoclinicCell, String> {
    let o = Object::read(value)?;
    Ok(MonoclinicCell {
        unique_axis: o.member("uniqueAxis")?,
        cell_choice: o.member("cellChoice")?,
    })
}

/// The centred orthorhombic cell of the object `value`, told apart by `kind`.
fn centred(value: &JsValue) -> Result<CentredOrthorhombicCell, String> {
    let o = Object::read(value)?;
    Ok(match o.kind(&["Conventional", "Primitive"])? {
        "Conventional" => CentredOrthorhombicCell::Conventional(o.member("orthorhombicSetting")?),
        _ => CentredOrthorhombicCell::Primitive,
    })
}

/// The cell of the rhombohedral lattice of the object `value`, told apart by `kind`.
fn rhombohedral(value: &JsValue) -> Result<RhombohedralCell, String> {
    let o = Object::read(value)?;
    let variants = [
        "Rhombohedral",
        "Hexagonal",
        "C1",
        "C2",
        "C3",
        "A1",
        "A2",
        "A3",
    ];
    Ok(match o.kind(&variants)? {
        "Rhombohedral" => RhombohedralCell::Rhombohedral,
        "Hexagonal" => RhombohedralCell::Hexagonal(
            o.member("tripleHexagonalCell")?,
            o.member("rhombohedralSetting")?,
        ),
        "C1" => RhombohedralCell::C1,
        "C2" => RhombohedralCell::C2,
        "C3" => RhombohedralCell::C3,
        "A1" => RhombohedralCell::A1,
        "A2" => RhombohedralCell::A2,
        _ => RhombohedralCell::A3,
    })
}

/// The cell of the object `value`, told apart by `kind`, the field of a variant named after its
/// type (rule D).
fn lattice_cell(value: &JsValue) -> Result<LatticeCell, String> {
    let o = Object::read(value)?;
    Ok(match o.kind(BravaisLattice::NAMES)? {
        "AP" => LatticeCell::AP,
        "MP" => LatticeCell::MP(monoclinic(o.field("monoclinicCell")?)?),
        "MS" => LatticeCell::MS(monoclinic(o.field("monoclinicCell")?)?),
        "OP" => LatticeCell::OP(o.member("orthorhombicSetting")?),
        "OS" => LatticeCell::OS(o.member("orthorhombicSetting")?),
        "OI" => LatticeCell::OI(centred(o.field("centredOrthorhombicCell")?)?),
        "OF" => LatticeCell::OF(centred(o.field("centredOrthorhombicCell")?)?),
        "TP" => LatticeCell::TP(o.member("primitiveTetragonalCell")?),
        "TI" => LatticeCell::TI(o.member("bodyCentredTetragonalCell")?),
        "HP" => LatticeCell::HP(o.member("hexagonalCell")?),
        "HR" => LatticeCell::HR(rhombohedral(o.field("rhombohedralCell")?)?),
        "CP" => LatticeCell::CP,
        "CI" => LatticeCell::CI(o.member("centredCubicCell")?),
        _ => LatticeCell::CF(o.member("centredCubicCell")?),
    })
}

/// The cell the caller passes as `name`: a `TypeError` where it is no `LatticeCell`, an object
/// of a variant named by `kind` with its fields.
fn cell(value: &JsValue, name: &str, operation: &'static str) -> Result<LatticeCell, Refusal> {
    lattice_cell(value).map_err(|reason| {
        Refusal::Type(format!(
            "{operation}: {name} is no LatticeCell, an object of a variant named by `kind` with \
             its fields: {reason}"
        ))
    })
}

/// `CentredOrthorhombicCell.default()`: the crate's default cell.
#[wasm_bindgen]
#[must_use]
pub fn centred_orthorhombic_cell_default() -> JsValue {
    to_js(&Centred::from(CentredOrthorhombicCell::default()))
}

/// `RhombohedralCell.default()`: the crate's default cell.
#[wasm_bindgen]
#[must_use]
pub fn rhombohedral_cell_default() -> JsValue {
    to_js(&Rhombohedral::from(RhombohedralCell::default()))
}

/// `MonoclinicCell.default()`: the crate's default cell.
#[wasm_bindgen]
#[must_use]
pub fn monoclinic_cell_default() -> JsValue {
    to_js(&Monoclinic::from(MonoclinicCell::default()))
}

/// `LatticeCell.lattice(x)`: the Bravais lattice of the cell.
///
/// # Errors
///
/// A `TypeError` for a value that is no `LatticeCell`.
#[wasm_bindgen]
pub fn lattice_cell_lattice(
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(cell(x, "x", "LatticeCell.lattice")?
        .lattice()
        .name()
        .to_owned())
}

/// `LatticeCell.basis(x)`: the basis of the cell in the conventional cell of the standard
/// setting, its vectors as columns.
///
/// # Errors
///
/// A `TypeError` for a value that is no `LatticeCell`; an overflow of the parts of the result.
#[wasm_bindgen]
pub fn lattice_cell_basis(
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeCell.basis";
    let basis = cell(x, "x", OPERATION)?.basis();
    let rows = basis
        .rows()
        .iter()
        .map(|row| rationals_result(*row, OPERATION))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Flat::of(&rows, OPERATION)?)
}

/// `LatticeCell.changeTo(x, to)`: the change of basis from the cell `x` to the cell `to`.
///
/// # Errors
///
/// A `TypeError` for a value that is no `LatticeCell`; the crate's refusals.
#[wasm_bindgen]
pub fn lattice_cell_change_to(
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] to: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "LatticeCell.changeTo";
    let from = cell(x, "x", OPERATION)?;
    let to = cell(to, "to", OPERATION)?;
    let change = from.change_to(to).map_err(Refusal::of(OPERATION))?;
    Ok(Flat::of(&change, OPERATION)?)
}
