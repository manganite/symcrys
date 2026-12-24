//! The comparison of the results of the crate with the pinned results of symcrys, shared by the
//! tests that replay pins: the part of a pinned value that is a result of the crate, and the
//! differences in results that `tests/pins/DEVIATIONS.md` records, each recognised by what it
//! changes and nothing else.

use serde_json::{Value, json};
use symcrys::MagneticTensorProperty;

use super::compat;

/// The first words of the entry of `tests/pins/DEVIATIONS.md` on the order of the named
/// properties, which [`reordered`] recognises.
pub const PROPERTY_ORDER: &str = "The named properties a group allows are listed in the order";

/// The first words of the entry of `tests/pins/DEVIATIONS.md` on the eigensymmetry of a kind of
/// crystal form, which [`differs_by_class_key`] recognises.
pub const CLASS_KEY: &str = "The eigensymmetry of a kind of crystal form";

/// The first words of the entry of `tests/pins/DEVIATIONS.md` on the origin as a Wyckoff position
/// of a point group, which [`point_positions`] recognises.
pub const ORIGIN: &str =
    "The Wyckoff positions of a point group whose only fixed point is the origin";

/// The first words of the entry of `tests/pins/DEVIATIONS.md` on the site-symmetry operations of a
/// Wyckoff position of a point group, which [`point_positions`] recognises.
pub const FIRST_POINT: &str = "The site-symmetry operations of a Wyckoff position of a point group";

/// The entry of `tests/pins/DEVIATIONS.md` by which the Wyckoff positions of a point group, `got`,
/// differ from the pinned ones: [`ORIGIN`] where the list ends with the origin `o`, multiplicity
/// 1 at 0,0,0, beyond the pinned ones; [`FIRST_POINT`] where it does not and the site-symmetry
/// operations of a position differ, as many; none where anything else differs. That they are the
/// operations that fix the position is checked in `tests/wyckoff_site_symmetry_audit.rs`.
pub fn point_positions(got: &Value, pinned: &Value) -> Option<&'static str> {
    let listed = |v: &Value| v.as_array().cloned().unwrap_or_else(|| vec![v.clone()]);
    let (mut got, pinned) = (listed(got), listed(pinned));
    let mut cited = FIRST_POINT;
    if got.len() == pinned.len() + 1 {
        let origin = got.pop()?;
        let at_zero = origin["coordinates"].as_array().is_some_and(|c| {
            c.len() == 1
                && c[0]
                    .as_str()
                    .is_some_and(|x| x.split(',').all(|x| x == "0"))
        });
        if origin["letter"] != "o" || origin["multiplicity"] != 1 || !at_zero {
            return None;
        }
        cited = ORIGIN;
    }
    let operations = |v: &Value| v["siteSymmetryOperations"].as_array().map(Vec::len);
    (got.len() == pinned.len()
        && got.iter().zip(&pinned).all(|(g, p)| {
            let key = "siteSymmetryOperations";
            compat::same(&without(g, key), &without(p, key)) && operations(g) == operations(p)
        }))
    .then_some(cited)
}

/// The pinned value of a constant as far as it is a result of the crate: the tensor properties
/// without their descriptions in words, the types of crystal forms without their names. Every
/// other value is a result as it stands.
pub fn result_part(name: &str, pinned: &Value) -> Value {
    let mut v = pinned.clone();
    let Some(records) = v.as_object_mut() else {
        return v;
    };
    for record in records.values_mut() {
        let Some(r) = record.as_object_mut() else {
            continue;
        };
        match name {
            "TENSOR_PROPERTIES" => {
                r.remove("description");
            }
            "CRYSTAL_FORM_TYPES" => {
                r.remove("name");
            }
            _ => {}
        }
    }
    v
}

/// A record without one of its fields.
pub fn without(record: &Value, name: &str) -> Value {
    let mut r = record.clone();
    if let Some(o) = r.as_object_mut() {
        o.remove(name);
    }
    r
}

/// Whether `got` is `pinned` in another order, the order of the named properties: the pinned names,
/// each a property, sorted by their place in [`MagneticTensorProperty::ALL`].
pub fn reordered(got: &Value, pinned: &Value) -> bool {
    let Some(pinned) = pinned.as_array() else {
        return false;
    };
    let place = |name: &Value| {
        MagneticTensorProperty::ALL
            .iter()
            .position(|p| name.as_str() == Some(p.to_string().as_str()))
    };
    let Some(mut places) = pinned.iter().map(place).collect::<Option<Vec<usize>>>() else {
        return false;
    };
    places.sort_unstable();
    let ordered: Vec<Value> = places
        .into_iter()
        .map(|i| json!(MagneticTensorProperty::ALL[i].to_string()))
        .collect();
    got.as_array() == Some(&ordered) && ordered != *pinned
}

/// Whether the types of crystal forms `got` are the pinned ones `pinned` but for the eigensymmetry
/// of the kinds that the pin gives in the orientation ITA prints, `printed`, which the crate gives
/// as the key of the class it names, `key`; at least one kind differs so.
pub fn differs_by_class_key(got: &Value, pinned: &Value, printed: &str, key: &str) -> bool {
    let (Some(got), Some(pinned)) = (got.as_object(), pinned.as_object()) else {
        return false;
    };
    let mut differing = 0;
    let agree = got.len() == pinned.len()
        && got.iter().all(|(kind, g)| {
            let Some(p) = pinned.get(kind) else {
                return false;
            };
            if p["eigensymmetry"] != printed {
                return compat::same(g, p);
            }
            differing += 1;
            g["eigensymmetry"] == key
                && compat::same(&without(g, "eigensymmetry"), &without(p, "eigensymmetry"))
        });
    agree && differing > 0
}
