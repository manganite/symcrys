//! Every key, setting, operation and result of the catalogue through `serde`: the value types are
//! read back as the same value, keys and numbers in their text forms; what is read is checked as
//! its constructor checks it; results are written.
#![cfg(feature = "serde")]

use std::fmt::Debug;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use symcrys::crystal_classes::{CrystalClass, CrystalFormType};
use symcrys::frieze_groups::FriezeGroup;
use symcrys::lattices::{
    BravaisLattice, CellParameters, LatticeBasis, PlaneBravaisLattice, PlaneCellParameters,
};
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::{LineCrystalFormType, LinePointGroup};
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::{PlaneCrystalFormType, PlaneCrystalSystem, PlanePointGroup};
use symcrys::{
    AffineGroup, AffineOp, CartesianGroup, CartesianOp, CatalogueKey, CoordinateChange, Hkil, Hkl,
    Inequality, IntrinsicSymmetry, Magnetic, MagneticTensorProperty, MagneticTensorSpec, Matrix,
    OrthogonalMatrix, PointOp, Rational, SymbolicDirection, SymbolicIndex, SymbolicIndices, Tensor,
    TensorKind, TensorProperty, TensorRank, TensorSpec, Tolerance, Uvtw, Uvw, Vector,
    WyckoffDistanceOptions,
};

/// The value written and read back, equal to itself; its JSON.
fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) -> Value {
    let json = serde_json::to_value(value).expect("every value type is written");
    let back: T = serde_json::from_value(json.clone())
        .unwrap_or_else(|e| panic!("{value:?} written as {json} is read back: {e}"));
    assert_eq!(&back, value, "{json}");
    json
}

/// The JSON is refused as a `T`, with a message that names the reason.
fn refused<T: DeserializeOwned + Debug>(reason: &str, json: Value) {
    let text = json.to_string();
    match serde_json::from_value::<T>(json) {
        Ok(read) => panic!("{text} is refused, not read as {read:?}"),
        Err(e) => assert!(e.to_string().contains(reason), "{text}: {e}"),
    }
}

fn keys<K>()
where
    K: CatalogueKey + Serialize + DeserializeOwned + PartialEq + Debug + std::fmt::Display,
{
    for key in K::ALL {
        assert_eq!(round_trip(key), json!(key.to_string()), "{key:?}");
    }
}

#[test]
fn every_key_is_written_in_its_text_form_and_read_back() {
    keys::<CrystalClass>();
    keys::<MagneticPointGroup>();
    keys::<PlaneGroup>();
    keys::<PlanePointGroup>();
    keys::<FriezeGroup>();
    keys::<LinePointGroup>();
    keys::<LineGroup>();
    for key in BlackWhitePointGroup::ALL {
        assert_eq!(round_trip(key), json!(key.to_string()));
    }
}

#[test]
fn every_setting_is_its_key_and_its_number_and_is_read_back() {
    for &class in CrystalClass::ALL {
        for setting in class.settings() {
            let json = round_trip(setting);
            assert_eq!(
                json,
                json!({"key": class.to_string(), "setting": setting.number()})
            );
        }
    }
    for &group in MagneticPointGroup::ALL {
        for setting in group.settings() {
            round_trip(setting);
        }
    }
    for &group in PlaneGroup::ALL {
        for setting in group.settings() {
            round_trip(setting);
        }
    }
    for &group in PlanePointGroup::ALL {
        for setting in group.settings() {
            round_trip(setting);
        }
    }
    for &group in FriezeGroup::ALL {
        for setting in group.settings() {
            round_trip(setting);
        }
    }
    for &group in LinePointGroup::ALL {
        for setting in group.settings() {
            round_trip(setting);
        }
    }
    for &group in LineGroup::ALL {
        for setting in group.settings() {
            round_trip(setting);
        }
    }
}

#[test]
fn a_setting_the_group_does_not_have_or_another_field_is_refused() {
    use symcrys::Setting;
    refused::<Setting<CrystalClass>>(
        "setting 0 does not exist",
        json!({"key": "2", "setting": 0}),
    );
    refused::<Setting<CrystalClass>>(
        "setting 2 does not exist",
        json!({"key": "1", "setting": 2}),
    );
    refused::<Setting<CrystalClass>>(
        "unknown field `axis`",
        json!({"key": "2", "setting": 1, "axis": "b"}),
    );
    refused::<Setting<CrystalClass>>("missing field `setting`", json!({"key": "2"}));
    refused::<Setting<CrystalClass>>(
        "not the symbol of a crystal class",
        json!({"key": "5", "setting": 1}),
    );
    refused::<CrystalClass>("not the symbol of a crystal class", json!("m-3m'"));
    // `p1` is also a frieze and a rod group: a symbol of another family is no line group.
    refused::<Setting<LineGroup>>(
        "setting 2 does not exist",
        json!({"key": "pm", "setting": 2}),
    );
    refused::<LineGroup>("not the symbol of a line group", json!("p11m"));
}

