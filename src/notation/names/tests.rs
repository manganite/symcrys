use std::borrow::Cow;

use super::{find_name, normal, writes};

#[test]
fn a_name_is_compared_in_one_normal_form_whether_or_not_it_is_written_in_it() {
    let words = |text: &str| {
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        words.join(" ")
    };
    // In the normal form already (borrowed) and not (made anew): the words in lower case,
    // separated by one space.
    for text in [
        "unique axis c",
        " rhombohedral axes ",
        "2/m",
        "",
        "Unique axis C",
        "hexagonal  axes",
        "hexagonal\taxes",
        "hexagonal\u{b}axes",
        "hexagonal\u{a0}axes",
        "\u{397}exagonal axes",
        "unique axis \u{212a}",
        " \n ",
    ] {
        assert_eq!(normal(text), words(text), "{text:?}");
    }
    assert!(matches!(normal(" unique axis c "), Cow::Borrowed(_)));
    assert!(matches!(normal("unique  axis c"), Cow::Owned(_)));
    assert!(matches!(normal("unique axis C"), Cow::Owned(_)));
}

#[test]
fn a_hyphen_and_a_space_stand_for_each_other_and_for_nothing_else() {
    for (written, text) in [
        ("tetragonal prism", "tetragonal-prism"),
        ("rhomb-dodecahedron", "rhomb dodecahedron"),
        (
            "tetrahedral pentagon-dodecahedron",
            "tetrahedral-pentagon dodecahedron",
        ),
        ("C1", "c1"),
    ] {
        assert!(writes(written, written) || written != normal(written));
        assert!(writes(written, text), "{text}");
    }
    // A `-` that joins no two words, a second one, and words that nothing joins.
    for (written, text) in [
        ("a", "-a"),
        ("cubic", "cubic-"),
        ("tetragonal prism", "tetragonal--prism"),
        ("tetragonal prism", "tetragonal - prism"),
        ("tetragonal prism", "tetragonalprism"),
        ("tetragonal prism", "tetragonal_prism"),
        ("C1", "c 1"),
        ("1", "-1"),
    ] {
        assert!(!writes(written, text), "{text}");
    }
}

#[test]
fn another_name_is_read_with_the_tolerance_of_the_written_one() {
    let read = |text| find_name(text, &["mirror"], [("mirror plane", "mirror")]);
    for text in ["mirror", " Mirror ", "Mirror\u{a0}Plane", "mirror-plane"] {
        assert_eq!(read(text), Some("mirror"), "{text}");
    }
    for text in ["", "plane", "mirror planes", "mirror  - plane"] {
        assert_eq!(read(text), None, "{text}");
    }
}
