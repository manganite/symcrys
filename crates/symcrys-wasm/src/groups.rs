//! The groups with translations of a caller for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, "Groups of a caller and their identification"): `AffineGroup`, closed
//! modulo the lattice once when it is made, and `PointGroupMap`, the map of a group onto its point
//! group, which the native module holds (rule Q) and the garbage collector of JavaScript releases.
//! The map of a group of a caller shares the group; that of a setting is a handle to static data
//! of the crate. Every answer is the crate's.

use std::ops::Deref;
use std::rc::Rc;

use symcrys::crystal_classes::CrystalClass;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{AffineGroup, AffineOp, Hkl, NonMagnetic, PointGroupMap, Rational, Uvw, Vector};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::affine::AffineDescriptionParts;
use crate::analyses::{IdentifiedParts, SiteParts, entries, indices_result, is_face};
use crate::arrays::{array, integers};
use crate::boundary::{Refusal, index_of, number, to_js};
use crate::operations::{self, Given};
use crate::points::{point, points_tolerance};
use crate::settings::{by_affine_setting, setting_of};
use crate::vectors::Fixed;

/// The group of a caller of a dimension, shared with its point-group map.
enum Affine {
    Line(Rc<AffineGroup<1>>),
    Plane(Rc<AffineGroup<2>>),
    Space(Rc<AffineGroup<3>>),
}

/// Evaluates `$body` with `$g` the group `$affine` holds, of any dimension, and `$N` its
/// dimension.
macro_rules! with_affine {
    ($affine:expr, |$g:ident, $N:ident| $body:expr) => {
        match $affine {
            Affine::Line($g) => {
                const $N: usize = 1;
                $body
            }
            Affine::Plane($g) => {
                const $N: usize = 2;
                $body
            }
            Affine::Space($g) => {
                const $N: usize = 3;
                $body
            }
        }
    };
}

/// A group with translations of a caller, closed modulo the lattice once when it is made, held in
/// the native module for the class `AffineGroup` of the layer (rule Q).
#[wasm_bindgen]
pub struct HeldAffineGroup {
    group: Affine,
}

/// The group the operations generate modulo ℤᴺ.
fn affine_made<const N: usize>(
    ops: Vec<Given>,
    operation: &'static str,
) -> Result<AffineGroup<N>, Refusal> {
    let ops = ops
        .into_iter()
        .enumerate()
        .map(|(i, op)| {
            op.typed::<N, NonMagnetic, Vector<Rational, N>>(
                &format!("operation {i} of the operations"),
                operation,
            )
        })
        .collect::<Result<Vec<AffineOp<N>>, _>>()?;
    AffineGroup::new(&ops).map_err(Refusal::of(operation))
}

/// `new AffineGroup(operations)` and `AffineGroup.fromJSON(json)` (`from_json`): the group the
/// operations generate modulo the lattice, held.
///
/// # Errors
///
/// A `TypeError` for a list that is no array of affine operations without time reversal; a
/// `RangeError` for an empty list, which gives no dimension, and operations of different
/// dimensions; the crate's refusals.
#[wasm_bindgen]
pub fn affine_group_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] operations: &JsValue,
    from_json: bool,
) -> Result<HeldAffineGroup, JsValue> {
    let operation = if from_json {
        "AffineGroup.fromJSON"
    } else {
        "AffineGroup"
    };
    let ops = operations::given_list(operations, "the operations", operation)?;
    let Some(first) = ops.first() else {
        return Err(Refusal::Range(format!(
            "{operation}: the list of operations is empty, and the dimension is that of the \
             operations: pass at least the identity"
        ))
        .into());
    };
    let n = first.dimension();
    if let Some(i) = ops.iter().position(|op| op.dimension() != n) {
        return Err(Refusal::Range(format!(
            "{operation}: operation {i} is of dimension {}, operation 0 of dimension {n}: the \
             operations of a group are of one dimension",
            ops[i].dimension()
        ))
        .into());
    }
    if let Some(i) = ops.iter().position(|op| op.kind() != (false, true)) {
        return Err(Refusal::Type(format!(
            "{operation}: operation {i} is no operation of a group with translations: pass \
             affine operations without time reversal"
        ))
        .into());
    }
    let group = match crate::arrays::dimension(n, "the linear part of operation 0", operation)? {
        1 => Affine::Line(Rc::new(affine_made::<1>(ops, operation)?)),
        2 => Affine::Plane(Rc::new(affine_made::<2>(ops, operation)?)),
        _ => Affine::Space(Rc::new(affine_made::<3>(ops, operation)?)),
    };
    Ok(HeldAffineGroup { group })
}