#[test]
fn every_operation_of_the_catalogue_is_read_back() {
    for &class in CrystalClass::ALL {
        for setting in class.settings() {
            for op in setting.operations() {
                let json = round_trip(op);
                assert_eq!(
                    json.as_object().map(serde_json::Map::len),
                    Some(1),
                    "{json}"
                );
            }
            for op in setting.cartesian_operations() {
                round_trip(op);
            }
            for description in setting.describe_operations() {
                round_trip(description);
            }
        }
    }
    for &group in MagneticPointGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                let json = round_trip(op);
                assert!(json["time_reversal"].is_boolean(), "{json}");
            }
            for op in setting.cartesian_operations() {
                round_trip(op);
            }
            for description in setting.describe_operations() {
                round_trip(description);
            }
        }
    }
    for &group in PlaneGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                round_trip(op);
            }
            for description in setting.describe_operations() {
                round_trip(description);
            }
        }
    }
    for &group in PlanePointGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                round_trip(op);
            }
            for description in setting.describe_operations() {
                round_trip(description);
            }
        }
    }
    for &group in FriezeGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                round_trip(op);
            }
            for description in setting.describe_operations() {
                round_trip(description);
            }
            round_trip(&setting.symmetry_elements().to_vec());
        }
    }
    for &group in LinePointGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                round_trip(op);
            }
            for description in setting.describe_operations() {
                round_trip(description);
            }
        }
    }
    for &group in LineGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                round_trip(op);
            }
            for description in setting.describe_operations() {
                round_trip(description);
            }
            round_trip(&setting.symmetry_elements().to_vec());
        }
    }
}

