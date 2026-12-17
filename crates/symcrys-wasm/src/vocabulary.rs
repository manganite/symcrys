//! The vocabulary of the point groups (`crates/MAPPING.md`, the modules `crystal_classes`,
//! `plane_point_groups` and `line_point_groups`, and `TensorProperty`): the enumerations of rule
//! E by the names of their variants, the eigensymmetry of rule D as an object told apart by
//! `kind`, and their functions, each the crate's. A key in a result is its symbol, which the layer
//! makes its singleton.

use serde::{Deserialize, Serialize};
use symcrys::TensorProperty;
use symcrys::crystal_classes::{
    CrystalClass, CrystalFamily, CrystalFormType, CrystalSystem, Eigensymmetry, HhlCondition,
    LatticeAxes, LatticeSystem,
};
use symcrys::line_point_groups::LineCrystalFormType;
use symcrys::plane_point_groups::{PlaneCrystalFormType, PlaneCrystalSystem};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::boundary::{Refusal, count_result, serde_reason, text, to_js};
use crate::keys::key;
use crate::names::{Named, compare_function, format_function, member, named, parse_function};

named!(CrystalSystem {
    Triclinic,
    Monoclinic,
    Orthorhombic,
    Tetragonal,
    Trigonal,
    Hexagonal,
    Cubic
});
named!(CrystalFamily {
    Triclinic,
    Monoclinic,
    Orthorhombic,
    Tetragonal,
    Hexagonal,
    Cubic
});
named!(LatticeAxes {
    Hexagonal,
    Rhombohedral
});
named!(PlaneCrystalSystem {
    Oblique,
    Rectangular,
    Square,
    Hexagonal
});
named!(HhlCondition { HSmaller, HLarger });
named!(CrystalFormType {
    Pedion,
    Pinacoid,
    Sphenoid,
    RhombicDisphenoid,
    RhombicPyramid,
    RhombicPrism,
    RhombicDipyramid,
    TetragonalPyramid,
    TetragonalDisphenoid,
    TetragonalPrism,
    TetragonalTrapezohedron,
    DitetragonalPyramid,
    TetragonalScalenohedron,
    TetragonalDipyramid,
    DitetragonalPrism,
    DitetragonalDipyramid,
    TrigonalPyramid,
    TrigonalPrism,
    TrigonalTrapezohedron,
    DitrigonalPyramid,
    Rhombohedron,
    DitrigonalPrism,
    HexagonalPyramid,
    TrigonalDipyramid,
    HexagonalPrism,
    DitrigonalScalenohedron,
    HexagonalTrapezohedron,
    DihexagonalPyramid,
    DitrigonalDipyramid,
    DihexagonalPrism,
    HexagonalDipyramid,
    DihexagonalDipyramid,
    Tetrahedron,
    Cube,
    Octahedron,
    PentagonTritetrahedron,
    PentagonDodecahedron,
    TetragonTritetrahedron,
    TrigonTritetrahedron,
    RhombDodecahedron,
    Didodecahedron,
    TrigonTrioctahedron,
    TetragonTrioctahedron,
    PentagonTrioctahedron,
    Hexatetrahedron,
    Tetrahexahedron,
    Hexaoctahedron
});
named!(PlaneCrystalFormType {
    SingleEdge,
    PairOfParallelEdges,
    PairOfEdges,
    Rhomb,
    Square,
    Ditetragon,
    Trigon,
    Ditrigon,
    Hexagon,
    Dihexagon
});
named!(LineCrystalFormType { Pedion, Pinacoid });
named!(TensorProperty {
    Pyroelectric,
    Ferroaxial,
    Gyrotropic,
    Piezoelectric
});

