//! Every linear form in letters that the crate writes reads back as the same value, and read with
//! its terms in another order, the constant first among them, as the same value too: the
//! coordinates of every Wyckoff position of every setting of every family, magnetic ones included,
//! the locations of their symmetry elements and of the operations of the groups with translations,
//! and the symbolic Miller indices of every crystal form (`docs/process/conventions.md`, "Linear
//! forms"). The operations, written as coordinates, are read back by `operation_text_audit.rs`.

use std::fmt::{Debug, Display};
use std::str::FromStr;

use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CatalogueKey, Coordinates, Error};

/// The terms of one form, each with its sign (`-x`, `+1/2`), in the order written.
fn terms(form: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for c in form.chars() {
        if matches!(c, '+' | '-') || terms.is_empty() {
            terms.push(String::new());
        }
        terms.last_mut().expect("a term").push(c);
    }
    terms
}

/// The forms separated by commas, the terms of each in the reverse order: the constant, written
/// last or among the negative terms, first.
fn reversed(text: &str) -> String {
    text.split(',')
        .map(|form| {
            let reversed: String = terms(form)
                .into_iter()
                .rev()
                .map(|t| {
                    if t.starts_with('-') {
                        t
                    } else {
                        format!("+{}", t.trim_start_matches('+'))
                    }
                })
                .collect();
            reversed.strip_prefix('+').unwrap_or(&reversed).to_string()
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The value reads back from its text, and from the text with the terms of each form reversed.
/// The count of texts whose order changed.
fn reads_back<T>(context: &str, value: &T) -> usize
where
    T: Display + FromStr<Err = Error> + Debug + PartialEq,
{
    let text = value.to_string();
    assert_eq!(text.parse::<T>().as_ref(), Ok(value), "{context}: {text}");
    let other = reversed(&text);
    assert_eq!(other.parse::<T>().as_ref(), Ok(value), "{context}: {other}");
    usize::from(other != text)
}

/// The coordinates of the Wyckoff positions and the locations of the symmetry elements of every
/// setting of a family: their number, and the number of those whose terms were reordered.
macro_rules! positions_and_elements {
    ($family:ty) => {{
        let (mut count, mut reordered) = (0, 0);
        for &key in <$family as CatalogueKey>::ALL {
            for &s in key.settings() {
                let context = s.to_string();
                for position in s.wyckoff_positions() {
                    for c in position.coordinates() {
                        reordered += reads_back(&context, c);
                        count += 1;
                    }
                }
                for element in s.symmetry_elements() {
                    reordered += reads_back(&context, &element.location);
                    count += 1;
                }
            }
        }
        (count, reordered)
    }};
}

/// The locations of the operations of every setting of a family with translations.
macro_rules! locations {
    ($family:ty) => {{
        let mut count = 0;
        for &key in <$family as CatalogueKey>::ALL {
            for &s in key.settings() {
                for op in s.operations() {
                    let description = op.describe().expect("an operation of the catalogue");
                    if let Some(location) = description.location {
                        reads_back(&s.to_string(), &location);
                        count += 1;
                    }
                }
            }
        }
        count
    }};
}

/// The symbolic Miller indices of the crystal forms of every setting of a family.
macro_rules! indices {
    ($family:ty, $n:literal) => {{
        let (mut count, mut reordered) = (0, 0);
        for &key in <$family as CatalogueKey>::ALL {
            for &s in key.settings() {
                for form in s.crystal_forms::<$n>() {
                    reordered += reads_back(&s.to_string(), form.miller_indices());
                    count += 1;
                }
            }
        }
        (count, reordered)
    }};
}

#[test]
fn every_coordinate_the_crate_writes_reads_back_in_any_order_of_its_terms() {
    let mut count = 0;
    let mut reordered = 0;
    for (c, r) in [
        positions_and_elements!(CrystalClass),
        positions_and_elements!(MagneticPointGroup),
        positions_and_elements!(PlanePointGroup),
        positions_and_elements!(LinePointGroup),
        positions_and_elements!(PlaneGroup),
        positions_and_elements!(FriezeGroup),
        positions_and_elements!(LineGroup),
    ] {
        count += c;
        reordered += r;
    }
    let located = locations!(PlaneGroup) + locations!(FriezeGroup) + locations!(LineGroup);
    assert!(count > 0 && located > 0 && reordered > 0);
    println!("{count} coordinates, {reordered} reordered; {located} locations of operations");
}

#[test]
fn every_index_of_a_crystal_form_reads_back_in_any_order_of_its_terms() {
    let mut count = 0;
    let mut reordered = 0;
    for (c, r) in [
        indices!(CrystalClass, 3),
        indices!(PlanePointGroup, 2),
        indices!(LinePointGroup, 1),
    ] {
        count += c;
        reordered += r;
    }
    assert!(count > 0 && reordered > 0);
    println!("{count} indices of crystal forms, {reordered} reordered");
}

#[test]
fn the_terms_are_reversed_with_their_signs() {
    assert_eq!(reversed("-x+y+1/2,-x,z"), "1/2+y-x,-x,z");
    assert_eq!(reversed("2k-h,0,l"), "-h+2k,0,l");
    assert_eq!(reversed("1-2h"), "-2h+1");
    assert_eq!(
        "1/2+y-x,-x,z".parse::<Coordinates<3>>(),
        "-x+y+1/2,-x,z".parse()
    );
}