#[test]
fn an_operation_is_checked_as_its_constructor_checks_it() {
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    // W of determinant 2.
    refused::<PointOp<3>>(
        "determinant 2",
        json!({"linear_part": [[2, 0, 0], [0, 1, 0], [0, 0, 1]]}),
    );
    // Time reversal is a part of a magnetic operation, and of no other.
    refused::<PointOp<3>>(
        "no field `time_reversal`",
        json!({"linear_part": identity, "time_reversal": false}),
    );
    refused::<PointOp<3, Magnetic>>(
        "missing field `time_reversal`",
        json!({"linear_part": identity}),
    );
    // A translation is a part of an affine operation, and of no other.
    refused::<PointOp<3>>(
        "no translation part",
        json!({"linear_part": identity, "translation_part": ["0", "0", "0"]}),
    );
    refused::<AffineOp<2>>(
        "missing field `translation_part`",
        json!({"linear_part": [[1, 0], [0, 1]]}),
    );
    // Dimensions.
    refused::<PointOp<3>>(
        "expected a list of 3 elements",
        json!({"linear_part": [[1, 0], [0, 1]]}),
    );
    refused::<AffineOp<2>>(
        "expected a list of 2 elements",
        json!({"linear_part": [[1, 0], [0, 1]], "translation_part": ["1/2"]}),
    );
    // A Cartesian matrix that is not orthogonal is refused where it is checked.
    refused::<OrthogonalMatrix<3>>(
        "is not orthogonal",
        json!([[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
    );
    refused::<CartesianGroup<3>>(
        "is not orthogonal",
        json!({
            "operations": [{"matrix": [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]}],
            "tolerance": 1e-9,
        }),
    );
    // A hyperbolic matrix generates an infinite group.
    refused::<AffineGroup<2>>(
        "more than 240 elements",
        json!([{"linear_part": [[2, 1], [1, 1]], "translation_part": ["0", "0"]}]),
    );
}

#[test]
fn groups_are_their_operations_and_are_read_back() {
    let setting = PlaneGroup::P4mm.settings()[0];
    let group = AffineGroup::new(setting.operations()).expect("a group of the catalogue");
    round_trip(&group);
    let generators = AffineGroup::new(&setting.operations()[1..2]).expect("one generator");
    let back: AffineGroup<2> =
        serde_json::from_value(serde_json::to_value(&generators).expect("written"))
            .expect("read back");
    assert_eq!(back, generators);
    assert!(!back.is_complete());

    let tolerance = Tolerance::new(1e-6).expect("a tolerance");
    for &class in CrystalClass::ALL {
        let group = CartesianGroup::new_with(class.settings()[0].cartesian_operations(), tolerance)
            .expect("a group of the catalogue");
        let json = serde_json::to_value(&group).expect("written");
        assert_eq!(json["tolerance"], json!(1e-6));
        let back: CartesianGroup<3> = serde_json::from_value(json.clone()).expect("read back");
        assert_eq!(back.operations(), group.operations(), "{class:?}");
        assert_eq!(serde_json::to_value(&back).expect("written"), json);
    }
    // The Cartesian values of the plane: an operation, an orthogonal matrix, a group, the
    // description of an operation and the site symmetry of a direction.
    let four = CartesianOp::new([[0.0, -1.0], [1.0, 0.0]], symcrys::NonMagnetic).expect("finite");
    round_trip(&four);
    round_trip(&OrthogonalMatrix::new([[0.0, -1.0], [1.0, 0.0]]).expect("orthogonal"));
    let plane = CartesianGroup::new(&[four]).expect("a group");
    let json = serde_json::to_value(&plane).expect("written");
    let back: CartesianGroup<2> = serde_json::from_value(json).expect("read back");
    assert_eq!(back.operations(), plane.operations());
    round_trip(
        &four
            .describe_with(Tolerance::default())
            .expect("crystallographic"),
    );
    round_trip(
        &plane
            .site_symmetry(Vector::new([1.0, 0.0]))
            .expect("a direction"),
    );
    refused::<CartesianOp<2>>(
        "expected a list of 2 elements",
        json!({"matrix": [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]}),
    );
}

#[test]
fn indices_are_written_in_their_text_form_and_read_back_or_refused() {
    assert_eq!(round_trip(&Hkl([1, -1, 0])), json!("(1-10)"));
    assert_eq!(round_trip(&Uvw([10, 0, -1])), json!("[10,0,-1]"));
    let hkil = Hkl([1, -1, 0]).to_hkil().expect("in range");
    assert_eq!(round_trip(&hkil), json!("(1-100)"));
    let uvtw = Uvw([1, 0, 0]).to_uvtw().expect("in range");
    assert_eq!(round_trip(&uvtw), json!("[2-1-10]"));
    refused::<Hkil>("the third index i is not −(h + k)", json!("(1000)"));
    refused::<Uvtw>("the third index t is not −(u + v)", json!("[1000]"));
    refused::<Hkil>("four Bravais–Miller indices of a face", json!("(100)"));
}

/// The symbolic indices `text` read in the dimension `N`, written in their text form and read back.
fn indices<const N: usize>(texts: &[(&str, &str)]) {
    for &(text, written) in texts {
        let index: SymbolicIndex<N> = text.parse().expect("a symbolic index");
        assert_eq!(round_trip(&index), json!(written), "{text}");
    }
}

/// The indices `text` read in the dimension `N`, written in their text form and read back.
fn symbolic<const N: usize>(texts: &[(&str, &str)]) {
    for &(text, written) in texts {
        let indices: SymbolicIndices<N> = text.parse().expect("indices");
        assert_eq!(round_trip(&indices), json!(written), "{text}");
    }
}

#[test]
fn directions_in_letters_are_read_back_in_their_text_form() {
    let read: SymbolicDirection<3> = "[u2uw]".parse().expect("directions");
    assert_eq!(round_trip(&read), json!("[u,2u,w]"));
    let single: SymbolicDirection<3> = "[1-10]".parse().expect("a direction");
    assert_eq!(round_trip(&single), json!("[1-10]"));
    let plane: SymbolicDirection<2> = "[u-v,v]".parse().expect("directions");
    assert_eq!(round_trip(&plane), json!("[u-v,v]"));
    let line: SymbolicDirection<1> = "[u]".parse().expect("directions");
    assert_eq!(round_trip(&line), json!("[u]"));
    refused::<SymbolicDirection<3>>(
        "in letters (u, v, w) or all of them numbers",
        json!("[1,v,w]"),
    );
}

#[test]
fn inequalities_are_read_back_in_their_text_form_or_refused() {
    let read: Inequality<2> = "2y <= x + 1".parse().expect("an inequality");
    assert_eq!(round_trip(&read), json!("y ≤ (1 + x)/2"));
    let line: Inequality<1> = "0 <= x".parse().expect("an inequality");
    assert_eq!(round_trip(&line), json!("0 ≤ x"));
    // The text of 2x ≤ 2 is read as x ≤ 1, another value.
    let common = Inequality {
        coefficients: [2],
        bound: 2,
    };
    assert!(serde_json::to_value(common).is_err());
    refused::<Inequality<2>>("one inequality in the coordinates x, y", json!("0 ≤ x ≤ 1"));
    let unit = PlaneGroup::P4mm.standard_setting().asymmetric_unit();
    let written = serde_json::to_value(unit.conditions()).expect("written");
    assert_eq!(written[0], json!({"inequalities": ["0 ≤ x", "x ≤ 1/2"]}));
}

#[test]
fn symbolic_indices_and_each_of_their_indices_are_read_back_in_every_dimension() {
    indices::<3>(&[
        ("2k-h", "2k-h"),
        ("i", "-h-k"),
        ("-l+1", "1-l"),
        ("-h+2k", "2k-h"),
    ]);
    indices::<2>(&[("i", "-h-k"), ("k-2h", "k-2h"), ("0", "0")]);
    indices::<1>(&[("-2h+1", "1-2h"), ("h", "h")]);
    symbolic::<3>(&[
        ("h,k,i,l", "h,k,i,l"),
        ("h, h, -2h, l", "h,h,-2h,l"),
        ("0,k,l", "0,k,l"),
    ]);
    symbolic::<2>(&[("h,k,i", "h,k,i"), ("1,1,-2", "1,1,-2"), ("h,0", "h,0")]);
    symbolic::<1>(&[("h", "h"), ("-2h", "-2h")]);
    // A letter beyond the dimension is refused, as `FromStr` refuses it.
    refused::<SymbolicIndex<2>>("a Miller index in the letters hk", json!("l"));
    refused::<SymbolicIndex<1>>("a Miller index in the letter h", json!("k"));
    refused::<SymbolicIndices<2>>("for each of the letters hk", json!("h,k,l"));
    refused::<SymbolicIndices<1>>("for each of the letters h", json!("h,k"));
}

#[test]
fn numbers_matrices_and_tolerances_are_read_back_or_refused() {
    for (num, den) in [
        (0, 1),
        (1, 3),
        (-7, 2),
        (i64::MAX, 1),
        (1, i64::MAX),
        (-i64::MAX, 3),
    ] {
        let r = Rational::new(num, den).expect("in range");
        assert_eq!(round_trip(&r), json!(r.to_string()));
    }
    refused::<Rational>("a divisor or a denominator is zero", json!("1/0"));
    refused::<Rational>("expected a string", json!(0.5));
    round_trip(&Vector::new([1_i64, -2, 3]));
    refused::<Vector<i64, 3>>("expected a list of 3 elements", json!([1, 2]));
    refused::<Vector<i64, 3>>("invalid length 4", json!([1, 2, 3, 4]));
    round_trip(&Matrix::new([[1.5, 0.0], [-0.25, 2.0]]));
    refused::<Matrix<i64, 2>>("invalid length 3", json!([[1, 0], [0, 1], [0, 0]]));
    refused::<Matrix<i64, 2>>("invalid length 3", json!([[1, 0, 0], [0, 1]]));
    let tolerance: Tolerance<symcrys::Operations> = Tolerance::new(1e-4).expect("valid");
    assert_eq!(round_trip(&tolerance), json!(1e-4));
    refused::<Tolerance<symcrys::Operations>>("not -1", json!(-1.0));
    refused::<Tolerance<symcrys::Operations>>("not 0.5", json!(0.5));
}

#[test]
fn cells_and_changes_of_coordinates_are_read_back_or_refused() {
    let cell = CellParameters {
        a: 3.0,
        b: 4.0,
        c: 5.0,
        alpha: 90.0,
        beta: 100.0,
        gamma: 90.0,
    };
    round_trip(&cell);
    round_trip(&cell.lattice_basis().expect("a cell"));
    round_trip(&PlaneCellParameters {
        a: 1.0,
        b: 2.0,
        gamma: 120.0,
    });
    refused::<LatticeBasis<3>>(
        "no inverse of the kind needed",
        json!([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]]),
    );
    for lattice in BravaisLattice::ALL {
        round_trip(&lattice);
        round_trip(&lattice.conventional_cell());
    }
    for lattice in PlaneBravaisLattice::ALL {
        round_trip(&lattice);
    }
    for g in PlanePointGroup::ALL {
        round_trip(&g.standard_setting().cell_restrictions());
    }
    for c in CrystalClass::ALL {
        for s in c.settings() {
            round_trip(&s.cell_restrictions());
        }
    }
    let half = Rational::new(1, 2).expect("in range");
    let p = Matrix::new([
        [Rational::from(1), half],
        [Rational::from(0), Rational::from(1)],
    ]);
    let exact = CoordinateChange::new(p, Vector::new([half, Rational::from(0)])).expect("P");
    let json = round_trip(&exact);
    // A matrix is the list of its rows.
    assert_eq!(json["linear_part"], json!([["1", "1/2"], ["0", "1"]]));
    assert_eq!(json["origin_shift"], json!(["1/2", "0"]));
    refused::<CoordinateChange<2>>(
        "no inverse of the kind needed",
        json!({
            "linear_part": [["1", "1"], ["1", "1"]],
            "origin_shift": ["0", "0"],
        }),
    );
}

#[test]
fn tensors_are_read_back_or_refused() {
    for property in TensorProperty::ALL {
        round_trip(&property);
        round_trip(&property.spec());
    }
    for property in MagneticTensorProperty::ALL {
        round_trip(&property);
        round_trip(&property.spec());
    }
    for rank in TensorRank::ALL {
        assert_eq!(round_trip(&rank), json!(rank.number()));
    }
    refused::<TensorRank>("0 to 4 indices", json!(5));
    // Symmetric index pairs need a rank of at least 2.
    refused::<TensorSpec>(
        "does not apply at the rank",
        json!({
            "rank": 1,
            "kind": TensorKind::Polar.to_string(),
            "intrinsic_symmetry": IntrinsicSymmetry::SymmetricFirstPair.to_string(),
        }),
    );
    let spec = TensorSpec::new(
        TensorRank::try_from(2).expect("rank"),
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricFirstPair,
    )
    .expect("a specification");
    let tensor =
        Tensor::<3>::new(spec, [1.0, 2.0, 3.0, 2.0, 4.0, 5.0, 3.0, 5.0, 6.0]).expect("symmetric");
    round_trip(&tensor);
    round_trip(&MagneticTensorSpec::new(spec, symcrys::TimeParity::Odd));
    let spec_json = serde_json::to_value(spec).expect("written");
    refused::<Tensor<3>>(
        "the number of components is not Nⁿ",
        json!({"spec": spec_json, "components": [1.0, 2.0, 3.0]}),
    );
    for &class in CrystalClass::ALL {
        for property in TensorProperty::ALL {
            serde_json::to_value(class.settings()[0].tensor_form(property.spec()))
                .expect("written");
        }
    }
}

/// The oriented site-symmetry symbol of a position, or the oriented face-symmetry symbol of a
/// crystal form, is written under its key.
fn written_symbol(json: &serde_json::Value, key: &str, symbol: &str) {
    assert_eq!(json[key], json!(symbol));
}

#[test]
fn the_results_of_the_catalogue_are_written() {
    for &class in CrystalClass::ALL {
        for setting in class.settings() {
            for position in setting.wyckoff_positions() {
                let json = serde_json::to_value(position).expect("written");
                assert_eq!(json["letter"], json!(position.letter().to_string()));
                written_symbol(
                    &json,
                    "site_symmetry_symbol",
                    position.site_symmetry_symbol(),
                );
                for coordinates in position.coordinates() {
                    round_trip(coordinates);
                }
            }
            for form in setting.crystal_forms() {
                let json = serde_json::to_value(form).expect("written");
                written_symbol(&json, "face_symmetry_symbol", form.face_symmetry_symbol());
                round_trip(form.miller_indices());
            }
            serde_json::to_value(setting.symbol_positions()).expect("written");
        }
    }
    for &group in MagneticPointGroup::ALL {
        for setting in group.settings() {
            let family = serde_json::to_value(setting.family_group_map()).expect("written");
            assert_eq!(
                family["correspondence"].as_array().map(Vec::len),
                Some(group.order())
            );
            serde_json::to_value(setting.unitary_subgroup()).expect("written");
        }
    }
    for &group in PlaneGroup::ALL {
        for setting in group.settings() {
            serde_json::to_value(setting.wyckoff_positions()).expect("written");
            serde_json::to_value(setting.asymmetric_unit()).expect("written");
            serde_json::to_value(setting.point_group_map()).expect("written");
            let exact = Vector::new([Rational::new(1, 5).expect("a fraction"), Rational::ZERO]);
            round_trip(&setting.orbit(exact).expect("a point"));
            round_trip(&setting.symmetry_elements().to_vec());
            let distances = setting
                .wyckoff_distances(Vector::new([0.1, 0.2]))
                .expect("a point");
            serde_json::to_value(&distances).expect("written");
            let caller = AffineGroup::new(setting.operations()).expect("a group");
            serde_json::to_value(caller.point_group().expect("identified")).expect("written");
            serde_json::to_value(caller.space_group().expect("identified")).expect("written");
            round_trip(
                &caller
                    .site_symmetry(Vector::new([0.1, 0.2]))
                    .expect("a point"),
            );
            round_trip(&caller.orbit(Vector::new([0.1, 0.2])).expect("a point"));
        }
    }
    for &group in PlanePointGroup::ALL {
        for setting in group.settings() {
            serde_json::to_value(setting.wyckoff_positions()).expect("written");
            serde_json::to_value(setting.crystal_forms()).expect("written");
            round_trip(&setting.site_symmetry(Uvw([1, 0])).expect("a direction"));
            round_trip(&setting.orbit(Hkl([2, 1])).expect("a face"));
        }
    }
    for &group in FriezeGroup::ALL {
        for setting in group.settings() {
            serde_json::to_value(setting.wyckoff_positions()).expect("written");
            serde_json::to_value(setting.asymmetric_unit()).expect("written");
            serde_json::to_value(setting.point_group_map()).expect("written");
        }
    }
    for &class in CrystalClass::ALL {
        let group =
            CartesianGroup::new(class.settings()[0].cartesian_operations()).expect("a group");
        serde_json::to_value(group.point_group()).expect("written");
        for description in group.describe_operations().expect("described") {
            round_trip(&description);
        }
        round_trip(
            &group
                .site_symmetry(Vector::new([0.3, 0.5, 0.8]))
                .expect("a direction"),
        );
        round_trip(
            &group
                .orbit(Vector::new([0.3, 0.5, 0.8]))
                .expect("a direction"),
        );
    }
    round_trip(&WyckoffDistanceOptions::<2>::default());
    round_trip(
        &WyckoffDistanceOptions::default().lattice_basis(
            PlaneCellParameters {
                a: 1.0,
                b: 2.0,
                gamma: 90.0,
            }
            .lattice_basis()
            .expect("a cell"),
        ),
    );
}

/// A magnetic Wyckoff position is written with the fields of a Wyckoff position, its operations
/// those of the magnetic group, and its moments.
#[test]
fn the_symmetry_elements_of_magnetic_point_groups_are_written_with_their_time_reversal() {
    for &group in MagneticPointGroup::ALL {
        for setting in group.settings() {
            let elements = round_trip(&setting.symmetry_elements().to_vec());
            let written: Vec<Option<bool>> = elements
                .as_array()
                .expect("a list")
                .iter()
                .map(|e| e["has_time_reversal"].as_bool())
                .collect();
            let held: Vec<Option<bool>> = setting
                .symmetry_elements()
                .iter()
                .map(|e| Some(e.has_time_reversal))
                .collect();
            assert_eq!(written, held, "{setting}");
        }
    }
}

#[test]
fn the_wyckoff_positions_of_the_magnetic_point_groups_are_written_with_their_own_operations() {
    for &group in MagneticPointGroup::ALL {
        for setting in group.settings() {
            for position in setting.wyckoff_positions() {
                let json = serde_json::to_value(position).expect("written");
                let fields: Vec<&str> = json
                    .as_object()
                    .expect("an object")
                    .keys()
                    .map(String::as_str)
                    .collect();
                assert_eq!(
                    fields,
                    [
                        "coordinates",
                        "letter",
                        "moments",
                        "multiplicity",
                        "site_symmetry_operations",
                        "site_symmetry_symbol"
                    ]
                );
                written_symbol(
                    &json,
                    "site_symmetry_symbol",
                    position.site_symmetry_symbol(),
                );
                assert_eq!(
                    json["site_symmetry_operations"],
                    json!(position.site_symmetry_operations())
                );
            }
        }
    }
}

#[test]
fn the_description_of_an_operation_of_space_is_written_with_its_intrinsic_translation_and_inversion_point()
 {
    let half = Rational::new(1, 2).expect("a fraction");
    let zero = Rational::ZERO;
    let quarter = Rational::new(1, 4).expect("a fraction");
    // y + 1/2, −x, −z + 1/2: the rotoinversion 4̄ with the inversion point (1/4, −1/4, 1/4).
    let rotoinversion = AffineOp::new(
        Matrix::new([[0, 1, 0], [-1, 0, 0], [0, 0, -1]]),
        Vector::new([half, zero, half]),
        symcrys::NonMagnetic,
    )
    .expect("an operation");
    let json = round_trip(&rotoinversion.describe().expect("described"));
    assert_eq!(json["kind"], json!("rotoinversion"), "{json}");
    assert_eq!(
        json["inversion_point"],
        serde_json::to_value(Vector::new([quarter, -quarter, quarter])).expect("written"),
        "{json}"
    );
    // −x + 1/2, −y, z + 1/2: the screw rotation 2₁ along 1/4,0,z.
    let screw = AffineOp::new(
        Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]),
        Vector::new([half, zero, half]),
        symcrys::NonMagnetic,
    )
    .expect("an operation");
    let json = round_trip(&screw.describe().expect("described"));
    assert_eq!(json["kind"], json!("screw rotation"), "{json}");
    assert_eq!(
        json["intrinsic_translation"],
        serde_json::to_value(Vector::new([zero, zero, half])).expect("written"),
        "{json}"
    );
}