/// `siteSymmetry(point, { tolerance })` of a group.
fn site_of<const N: usize>(
    group: &AffineGroup<N>,
    kind: &JsValue,
    x: &JsValue,
    options_tolerance: &JsValue,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let parts = match point::<N>(kind, x, options_tolerance, operation)? {
        (Fixed::Exact(v), _) => SiteParts::of(
            &group.site_symmetry(v).map_err(Refusal::of(operation))?,
            operation,
        )?,
        (Fixed::Float(v), t) => SiteParts::of(
            &group
                .site_symmetry_with(v, points_tolerance(t, operation)?)
                .map_err(Refusal::of(operation))?,
            operation,
        )?,
        (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
    };
    Ok(to_js(&parts))
}

/// `orbit(point, { tolerance })` of a group.
fn orbit_of<const N: usize>(
    group: &AffineGroup<N>,
    kind: &JsValue,
    x: &JsValue,
    options_tolerance: &JsValue,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    match point::<N>(kind, x, options_tolerance, operation)? {
        (Fixed::Exact(v), _) => {
            entries(&group.orbit(v).map_err(Refusal::of(operation))?, operation)
        }
        (Fixed::Float(v), t) => entries(
            &group
                .orbit_with(v, points_tolerance(t, operation)?)
                .map_err(Refusal::of(operation))?,
            operation,
        ),
        (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
    }
}

#[wasm_bindgen]
impl HeldAffineGroup {
    /// `operations()`: the operations as the caller gave them.
    ///
    /// # Errors
    ///
    /// An overflow of an entry beyond ±(2⁵³ − 1).
    #[wasm_bindgen(unchecked_return_type = "OperationParts[]")]
    pub fn operations(&self) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "AffineGroup.operations";
        Ok(with_affine!(&self.group, |g, _N| operations::list(
            g.operations(),
            OPERATION
        ))?)
    }

    /// `reducedOperations()`: the elements of the group, their translations reduced modulo the
    /// lattice.
    ///
    /// # Errors
    ///
    /// An overflow of an entry beyond ±(2⁵³ − 1).
    #[wasm_bindgen(unchecked_return_type = "OperationParts[]")]
    pub fn reduced_operations(&self) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "AffineGroup.reducedOperations";
        Ok(with_affine!(&self.group, |g, _N| operations::list(
            g.reduced_operations(),
            OPERATION
        ))?)
    }

    /// `isComplete()`.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        with_affine!(&self.group, |g, _N| g.is_complete())
    }

    /// `describeOperations()`: the descriptions of the elements of the group.
    ///
    /// # Errors
    ///
    /// The crate's refusals.
    #[wasm_bindgen(unchecked_return_type = "AffineDescriptionParts[]")]
    pub fn describe_operations(&self) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "AffineGroup.describeOperations";
        Ok(with_affine!(&self.group, |g, _N| {
            let list = g.describe_operations().map_err(Refusal::of(OPERATION))?;
            let parts = list
                .iter()
                .map(|d| AffineDescriptionParts::of(d, OPERATION))
                .collect::<Result<Vec<_>, _>>()?;
            to_js(&parts)
        }))
    }

    /// `pointGroup()`: the point group of the linear parts, identified as a point group of the
    /// catalogue of the dimension.
    ///
    /// # Errors
    ///
    /// The crate's refusals.
    #[wasm_bindgen(unchecked_return_type = "IdentifiedParts")]
    pub fn point_group(&self) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "AffineGroup.pointGroup";
        let parts = match &self.group {
            Affine::Line(g) => IdentifiedParts::of::<LinePointGroup, 1>(
                &g.point_group().map_err(Refusal::of(OPERATION))?,
                "LinePointGroup",
                OPERATION,
            )?,
            Affine::Plane(g) => IdentifiedParts::of::<PlanePointGroup, 2>(
                &g.point_group().map_err(Refusal::of(OPERATION))?,
                "PlanePointGroup",
                OPERATION,
            )?,
            Affine::Space(g) => IdentifiedParts::of::<CrystalClass, 3>(
                &g.point_group().map_err(Refusal::of(OPERATION))?,
                "CrystalClass",
                OPERATION,
            )?,
        };
        Ok(to_js(&parts))
    }

    /// `spaceGroup()`: the group of the catalogue with the lattice of full rank, of the line or
    /// of the plane; a `RangeError` in space, where the crate has no such family.
    ///
    /// # Errors
    ///
    /// A `RangeError` for a group of space; the crate's refusals.
    #[wasm_bindgen(unchecked_return_type = "IdentifiedParts")]
    pub fn space_group(&self) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "AffineGroup.spaceGroup";
        let parts = match &self.group {
            Affine::Line(g) => IdentifiedParts::of_affine::<LineGroup, 1>(
                &g.space_group().map_err(Refusal::of(OPERATION))?,
                "LineGroup",
                OPERATION,
            )?,
            Affine::Plane(g) => IdentifiedParts::of_affine::<PlaneGroup, 2>(
                &g.space_group().map_err(Refusal::of(OPERATION))?,
                "PlaneGroup",
                OPERATION,
            )?,
            Affine::Space(_) => {
                return Err(Refusal::Range(format!(
                    "{OPERATION}: the crate identifies the groups with translations of the line \
                     and of the plane, of dimension 1 and 2, not 3"
                ))
                .into());
            }
        };
        Ok(to_js(&parts))
    }

    /// `siteSymmetry(point, { tolerance })`: the site symmetry of an exact point or of a point
    /// in floating point within the tolerance.
    ///
    /// # Errors
    ///
    /// The refusals of the boundary for the point; a `RangeError` for a point of another
    /// dimension; the crate's refusals.
    #[wasm_bindgen(unchecked_return_type = "SiteParts")]
    pub fn site_symmetry(
        &self,
        #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
    ) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "AffineGroup.siteSymmetry";
        Ok(with_affine!(&self.group, |g, N| site_of::<N>(
            g,
            kind,
            x,
            options_tolerance,
            OPERATION
        ))?)
    }

    /// `orbit(point, { tolerance })`: the orbit of an exact point, or of a point in floating
    /// point set onto its element within the tolerance.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    #[wasm_bindgen(unchecked_return_type = "EntryParts[]")]
    pub fn orbit(
        &self,
        #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
    ) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "AffineGroup.orbit";
        Ok(with_affine!(&self.group, |g, N| orbit_of::<N>(
            g,
            kind,
            x,
            options_tolerance,
            OPERATION
        ))?)
    }

    /// `pointGroupMap()`: the map of the group onto its point group, which shares the group.
    #[must_use]
    pub fn point_group_map(&self) -> HeldPointGroupMap {
        let map = match &self.group {
            Affine::Line(g) => Maps::Line(Map::Group(Rc::clone(g))),
            Affine::Plane(g) => Maps::Plane(Map::Group(Rc::clone(g))),
            Affine::Space(g) => Maps::Space(Map::Group(Rc::clone(g))),
        };
        HeldPointGroupMap { map }
    }

    /// `equals(other)`: the crate's equality, the same operations of the caller; groups of
    /// different dimensions are never equal.
    #[must_use]
    pub fn equals(&self, other: &HeldAffineGroup) -> bool {
        match (&self.group, &other.group) {
            (Affine::Line(a), Affine::Line(b)) => a == b,
            (Affine::Plane(a), Affine::Plane(b)) => a == b,
            (Affine::Space(a), Affine::Space(b)) => a == b,
            _ => false,
        }
    }
}

