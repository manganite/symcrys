//! Reading normalises the spelling only, and no symbol names two groups or two settings without
//! the default.

use super::*;

#[test]
fn reading_drops_spaces_and_keeps_the_case_of_the_lattice_letter() {
    assert_eq!(" p 2 m g ".parse::<PlaneGroup>(), Ok(PlaneGroup::P2mg));
    assert_eq!(
        "p\u{2009}4\u{2009}g\u{2009}m".parse::<PlaneGroup>(),
        Ok(PlaneGroup::P4gm)
    );
    for text in ["P2mg", "p2gm", "pm1", "p 2", "", "2mm", "mm"] {
        let read = text.parse::<PlaneGroup>();
        if text == "p 2" {
            assert_eq!(read, Ok(PlaneGroup::P2));
        } else {
            assert!(matches!(read, Err(Error::Parse { .. })), "{text}: {read:?}");
        }
    }
    assert_eq!("3 1 m".parse::<PlanePointGroup>(), Ok(PlanePointGroup::_3M));
    assert_eq!(
        "3 m".parse::<Setting<PlanePointGroup>>(),
        Ok(PlanePointGroup::_3M.default_setting())
    );
    for text in ["mm", "p2mm", "3M", "-3m", "31", "m1"] {
        assert!(
            matches!(text.parse::<PlanePointGroup>(), Err(Error::Parse { .. })),
            "{text}"
        );
    }
}

#[test]
fn no_symbol_names_two_groups_or_two_settings_without_the_default() {
    for (name, named) in group_index() {
        assert_eq!(named.len(), 1, "{name}");
    }
    for (name, named) in point_index() {
        let groups: Vec<PlanePointGroup> = named.iter().map(|&(g, _)| g).collect();
        assert!(groups.windows(2).all(|w| w[0] == w[1]), "{name}");
        assert!(
            named.len() == 1 || named.iter().any(|&(_, i)| i == 1),
            "{name}"
        );
    }
    // A symbol that names two settings without the default, or two groups, which no symbol of
    // the crate does, is refused as ambiguous.
    let index: Index<PlanePointGroup> = HashMap::from([(
        "x".to_string(),
        vec![(PlanePointGroup::_3M, 2), (PlanePointGroup::_3M, 3)],
    )]);
    assert!(matches!(
        find::<PlanePointGroup>("x", &index, POINT_GROUP),
        Err(Error::Ambiguous { .. })
    ));
    let index: Index<PlanePointGroup> = HashMap::from([(
        "x".to_string(),
        vec![(PlanePointGroup::_3M, 1), (PlanePointGroup::_6, 1)],
    )]);
    assert!(matches!(
        find::<PlanePointGroup>("x", &index, POINT_GROUP),
        Err(Error::Ambiguous { .. })
    ));
}