#[test]
fn the_results_of_the_groups_of_one_dimension_are_written() {
    for &group in LinePointGroup::ALL {
        for setting in group.settings() {
            serde_json::to_value(setting.wyckoff_positions()).expect("written");
            serde_json::to_value(setting.symbol_positions()).expect("written");
            for form in setting.crystal_forms() {
                let json = serde_json::to_value(form).expect("written");
                assert_eq!(json["form_type"], json!(form.form_type().to_string()));
                round_trip(form.miller_indices());
            }
            round_trip(&setting.site_symmetry(Uvw([1])).expect("a direction"));
            round_trip(&setting.orbit(Uvw([1])).expect("a direction"));
        }
    }
    for &group in LineGroup::ALL {
        for setting in group.settings() {
            serde_json::to_value(setting.point_group_map()).expect("written");
            serde_json::to_value(setting.asymmetric_unit()).expect("written");
            let caller = AffineGroup::new(setting.operations()).expect("a group");
            let exact = Vector::new([Rational::new(1, 5).expect("a fraction")]);
            round_trip(&caller.site_symmetry(exact).expect("a point"));
            round_trip(&caller.orbit(exact).expect("a point"));
        }
    }
}

#[test]
fn a_tensor_is_read_by_its_form_and_every_tensor_the_crate_holds_is_read_back() {
    let spec = TensorSpec::new(
        TensorRank::try_from(2).expect("rank"),
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricFirstPair,
    )
    .expect("a specification");
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let turn =
        OrthogonalMatrix::new([[c, -c, 0.0], [c, c, 0.0], [0.0, 0.0, 1.0]]).expect("a rotation");
    // Made at the tolerance 0.995 with a deviation of 0.99 of the largest component, the tensor
    // turned by 45° about z has one of 1.96.
    let tensor = Tensor::<3>::new_with(
        spec,
        [0.0, 1.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0],
        Tolerance::new(0.995).expect("valid"),
    )
    .expect("within 0.995");
    round_trip(&tensor);
    round_trip(&tensor.rotated(&turn).expect("rotated"));
    // Components without the intrinsic symmetry are read as they are: it is checked by `new`.
    let spec_json = serde_json::to_value(spec).expect("written");
    let read: Tensor<3> = serde_json::from_value(
        json!({"spec": spec_json, "components": [1.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]}),
    )
    .expect("read by its form");
    assert_eq!(read.components()[1], -1.0);
}