/// The map of a group onto its point group, of a group of a caller or of a setting.
enum Map<const N: usize> {
    /// The map of a group of a caller, which it shares.
    Group(Rc<AffineGroup<N>>),
    /// The map of a setting, static data of the crate.
    Static(&'static PointGroupMap<N>),
}

impl<const N: usize> Deref for Map<N> {
    type Target = PointGroupMap<N>;

    fn deref(&self) -> &PointGroupMap<N> {
        match self {
            Self::Group(g) => g.point_group_map(),
            Self::Static(m) => m,
        }
    }
}

/// The map of a dimension.
enum Maps {
    Line(Map<1>),
    Plane(Map<2>),
    Space(Map<3>),
}

/// Evaluates `$body` with `$m` the map `$maps` holds, of any dimension, and `$N` its dimension.
macro_rules! with_map {
    ($maps:expr, |$m:ident, $N:ident| $body:expr) => {
        match $maps {
            Maps::Line($m) => {
                const $N: usize = 1;
                $body
            }
            Maps::Plane($m) => {
                const $N: usize = 2;
                $body
            }
            Maps::Space($m) => {
                const $N: usize = 3;
                $body
            }
        }
    };
}

/// The map of a group with translations onto its point group, held in the native module for the
/// class `PointGroupMap` of the layer (rule Q).
#[wasm_bindgen]
pub struct HeldPointGroupMap {
    map: Maps,
}

/// The lattice direction (`uvw`) or face (`hkl`) of the indices a caller passes to `operation`,
/// in the dimension `N`: its site symmetry where `site`, else its orbit.
fn direction_of<const N: usize>(
    map: &PointGroupMap<N>,
    kind: &JsValue,
    indices: &JsValue,
    site: bool,
    operation: &'static str,
) -> Result<JsValue, Refusal> {
    let face = is_face(kind, operation)?;
    let indices = array::<i64, N>(
        integers(indices, "the indices of the direction", operation)?,
        "the indices of the direction",
        operation,
    )?;
    match (face, site) {
        (true, true) => Ok(to_js(&SiteParts::of(
            &map.site_symmetry(Hkl(indices))
                .map_err(Refusal::of(operation))?,
            operation,
        )?)),
        (false, true) => Ok(to_js(&SiteParts::of(
            &map.site_symmetry(Uvw(indices))
                .map_err(Refusal::of(operation))?,
            operation,
        )?)),
        (true, false) => entries(
            &map.orbit(Hkl(indices)).map_err(Refusal::of(operation))?,
            operation,
        ),
        (false, false) => entries(
            &map.orbit(Uvw(indices)).map_err(Refusal::of(operation))?,
            operation,
        ),
    }
}

#[wasm_bindgen]
impl HeldPointGroupMap {
    /// `siteSymmetry(direction)`: the site symmetry of a lattice direction (`uvw`) or a face
    /// (`hkl`) under the point group.
    ///
    /// # Errors
    ///
    /// The refusals of the boundary for the indices; a `RangeError` for a direction of another
    /// dimension; the crate's refusals.
    #[wasm_bindgen(unchecked_return_type = "SiteParts")]
    pub fn site_symmetry(
        &self,
        #[wasm_bindgen(unchecked_param_type = "'uvw' | 'hkl'")] kind: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "readonly number[]")] indices: &JsValue,
    ) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "PointGroupMap.siteSymmetry";
        Ok(with_map!(&self.map, |m, N| direction_of::<N>(
            m, kind, indices, true, OPERATION
        ))?)
    }