compare_function!(
    crystal_system_compare,
    CrystalSystem,
    "CrystalSystem.compare"
);
compare_function!(
    crystal_family_compare,
    CrystalFamily,
    "CrystalFamily.compare"
);
compare_function!(
    plane_crystal_system_compare,
    PlaneCrystalSystem,
    "PlaneCrystalSystem.compare"
);
format_function!(hhl_condition_format, HhlCondition, "HhlCondition.format");
parse_function!(hhl_condition_parse, HhlCondition, "HhlCondition.parse");
format_function!(
    crystal_form_type_format,
    CrystalFormType,
    "CrystalFormType.format"
);
parse_function!(
    crystal_form_type_parse,
    CrystalFormType,
    "CrystalFormType.parse"
);
compare_function!(
    crystal_form_type_compare,
    CrystalFormType,
    "CrystalFormType.compare"
);
format_function!(
    plane_crystal_form_type_format,
    PlaneCrystalFormType,
    "PlaneCrystalFormType.format"
);
parse_function!(
    plane_crystal_form_type_parse,
    PlaneCrystalFormType,
    "PlaneCrystalFormType.parse"
);
compare_function!(
    plane_crystal_form_type_compare,
    PlaneCrystalFormType,
    "PlaneCrystalFormType.compare"
);
format_function!(
    line_crystal_form_type_format,
    LineCrystalFormType,
    "LineCrystalFormType.format"
);
parse_function!(
    line_crystal_form_type_parse,
    LineCrystalFormType,
    "LineCrystalFormType.parse"
);
compare_function!(
    line_crystal_form_type_compare,
    LineCrystalFormType,
    "LineCrystalFormType.compare"
);
format_function!(
    tensor_property_format,
    TensorProperty,
    "TensorProperty.format"
);
parse_function!(
    tensor_property_parse,
    TensorProperty,
    "TensorProperty.parse"
);

/// `CrystalSystem.family(x)`: the crystal family of the system.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn crystal_system_family(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(member::<CrystalSystem>(x, "x", "CrystalSystem.family")?
        .family()
        .name()
        .to_owned())
}

/// `CrystalSystem.latticeSystems(x)`: the lattice systems of the classes of the system.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn crystal_system_lattice_systems(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<String>, JsValue> {
    Ok(
        member::<CrystalSystem>(x, "x", "CrystalSystem.latticeSystems")?
            .lattice_systems()
            .iter()
            .map(|s| s.name().to_owned())
            .collect(),
    )
}

/// `LatticeSystem.holohedry(x)`: the symbol of the holohedry of the lattice system.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn lattice_system_holohedry(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(member::<LatticeSystem>(x, "x", "LatticeSystem.holohedry")?
        .holohedry()
        .to_string())
}

/// The names of a kind of crystal form, as the crate gives them.
fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|&n| n.to_owned()).collect()
}

/// `CrystalFormType.names(x)`: the names of the kind of form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn crystal_form_type_names(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<String>, JsValue> {
    Ok(names(
        member::<CrystalFormType>(x, "x", "CrystalFormType.names")?.names(),
    ))
}

/// `CrystalFormType.faces(x)`: the number of faces of the kind of form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn crystal_form_type_faces(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "CrystalFormType.faces";
    Ok(count_result(
        member::<CrystalFormType>(x, "x", OPERATION)?.faces(),
        OPERATION,
    )?)
}

/// `CrystalFormType.hhlCondition(x)`: the condition on the indices of the kind of form, by the
/// name of its variant; none for most kinds.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn crystal_form_type_hhl_condition(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Option<String>, JsValue> {
    Ok(
        member::<CrystalFormType>(x, "x", "CrystalFormType.hhlCondition")?
            .hhl_condition()
            .map(|c| c.name().to_owned()),
    )
}

/// [`Eigensymmetry`] at the boundary, told apart by `kind`, the class by its symbol.
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
enum Eigen {
    Class { crystal_class: String },
    Cone,
    Cylinder,
}

impl From<Eigensymmetry> for Eigen {
    fn from(e: Eigensymmetry) -> Self {
        match e {
            Eigensymmetry::Class(c) => Self::Class {
                crystal_class: c.to_string(),
            },
            Eigensymmetry::Cone => Self::Cone,
            Eigensymmetry::Cylinder => Self::Cylinder,
            // The crate's enumeration is exhaustive here: a new variant fails to compile.
        }
    }
}