#[test]
fn an_orthogonal_matrix_is_read_at_the_largest_tolerance_of_operations() {
    round_trip(
        &OrthogonalMatrix::new_with(
            [[1.0001, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            Tolerance::new(1e-3).expect("valid"),
        )
        .expect("within 1e-3"),
    );
    // |MᵀM − 1| of 0.2321 and 0.2544, either side of the bound √2/6 ≈ 0.2357.
    let _ = serde_json::from_value::<OrthogonalMatrix<3>>(json!([
        [1.11, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0]
    ]))
    .expect("below the bound");
    refused::<OrthogonalMatrix<3>>(
        "is not orthogonal",
        json!([[1.12, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
    );
}

#[test]
fn null_is_no_absent_field_of_an_operation() {
    let identity = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    refused::<PointOp<3>>(
        "no translation part",
        json!({"linear_part": identity, "translation_part": null}),
    );
    refused::<PointOp<3>>(
        "expected a boolean",
        json!({"linear_part": identity, "time_reversal": null}),
    );
    refused::<PointOp<3, Magnetic>>(
        "expected a boolean",
        json!({"linear_part": identity, "time_reversal": null}),
    );
    refused::<AffineOp<3>>(
        "invalid type: null",
        json!({"linear_part": identity, "translation_part": null}),
    );
    refused::<CartesianOp<3>>(
        "expected a boolean",
        json!({"matrix": [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], "time_reversal": null}),
    );
}

#[test]
fn a_number_that_is_not_finite_is_refused_in_any_format() {
    use serde::Deserialize;
    use serde::de::IntoDeserializer;
    use serde::de::value::Error;
    let rows = || {
        vec![
            vec![f64::NAN, 0.0, 0.0],
            vec![0.0, 1.0, 0.0],
            vec![0.0, 0.0, f64::INFINITY],
        ]
    };
    assert!(
        LatticeBasis::<3>::deserialize(
            rows().into_deserializer() as serde::de::value::SeqDeserializer<_, Error>
        )
        .is_err()
    );
    assert!(
        OrthogonalMatrix::<3>::deserialize(
            rows().into_deserializer() as serde::de::value::SeqDeserializer<_, Error>
        )
        .is_err()
    );
    for x in [f64::NAN, f64::INFINITY] {
        let read = Tolerance::<symcrys::Operations>::deserialize(
            IntoDeserializer::<Error>::into_deserializer(x),
        );
        assert!(read.is_err(), "{x}");
    }
}

#[test]
fn a_value_whose_text_form_reads_back_as_another_is_not_written() {
    use symcrys::{OperationDescription, OperationKind, Uvw};
    let seven = OperationDescription::<3> {
        kind: OperationKind::Identity,
        n: 7,
        axis: None,
        sense: None,
        has_time_reversal: false,
    };
    assert!(serde_json::to_value(seven).is_err());
    assert!(serde_json::to_value(Uvw([i64::MIN, 0, 0])).is_err());
}

#[test]
fn enums_are_written_in_kebab_case_and_lattice_cells_by_their_symbol() {
    use symcrys::Voigt;
    use symcrys::crystal_classes::CrystalSystem;
    use symcrys::lattices::LatticeCell;
    assert_eq!(round_trip(&CrystalSystem::Triclinic), json!("triclinic"));
    assert_eq!(round_trip(&LatticeCell::AP), json!("aP"));
    let json = round_trip(&BravaisLattice::HR.conventional_cell());
    assert!(json.get("hR").is_some(), "{json}");
    let json = round_trip(&Voigt::ThreeBySix([[0.0; 6]; 3]));
    assert!(json.get("three-by-six").is_some(), "{json}");
}

#[test]
fn every_kind_of_crystal_form_is_written_in_its_text_form_and_read_back() {
    for t in CrystalFormType::ALL {
        assert_eq!(round_trip(&t), json!(t.to_string()));
    }
    for t in PlaneCrystalFormType::ALL {
        assert_eq!(round_trip(&t), json!(t.to_string()));
    }
    for t in LineCrystalFormType::ALL {
        assert_eq!(round_trip(&t), json!(t.to_string()));
    }
}

#[test]
fn every_axial_system_is_written_in_its_text_form_and_read_back() {
    use symcrys::lattices::AxialSystem;
    for axes in AxialSystem::ALL {
        assert_eq!(round_trip(&axes), json!(axes.to_string()));
    }
    assert_eq!(
        round_trip(&AxialSystem::Rhombohedral),
        json!("rhombohedral axes")
    );
    refused::<AxialSystem>(
        "AxialSystem::deserialize: \"hexagonal\" is not an axial system",
        json!("hexagonal"),
    );
}

#[test]
fn every_crystal_system_family_and_lattice_system_is_written_in_its_text_form_and_read_back() {
    use symcrys::crystal_classes::{CrystalFamily, CrystalSystem};
    use symcrys::lattices::{LatticeSystem, PlaneLatticeSystem};
    use symcrys::plane_point_groups::PlaneCrystalFamily;
    for x in CrystalSystem::ALL {
        assert_eq!(round_trip(&x), json!(x.to_string()));
    }
    for x in PlaneCrystalSystem::ALL {
        assert_eq!(round_trip(&x), json!(x.to_string()));
    }
    for x in CrystalFamily::ALL {
        assert_eq!(round_trip(&x), json!(x.to_string()));
    }
    for x in PlaneCrystalFamily::ALL {
        assert_eq!(round_trip(&x), json!(x.to_string()));
    }
    for x in LatticeSystem::ALL {
        assert_eq!(round_trip(&x), json!(x.to_string()));
    }
    for x in PlaneLatticeSystem::ALL {
        assert_eq!(round_trip(&x), json!(x.to_string()));
    }
    assert_eq!(round_trip(&CrystalSystem::Trigonal), json!("trigonal"));
    assert_eq!(
        round_trip(&PlaneLatticeSystem::Rectangular),
        json!("rectangular")
    );
    // Read as `FromStr` reads it: in any case, and by the second name that print gives.
    let read: LatticeSystem = serde_json::from_value(json!("Anorthic")).expect("read");
    assert_eq!(read, LatticeSystem::Triclinic);
    let read: CrystalSystem = serde_json::from_value(json!("anorthic")).expect("read");
    assert_eq!(read, CrystalSystem::Triclinic);
    refused::<CrystalSystem>(
        "CrystalSystem::deserialize: \"rhombohedral\" is not a crystal system",
        json!("rhombohedral"),
    );
    refused::<PlaneCrystalSystem>(
        "PlaneCrystalSystem::deserialize: \"monoclinic\" is not a crystal system of the plane",
        json!("monoclinic"),
    );
}

#[test]
fn options_read_from_what_is_given_and_default_the_rest() {
    let read: WyckoffDistanceOptions<2> = serde_json::from_value(json!({})).expect("defaults");
    assert_eq!(read, WyckoffDistanceOptions::default());
    // A tolerance that was given stays given, also where it is the default.
    let given = WyckoffDistanceOptions::<2>::default().tolerance(Tolerance::default());
    assert_ne!(given, read);
    round_trip(&given);
}

#[test]
fn every_derived_enum_writes_its_variants_in_kebab_case() {
    use symcrys::VoigtFactor;
    use symcrys::lattices::{CentredOrthorhombicCell, RhombohedralCell};
    assert_eq!(round_trip(&VoigtFactor::Two), json!("two"));
    assert_eq!(
        round_trip(&CentredOrthorhombicCell::Primitive),
        json!("primitive")
    );
    assert_eq!(
        round_trip(&RhombohedralCell::Rhombohedral),
        json!("rhombohedral")
    );
}

#[test]
fn every_cell_named_by_print_is_written_in_its_text_form() {
    use symcrys::lattices::{
        BodyCentredTetragonalCell, CentredCubicCell, HexagonalCell, LatticeCell,
        PrimitiveTetragonalCell, RhombohedralCell, RhombohedralSetting, TripleHexagonalCell,
    };
    fn every<T>(all: &[T])
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug + std::fmt::Display,
    {
        for x in all {
            assert_eq!(round_trip(x), json!(x.to_string()), "{x:?}");
        }
    }
    every(&TripleHexagonalCell::ALL);
    every(&PrimitiveTetragonalCell::ALL);
    every(&BodyCentredTetragonalCell::ALL);
    every(&HexagonalCell::ALL);
    every(&CentredCubicCell::ALL);
    assert_eq!(round_trip(&HexagonalCell::H3), json!("H3"));
    // A cell of a lattice holds the text of its cell.
    assert_eq!(
        round_trip(&LatticeCell::HP(HexagonalCell::C1)),
        json!({"hP": "C1"})
    );
    assert_eq!(
        round_trip(&RhombohedralCell::Hexagonal(
            TripleHexagonalCell::R2,
            RhombohedralSetting::Reverse
        )),
        json!({"hexagonal": ["R2", "reverse"]})
    );
    // Read as `FromStr` reads it: a subscript of print.
    let read: PrimitiveTetragonalCell = serde_json::from_value(json!("C₂")).expect("read");
    assert_eq!(read, PrimitiveTetragonalCell::C2);
    refused::<HexagonalCell>(
        "HexagonalCell::deserialize: \"h4\" is not a cell of an hP lattice",
        json!("h4"),
    );
}

#[test]
fn every_kind_of_operation_and_of_symmetry_element_is_written_in_its_text_form() {
    use symcrys::{AffineOperationKind, OperationKind, Sense, SymmetryElementKind};
    fn every<T>(all: &[T])
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug + std::fmt::Display,
    {
        for x in all {
            assert_eq!(round_trip(x), json!(x.to_string()), "{x:?}");
        }
    }
    every(&OperationKind::ALL);
    every(&AffineOperationKind::ALL);
    every(&SymmetryElementKind::ALL);
    every(&Sense::ALL);
    assert_eq!(round_trip(&Sense::Minus), json!("negative"));
    assert_eq!(
        round_trip(&AffineOperationKind::GlideReflection),
        json!("glide reflection")
    );
    assert_eq!(
        round_trip(&SymmetryElementKind::Centre),
        json!("inversion centre")
    );
    // Read as `FromStr` reads it: a printed name of the element.
    let read: SymmetryElementKind = serde_json::from_value(json!("Mirror Plane")).expect("read");
    assert_eq!(read, SymmetryElementKind::Mirror);
    refused::<AffineOperationKind>(
        "AffineOperationKind::deserialize: \"screw_rotation\" is not a kind of operation",
        json!("screw_rotation"),
    );
}

#[test]
fn a_field_a_struct_does_not_have_is_refused() {
    refused::<WyckoffDistanceOptions<2>>("unknown field `tolerence`", json!({"tolerence": 1e-3}));
    refused::<PlaneCellParameters>(
        "unknown field `c`",
        json!({"a": 1.0, "b": 1.0, "gamma": 90.0, "c": 1.0}),
    );
}

#[test]
fn the_elements_along_a_direction_are_written_with_the_axis_only_in_space() {
    let along = |json: Value| json[0]["directions"][0].clone();
    // 3̄m1 along [001]: the rotation 3 and the rotoinversion 3̄; along [1-10] nothing.
    let positions = serde_json::to_value(CrystalClass::Bar3M.standard_setting().symbol_positions())
        .expect("written");
    assert_eq!(
        along(positions.clone()),
        json!({ "direction": "[001]", "rotation": 3, "rotoinversion": 3, "has_mirror": false })
    );
    assert_eq!(
        positions[2]["directions"][0],
        json!({ "direction": "[1-10]", "has_mirror": false })
    );
    // In the plane and on the line a direction has its mirror only.
    let plane = serde_json::to_value(PlanePointGroup::_4Mm.standard_setting().symbol_positions())
        .expect("written");
    assert_eq!(
        along(plane),
        json!({ "direction": "[10]", "has_mirror": true })
    );
    let line = serde_json::to_value(LinePointGroup::M.standard_setting().symbol_positions())
        .expect("written");
    assert_eq!(
        along(line),
        json!({ "direction": "[1]", "has_mirror": true })
    );
}

#[test]
fn a_refusal_of_the_crate_names_the_deserialization_the_caller_called() {
    use symcrys::{Points, Setting};
    refused::<Setting<CrystalClass>>(
        "Setting::deserialize: setting 0 does not exist",
        json!({"key": "2", "setting": 0}),
    );
    refused::<CrystalClass>(
        "CrystalClass::deserialize: \"m-3m'\" is not",
        json!("m-3m'"),
    );
    refused::<Hkl<3>>("Hkl::deserialize: \"(1)\" is not", json!("(1)"));
    refused::<Tolerance<Points>>(
        "Tolerance::deserialize: the tolerance for points",
        json!(-1.0),
    );
    refused::<PointOp<2>>(
        "SymOp::deserialize: the linear part",
        json!({"linear_part": [[2, 0], [0, 1]]}),
    );
    refused::<TensorRank>("TensorRank::deserialize: ", json!(9));
}