    /// `orbit(direction)`: the orbit of a lattice direction (`uvw`) or a face (`hkl`) under the
    /// point group.
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    #[wasm_bindgen(unchecked_return_type = "EntryParts[]")]
    pub fn orbit(
        &self,
        #[wasm_bindgen(unchecked_param_type = "'uvw' | 'hkl'")] kind: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "readonly number[]")] indices: &JsValue,
    ) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "PointGroupMap.orbit";
        Ok(with_map!(&self.map, |m, N| direction_of::<N>(
            m, kind, indices, false, OPERATION
        ))?)
    }

    /// `operations()`: the operations of the point group.
    ///
    /// # Errors
    ///
    /// An overflow of an entry beyond ±(2⁵³ − 1).
    #[wasm_bindgen(unchecked_return_type = "OperationParts[]")]
    pub fn operations(&self) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "PointGroupMap.operations";
        Ok(with_map!(&self.map, |m, _N| operations::list(
            m.operations(),
            OPERATION
        ))?)
    }

    /// `correspondence()`: for each operation of the group, the index of its linear part.
    ///
    /// # Errors
    ///
    /// An overflow of an index beyond 2⁵³ − 1.
    #[wasm_bindgen(unchecked_return_type = "number[]")]
    pub fn correspondence(&self) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "PointGroupMap.correspondence";
        Ok(with_map!(&self.map, |m, _N| to_js(&indices_result(
            m.correspondence(),
            OPERATION
        )?)))
    }

    /// `coset(index)`: the operations of the group with the linear part `index`; none for an
    /// index that is no operation of the point group.
    ///
    /// # Errors
    ///
    /// A `TypeError` for an index that is no integer, a `RangeError` for a negative one, an
    /// overflow beyond ±(2⁵³ − 1).
    #[wasm_bindgen(unchecked_return_type = "number[]")]
    pub fn coset(
        &self,
        #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
    ) -> Result<JsValue, JsValue> {
        const OPERATION: &str = "PointGroupMap.coset";
        let i = index_of(
            number(index, "the index", OPERATION)?,
            "the index",
            OPERATION,
        )?;
        Ok(with_map!(&self.map, |m, _N| to_js(&indices_result(
            &m.coset(i).collect::<Vec<_>>(),
            OPERATION
        )?)))
    }

    /// `equals(other)`: the crate's equality; maps of different dimensions are never equal.
    #[must_use]
    pub fn equals(&self, other: &HeldPointGroupMap) -> bool {
        match (&self.map, &other.map) {
            (Maps::Line(a), Maps::Line(b)) => **a == **b,
            (Maps::Plane(a), Maps::Plane(b)) => **a == **b,
            (Maps::Space(a), Maps::Space(b)) => **a == **b,
            _ => false,
        }
    }
}

/// `pointGroupMap()` of a setting of a group with translations: the map onto its point group, a
/// handle to static data of the crate.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_point_group_map(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] symbol: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<HeldPointGroupMap, JsValue> {
    by_affine_setting!(family, "pointGroupMap", |K, N, OPERATION| {
        let setting = setting_of!(K, symbol, index, OPERATION);
        let map: &'static PointGroupMap<N> = setting.point_group_map();
        Ok(HeldPointGroupMap {
            map: Maps::from(Map::Static(map)),
        })
    })
}

impl From<Map<1>> for Maps {
    fn from(map: Map<1>) -> Self {
        Self::Line(map)
    }
}

impl From<Map<2>> for Maps {
    fn from(map: Map<2>) -> Self {
        Self::Plane(map)
    }
}

impl From<Map<3>> for Maps {
    fn from(map: Map<3>) -> Self {
        Self::Space(map)
    }
}
