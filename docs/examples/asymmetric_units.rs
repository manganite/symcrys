//! The asymmetric units of two plane groups and of a frieze group: the conditions of each with
//! their inequalities (m,n)·(x,y) ≤ c, and the vertices and unbounded directions of the region.

use symcrys::frieze_groups::FriezeGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::{AsymmetricUnit, Rational, Vector};

/// The coordinates of a vertex, separated by commas.
fn point(x: &Vector<Rational, 2>) -> String {
    let coordinates = x.components().map(|c| c.to_string());
    coordinates.join(",")
}

/// The conditions with their inequalities, the vertices and, for an unbounded unit, the directions.
fn show(unit: &AsymmetricUnit<2>) {
    for condition in unit.conditions() {
        let inequalities: Vec<String> = condition
            .inequalities()
            .iter()
            .map(|e| {
                let [a, b] = e.coefficients;
                format!("({a},{b})·(x,y) ≤ {}", e.bound)
            })
            .collect();
        println!("  {condition}: {}", inequalities.join(", "));
    }
    let vertices: Vec<String> = unit.vertices().iter().map(point).collect();
    println!("  vertices {}", vertices.join("; "));
    if !unit.directions().is_empty() {
        let directions: Vec<String> = unit
            .directions()
            .iter()
            .map(|d| d.components().map(|c| c.to_string()).join(","))
            .collect();
        println!("  directions {}", directions.join("; "));
    }
}

fn main() -> Result<(), symcrys::Error> {
    for symbol in ["p4gm", "p6mm"] {
        let setting = symbol.parse::<PlaneGroup>()?.standard_setting();
        println!("{setting}:");
        show(setting.asymmetric_unit());
    }
    let p11m = "p11m".parse::<FriezeGroup>()?.standard_setting();
    println!("frieze group {p11m}:");
    show(p11m.asymmetric_unit());
    Ok(())
}