/// The eigensymmetry the caller passes as `name`: a `TypeError` where it is no `Eigensymmetry`,
/// an object of a variant named by `kind`, the class by its symbol.
fn eigensymmetry(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Eigensymmetry, Refusal> {
    let given: Eigen = serde_wasm_bindgen::from_value(value.clone()).map_err(|e| {
        Refusal::Type(format!(
            "{operation}: {name} is no Eigensymmetry, an object of a variant named by `kind` with \
             its fields: {}",
            serde_reason(&e)
        ))
    })?;
    Ok(match given {
        Eigen::Class { crystal_class } => {
            let symbol = JsValue::from_str(&crystal_class);
            Eigensymmetry::Class(key::<CrystalClass>(
                &symbol,
                "the crystal class",
                operation,
            )?)
        }
        Eigen::Cone => Eigensymmetry::Cone,
        Eigen::Cylinder => Eigensymmetry::Cylinder,
    })
}

/// `CrystalFormType.eigensymmetry(x)`: the eigensymmetry of the kind of form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen(unchecked_return_type = "unknown")]
pub fn crystal_form_type_eigensymmetry(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<JsValue, JsValue> {
    let kind = member::<CrystalFormType>(x, "x", "CrystalFormType.eigensymmetry")?;
    Ok(to_js(&Eigen::from(kind.eigensymmetry())))
}

/// `Eigensymmetry.format(x)`: the crate's text of the eigensymmetry.
///
/// # Errors
///
/// A `TypeError` for a value that is no `Eigensymmetry`.
#[wasm_bindgen]
pub fn eigensymmetry_format(
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(eigensymmetry(x, "x", "Eigensymmetry.format")?.to_string())
}

/// `Eigensymmetry.parse(text)`: the eigensymmetry the crate reads.
///
/// # Errors
///
/// A `TypeError` for a text that is no string; the crate's refusal of the text.
#[wasm_bindgen(unchecked_return_type = "unknown")]
pub fn eigensymmetry_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
) -> Result<JsValue, JsValue> {
    const OPERATION: &str = "Eigensymmetry.parse";
    let read: Eigensymmetry = text(input, "the text", OPERATION)?
        .parse()
        .map_err(Refusal::of(OPERATION))?;
    Ok(to_js(&Eigen::from(read)))
}

/// `Eigensymmetry.fromJSON(json)`: the eigensymmetry of the JSON form, which the crate's
/// variants make.
///
/// # Errors
///
/// A `TypeError` for a value that is no JSON form of an eigensymmetry.
#[wasm_bindgen(unchecked_return_type = "unknown")]
pub fn eigensymmetry_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] json: &JsValue,
) -> Result<JsValue, JsValue> {
    let read = eigensymmetry(json, "the JSON form", "Eigensymmetry.fromJSON")?;
    Ok(to_js(&Eigen::from(read)))
}

/// `PlaneCrystalFormType.names(x)`: the names of the kind of form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn plane_crystal_form_type_names(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<String>, JsValue> {
    Ok(names(
        member::<PlaneCrystalFormType>(x, "x", "PlaneCrystalFormType.names")?.names(),
    ))
}

/// `PlaneCrystalFormType.edges(x)`: the number of edges of the kind of form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn plane_crystal_form_type_edges(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "PlaneCrystalFormType.edges";
    Ok(count_result(
        member::<PlaneCrystalFormType>(x, "x", OPERATION)?.edges(),
        OPERATION,
    )?)
}

/// `PlaneCrystalFormType.eigensymmetry(x)`: the symbol of the plane point group of the kind of
/// form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn plane_crystal_form_type_eigensymmetry(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(
        member::<PlaneCrystalFormType>(x, "x", "PlaneCrystalFormType.eigensymmetry")?
            .eigensymmetry()
            .to_string(),
    )
}

/// `LineCrystalFormType.names(x)`: the names of the kind of form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn line_crystal_form_type_names(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<String>, JsValue> {
    Ok(names(
        member::<LineCrystalFormType>(x, "x", "LineCrystalFormType.names")?.names(),
    ))
}

/// `LineCrystalFormType.faces(x)`: the number of faces of the kind of form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn line_crystal_form_type_faces(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "LineCrystalFormType.faces";
    Ok(count_result(
        member::<LineCrystalFormType>(x, "x", OPERATION)?.faces(),
        OPERATION,
    )?)
}

/// `LineCrystalFormType.eigensymmetry(x)`: the symbol of the point group of the line of the kind
/// of form.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn line_crystal_form_type_eigensymmetry(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<String, JsValue> {
    Ok(
        member::<LineCrystalFormType>(x, "x", "LineCrystalFormType.eigensymmetry")?
            .eigensymmetry()
            .to_string(),
    )
}
