//! Records of the plane as symcrys writes them.

use serde_json::{Value, json};
use symcrys_next::Sense;
use symcrys_next::plane::{AffineOperationDescription, AffineOperationKind};
use symcrys_next::{Rational, Vector};

/// A number as the pins write it: an integer as an integer, any other value rounded to 12
/// decimals.
pub fn number(r: Rational) -> Value {
    if r.is_integer() {
        json!(r.numer())
    } else {
        json!((r.to_f64() * 1e12).round() / 1e12)
    }
}

pub fn numbers(v: &Vector<Rational, 2>) -> Value {
    Value::Array(v.components().iter().map(|&r| number(r)).collect())
}

fn kind_name(kind: AffineOperationKind) -> &'static str {
    match kind {
        AffineOperationKind::Identity => "identity",
        AffineOperationKind::Translation => "translation",
        AffineOperationKind::Rotation => "rotation",
        AffineOperationKind::Reflection => "reflection",
        AffineOperationKind::GlideReflection => "glide-reflection",
        other => panic!("no operation of the plane is a {other:?}"),
    }
}

/// The record symcrys gives for an operation of a plane group.
pub fn record(d: &AffineOperationDescription<2>) -> Value {
    let mut v = json!({ "kind": kind_name(d.kind), "n": d.linear.n });
    if let Some(sense) = d.linear.sense {
        v["sense"] = json!(if sense == Sense::Plus { "+" } else { "-" });
    }
    if let Some(t) = d.translation {
        v["translation"] = numbers(&t);
    }
    if let Some(location) = d.location {
        v["point"] = numbers(&location.constant);
    }
    if let Some(direction) = d.line_direction() {
        v["direction"] = json!(direction.0);
    }
    if let Some(axis) = d.linear.axis {
        v["axis"] = json!({ "lattice": axis.0 });
    }
    if let Some(g) = d.glide {
        v["glide"] = numbers(&g);
    }
    v
}
