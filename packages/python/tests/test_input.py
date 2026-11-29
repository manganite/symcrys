"""The conversion of Python input must not change its meaning (#237).

Expected values are the contract of the layer (``GUIDE.md``, "The Python layer"): input whose
conversion would change its meaning is refused.
"""

from __future__ import annotations

import re
from typing import Any

import numpy as np
import pytest

import symcrys
from symcrys import magnetic, plane
from symcrys._convert import camel

AXIAL = {"rank": 1, "kind": "axial", "intrinsic": "none"}


# --- keys that name the same field ----------------------------------------------------------------


@pytest.mark.parametrize(
    "spec",
    [
        {**AXIAL, "time_parity": "odd", "timeParity": "even"},
        {**AXIAL, "timeParity": "even", "time_parity": "odd"},
    ],
    ids=["snake first", "camel first"],
)
def test_two_keys_for_one_field_are_refused_in_either_order(spec: dict[str, Any]) -> None:
    # Both dicts hold the same contradiction; if the later key won, the answer would be 3 components or none.
    with pytest.raises(symcrys.SymcrysError, match=r"time_parity.*timeParity|timeParity.*time_parity"):
        magnetic.tensor_form("11'", spec)


def test_two_keys_for_one_field_are_refused_in_the_crystallographic_module() -> None:
    spec = {"rank": 1, "kind": "polar", "intrinsic": "none", "time_parity": "even", "timeParity": "even"}
    with pytest.raises(symcrys.SymcrysError, match=r"time_parity.*timeParity|timeParity.*time_parity"):
        symcrys.tensor_form("4", spec)


def test_two_keys_for_one_field_are_refused_in_a_cell() -> None:
    with pytest.raises(symcrys.SymcrysError, match=r"cell_choice.*cellChoice|cellChoice.*cell_choice"):
        symcrys.cell_transformation("mP", {"cell_choice": 1, "cellChoice": 2}, {})


def test_two_keys_for_one_field_are_refused_in_an_operation() -> None:
    # If the later key won, this would be the identity with time reversal, the group 11'.
    op = {"cartesian": np.eye(3), "time_reversal": False, "timeReversal": True}
    with pytest.raises(symcrys.SymcrysError, match=r"time_reversal.*timeReversal|timeReversal.*time_reversal"):
        magnetic.point_group_of([op])


# --- arrays ---------------------------------------------------------------------------------------


def test_a_masked_array_with_masked_values_is_refused() -> None:
    # Taken, the masked value 2 would be used as if it were not masked.
    with pytest.raises(symcrys.SymcrysError, match="mask"):
        symcrys.rotate_tensor(np.ma.array([1.0, 2.0, 3.0], mask=[False, True, False]), np.eye(3), "pyroelectric")


def test_a_masked_point_is_refused_in_the_plane() -> None:
    with pytest.raises(symcrys.SymcrysError):
        plane.site_symmetry("p4", point=np.ma.array([0.1, 0.2], mask=[False, True]))


def test_a_masked_array_without_masked_values_is_taken() -> None:
    got = symcrys.rotate_tensor(np.ma.array([1.0, 2.0, 3.0], mask=[False, False, False]), np.eye(3), "pyroelectric")
    assert got.tolist() == [1.0, 2.0, 3.0]


def test_an_integer_that_a_double_would_round_is_refused_in_a_list_of_floats() -> None:
    # 2**53 + 1 has no double; converted, it would become 9007199254740992.0 without an error.
    with pytest.raises(symcrys.SymcrysError):
        symcrys.rotate_tensor([2**53 + 1, 1.0, 2.0], np.eye(3), "pyroelectric")


@pytest.mark.parametrize(
    "call",
    [
        lambda: symcrys.rotate_tensor(np.array([2**53 + 1, 1, 2]), np.eye(3), "pyroelectric"),
        lambda: plane.orbit("4mm", uv=np.array([2**53 + 1, 1])),
    ],
    ids=["symcrys int64 array", "plane int64 array"],
)
def test_an_integer_array_beyond_2_53_is_refused(call: Any) -> None:
    with pytest.raises(symcrys.SymcrysError):
        call()


def test_strings_are_refused_as_a_point_of_the_plane() -> None:
    with pytest.raises(symcrys.SymcrysError):
        plane.site_symmetry("p4", point=np.array(["0.1", "0.2"]))


def test_a_key_that_is_not_a_string_is_refused() -> None:
    with pytest.raises(symcrys.SymcrysError):
        symcrys.tensor_form("4", {1: "x", "rank": 1, "kind": "polar", "intrinsic": "none"})  # type: ignore[dict-item]


def test_an_empty_record_of_the_wrong_shape_is_refused() -> None:
    a = np.empty((3, 0, 4))
    with pytest.raises(symcrys.SymcrysError, match="shape"):
        symcrys.point_group_of(symcrys.Operations(a, a))  # type: ignore[arg-type]


def test_an_empty_record_of_the_right_shape_is_the_group_1() -> None:
    empty = np.empty((0, 3, 3))
    assert symcrys.point_group_of(symcrys.Operations(empty.astype(np.int64), empty)) == {"key": "1", "setting": 1}


def test_strings_are_refused_as_a_stack_of_matrices() -> None:
    # The same data in the field cartesian is refused already.
    digits = np.array([[["1", "0", "0"], ["0", "1", "0"], ["0", "0", "1"]]])
    with pytest.raises(symcrys.SymcrysError):
        symcrys.point_group_of(digits)


def test_an_empty_mask_is_refused_as_any_mask_of_the_wrong_length() -> None:
    ops = symcrys.operations("4mm")
    with pytest.raises(IndexError, match="a mask of 0 values for 8 operations"):
        ops[np.zeros(0, dtype=bool)]


@pytest.mark.parametrize("shape", [(1, 9), (1, 3, 3)])
def test_to_voigt_refuses_a_rank_2_tensor_in_another_shape(shape: tuple[int, ...]) -> None:
    # The docstring names (9,) and (3, 3); (2, 9), (1, 9) and (1, 3, 3) are refused, not flattened.
    spec = {"rank": 2, "kind": "polar", "intrinsic": "symmetric-first-pair"}
    with pytest.raises(symcrys.SymcrysError):
        symcrys.to_voigt(np.diag([1.0, 2.0, 3.0]).reshape(shape), spec, factors=[1])


@pytest.mark.parametrize("shape", [(9,), (3, 3)])
def test_to_voigt_takes_a_rank_2_tensor_in_its_shapes(shape: tuple[int, ...]) -> None:
    spec = {"rank": 2, "kind": "polar", "intrinsic": "symmetric-first-pair"}
    got = symcrys.to_voigt(np.diag([1.0, 2.0, 3.0]).reshape(shape), spec, factors=[1])
    assert got.tolist() == [1.0, 2.0, 3.0, 0.0, 0.0, 0.0]


# --- NumPy scalars --------------------------------------------------------------------------------


def test_a_numpy_scalar_that_is_exactly_a_double_is_taken() -> None:
    # np.longdouble(1) is exactly 1.0, and is taken as it.
    want = symcrys.lattice_from_parameters(1.0, 1, 1, 90, 90, 90)
    got = symcrys.lattice_from_parameters(np.longdouble(1), 1, 1, 90, 90, 90)  # type: ignore[arg-type]
    assert got.tolist() == want.tolist()


@pytest.mark.skipif(np.finfo(np.longdouble).eps == np.finfo(np.float64).eps, reason="long double is a double here")
def test_a_numpy_scalar_that_a_double_would_round_is_refused() -> None:
    with pytest.raises(symcrys.SymcrysError):
        symcrys.lattice_from_parameters(np.longdouble(1) + np.longdouble(2) ** -60, 1, 1, 90, 90, 90)  # type: ignore[arg-type]


# --- the same contract in every module and for every kind of input -------------------------------


def test_a_key_that_is_not_a_snake_case_name_is_not_read_as_a_field_in_the_plane() -> None:
    # "translation_" is passed as it is, not as "translation", and the record refuses it.
    op = {"matrix": np.eye(2, dtype=np.int64), "translation": [0, 0], "translation_": [0.5, 0]}
    with pytest.raises(
        symcrys.SymcrysError,
        match=re.escape('describe_operations_of: operation 0 has the unknown field "translation_" (it takes matrix, translation)'),
    ):
        plane.describe_operations_of([op])


def test_a_key_that_is_not_a_string_is_named() -> None:
    with pytest.raises(symcrys.SymcrysError, match="keys of a mapping are strings, not 1"):
        symcrys.tensor_form("4", {1: "x", "rank": 1, "kind": "polar", "intrinsic": "none"})  # type: ignore[dict-item]


def test_a_masked_field_of_operations_is_refused() -> None:
    ops = symcrys.operations("4mm")
    masked = np.ma.array(ops.cartesian, mask=np.zeros(ops.cartesian.shape, dtype=bool))
    masked[1, 0, 0] = np.ma.masked
    with pytest.raises(symcrys.SymcrysError, match="mask"):
        symcrys.Operations(ops.matrix, masked)


def test_an_array_of_long_doubles_that_a_double_would_round_is_refused() -> None:
    if np.finfo(np.longdouble).eps == np.finfo(np.float64).eps:
        pytest.skip("long double is a double here")
    t = np.array([1, 2, 3], dtype=np.longdouble) + np.longdouble(2) ** -60
    with pytest.raises(symcrys.SymcrysError, match="double"):
        symcrys.rotate_tensor(t, np.eye(3), "pyroelectric")


@pytest.mark.parametrize(
    "x", [np.float32(0.5), np.float16(2), np.int8(3), np.uint64(7), np.longdouble(1.5)], ids=lambda x: type(x).__name__
)
def test_numpy_scalars_that_are_exact_are_taken(x: Any) -> None:
    want = symcrys.lattice_from_parameters(float(x), 1, 1, 90, 90, 90)
    got = symcrys.lattice_from_parameters(x, 1, 1, 90, 90, 90)
    assert got.tolist() == want.tolist()


def test_a_complex_numpy_scalar_is_refused() -> None:
    with pytest.raises(symcrys.SymcrysError, match="complex"):
        symcrys.lattice_from_parameters(np.complex128(1), 1, 1, 90, 90, 90)  # type: ignore[arg-type]


# --- masked stacks through any iterable, long doubles, times, nesting and collisions ------------------


def _masked_cartesian() -> Any:
    ops = symcrys.operations("4mm")
    mk = np.ma.array(ops.cartesian, mask=np.zeros(ops.cartesian.shape, dtype=bool))
    mk[0, 0, 1] = np.ma.masked
    return mk


@pytest.mark.parametrize("wrap", [lambda m: (x for x in m), lambda m: __import__("collections").deque(m)], ids=["generator", "deque"])
def test_a_masked_stack_is_refused_through_any_iterable(wrap: Any) -> None:
    # The check runs on the entries, not on the iterable, which would let 4mm be answered.
    with pytest.raises(symcrys.SymcrysError, match="mask"):
        symcrys.point_group_of(wrap(_masked_cartesian()))


class _ArrayLike:
    def __init__(self, a: Any) -> None:
        self.a = a

    def __array__(self, dtype: Any = None, copy: Any = None) -> Any:
        return self.a


def test_an_array_like_of_long_doubles_that_a_double_would_round_is_refused() -> None:
    if np.finfo(np.longdouble).eps == np.finfo(np.float64).eps:
        pytest.skip("long double is a double here")
    t = np.array([1, 2, 3], dtype=np.longdouble) * (1 + np.longdouble(2) ** -60)
    with pytest.raises(symcrys.SymcrysError, match="double"):
        symcrys.rotate_tensor(_ArrayLike(t), np.eye(3), "pyroelectric")


@pytest.mark.parametrize("x", [np.timedelta64(5, "ns"), np.datetime64("2026-01-01")], ids=["timedelta64", "datetime64"])
def test_a_time_is_not_a_number(x: Any) -> None:
    with pytest.raises(symcrys.SymcrysError, match="not a number"):
        symcrys.lattice_from_parameters(x, 1, 1, 90, 90, 90)


def test_a_list_nested_too_deep_or_containing_itself_is_refused() -> None:
    deep: Any = 1.0
    for _ in range(3000):
        deep = [deep]
    looped: list[Any] = [1.0]
    looped.append(looped)
    for x in (deep, looped):
        with pytest.raises(symcrys.SymcrysError):
            symcrys.rotate_tensor(x, np.eye(3), "pyroelectric")


def test_an_integer_beyond_2_53_in_a_field_of_floats_is_refused() -> None:
    eye = np.eye(2, dtype=np.int64)[None]
    with pytest.raises(symcrys.SymcrysError, match="translation"):
        plane.Operations(eye, np.array([[2**53 + 1, 0]]))


def test_the_collision_names_the_field_in_python_terms() -> None:
    spec = {**AXIAL, "time_parity": "odd", "timeParity": "even"}
    with pytest.raises(symcrys.SymcrysError, match="name one field, 'time_parity'"):
        magnetic.tensor_form("11'", spec)


# --- a key that is not a snake_case name is not converted onto a field ---------------------------


@pytest.mark.parametrize("key", ["rank_", "_rank", "ra__nk"])
def test_a_key_with_a_stray_underscore_is_an_unknown_field(key: str) -> None:
    spec = {key: 1, "kind": "polar", "intrinsic": "none"}
    with pytest.raises(symcrys.SymcrysError, match=re.escape(key)):
        symcrys.tensor_form("m", spec)


@pytest.mark.parametrize("key", ["unique_axis_", "unique__axis", "unique_Axis"])
def test_a_key_with_a_stray_underscore_is_an_unknown_field_of_a_cell(key: str) -> None:
    with pytest.raises(symcrys.SymcrysError, match=re.escape(key)):
        symcrys.cell_transformation("mP", {key: "c"}, {})


def test_a_key_with_a_capital_after_an_underscore_is_an_unknown_field() -> None:
    spec = {"rank": 1, "kind": "polar", "time_Parity": "odd", "intrinsic": "none"}
    with pytest.raises(symcrys.SymcrysError, match="time_Parity"):
        magnetic.tensor_form("m", spec)


@pytest.mark.parametrize(
    ("key", "converted"),
    [("unique_axis", "uniqueAxis"), ("rank", "rank"), ("a1_b2", "a1B2"), ("uniqueAxis", "uniqueAxis"),
     ("UNIQUE_AXIS", "UNIQUE_AXIS"), ("unique_ax\u0131s", "unique_ax\u0131s"), ("unique_axi\u017f", "unique_axi\u017f"),
     ("\u212aind_x", "\u212aind_x"), ("unique_axis\n", "unique_axis\n"), ("1_rank", "1_rank")],
)  # fmt: skip
def test_only_a_snake_case_name_is_converted(key: str, converted: str) -> None:
    # ASCII lower-case words joined by single underscores; not ı, ſ or the Kelvin sign, which a
    # case-insensitive [a-z] or \w would take.
    assert camel(key) == converted


def test_a_key_with_leading_underscores_is_named_as_written() -> None:
    with pytest.raises(symcrys.SymcrysError, match="__proto__"):
        symcrys.cell_transformation("mP", {"__proto__": "c"}, {})


def test_an_operation_record_refuses_a_key_it_does_not_know() -> None:
    ops = symcrys.operations("4mm")
    records = [{"matrix": m, "cartesian": c, "bogus": 1} for m, c in zip(ops.matrix, ops.cartesian)]
    with pytest.raises(symcrys.SymcrysError, match="bogus"):
        symcrys.point_group_of(records)
    flat = plane.operations("p4mm")
    records = [{"matrix": m, "translation": t, "bogus": 1} for m, t in zip(flat.matrix, flat.translation)]
    with pytest.raises(symcrys.SymcrysError, match="bogus"):
        plane.point_group_of(records)


def test_a_misspelt_field_of_an_operation_record_is_named() -> None:
    # A record without a field it needs and with one it does not take: the library names the stray
    # key, as in TypeScript, instead of the missing one with the hint for a record with matrix only.
    ops = symcrys.operations("4mm")
    records = [{"matrix": m, "cartesain": c} for m, c in zip(ops.matrix, ops.cartesian)]
    with pytest.raises(symcrys.SymcrysError, match='unknown field "cartesain"'):
        symcrys.point_group_of(records)
    grey = magnetic.operations("4'mm'")
    records = [{"cartesian": c, "time_reversl": t} for c, t in zip(grey.cartesian, grey.time_reversal)]
    with pytest.raises(symcrys.SymcrysError, match="unknown field"):
        magnetic.point_group_of(records)
    flat = plane.operations("p4mm")
    records = [{"matrix": m, "translaton": t} for m, t in zip(flat.matrix, flat.translation)]
    with pytest.raises(symcrys.SymcrysError, match='unknown field "translaton"'):
        plane.point_group_of(records)
    # Without a stray key the hint stays.
    with pytest.raises(symcrys.SymcrysError, match="no key 'cartesian'.*its 'matrix' is the matrix W"):
        symcrys.point_group_of([{"matrix": m} for m in ops.matrix])


# --- shape, mask and dtype checked on the raw input, booleans not numbers (#314) -----------------

I3 = np.eye(3)


@pytest.mark.parametrize(
    "call",
    [
        pytest.param(lambda: symcrys.point_group_of(np.empty((0, 2, 2))), id="symcrys (0, 2, 2)"),
        pytest.param(lambda: symcrys.point_group_of(np.empty((0, 3, 4))), id="symcrys (0, 3, 4)"),
        pytest.param(
            lambda: symcrys.tensor_form_of(np.empty((0, 2, 2)), "pyroelectric"), id="tensor_form_of"
        ),
        # The magnetic and the plane functions of a list take no bare array of matrices, so neither an empty one.
        pytest.param(lambda: magnetic.point_group_of(np.empty((0, 3, 3))), id="magnetic (0, 3, 3)"),
        pytest.param(
            lambda: magnetic.tensor_form_of(np.empty((0, 2, 2)), "pyroelectric"), id="magnetic form"
        ),
        pytest.param(lambda: plane.point_group_of(np.empty((0, 3, 3))), id="plane (0, 3, 3)"),
        pytest.param(lambda: plane.point_group_of(np.empty((0, 2, 2))), id="plane (0, 2, 2)"),
    ],
)
def test_an_empty_stack_that_a_function_does_not_take_is_refused(call: Any) -> None:
    with pytest.raises(symcrys.SymcrysError):
        call()


def test_an_empty_stack_or_list_of_the_right_shape_is_the_group_1() -> None:
    assert symcrys.point_group_of(np.empty((0, 3, 3))) == {"key": "1", "setting": 1}
    assert symcrys.point_group_of([]) == {"key": "1", "setting": 1}


@pytest.mark.parametrize(
    "module, key", [(symcrys, "2"), (magnetic, "2'"), (plane, "p2")], ids=["symcrys", "magnetic", "plane"]
)
@pytest.mark.parametrize(
    "selection",
    [
        pytest.param(np.ma.array([True, False], mask=[True, False]), id="mask"),
        pytest.param(np.ma.array([0], mask=[True]), id="index"),
    ],
)
def test_a_masked_selection_of_operations_is_refused(module: Any, key: str, selection: Any) -> None:
    ops = module.operations(key)
    assert len(ops) == 2
    with pytest.raises(symcrys.SymcrysError):
        ops[selection]


def test_every_rotation_is_checked_also_for_an_empty_stack_of_tensors() -> None:
    rotations = np.stack([I3, 2 * I3])
    with pytest.raises(symcrys.SymcrysError, match="Rotation 1 is not an orthogonal"):
        symcrys.rotate_tensor(np.empty((0, 2, 3)), rotations, "pyroelectric")


@pytest.mark.parametrize(
    "call",
    [
        pytest.param(lambda t: symcrys.rotate_tensors(t, I3, "pyroelectric"), id="rotate_tensors"),
        pytest.param(lambda t: symcrys.rotate_tensor(t, I3, "pyroelectric"), id="rotate_tensor"),
    ],
)
def test_an_integer_beyond_2_53_in_a_list_of_arrays_is_refused(call: Any) -> None:
    tensors = [np.array([2**53 + 1, 0, 0], dtype=np.int64), np.array([1.0, 0, 0])]
    with pytest.raises(symcrys.SymcrysError, match="2\\*\\*53|9007199254740993"):
        call(tensors)


def test_a_list_of_arrays_of_different_dtypes_with_safe_values_is_taken() -> None:
    tensors = [np.array([1, 0, 0], dtype=np.int64), np.array([1.0, 0, 0])]
    assert symcrys.rotate_tensors(tensors, I3, "pyroelectric").tolist() == [[1, 0, 0], [1, 0, 0]]


@pytest.mark.parametrize(
    "call",
    [
        pytest.param(lambda: symcrys.zone_axis([True, 0, 0], [0, 1, 0]), id="bool in a list"),
        pytest.param(lambda: symcrys.zone_axis([np.True_, 0, 0], [0, 1, 0]), id="np.bool_ in a list"),
        pytest.param(
            lambda: symcrys.rotate_tensor([True, False, True], I3, "pyroelectric"), id="tensor list"
        ),
        pytest.param(
            lambda: symcrys.rotate_tensor(np.array([True, False, True]), I3, "pyroelectric"),
            id="tensor array",
        ),
        pytest.param(
            lambda: symcrys.rotate_tensors(np.array([[True, False, True]]), I3, "pyroelectric"),
            id="tensor stack",
        ),
        pytest.param(lambda: symcrys.point_group_of(np.eye(3, dtype=bool)[None]), id="matrices"),
        pytest.param(lambda: symcrys.zone_axis(np.array([True, False, False]), [0, 1, 0]), id="index array"),
    ],
)
def test_a_boolean_is_not_a_number(call: Any) -> None:
    with pytest.raises(symcrys.SymcrysError):
        call()


@pytest.mark.parametrize(
    "call",
    [
        pytest.param(lambda: symcrys.operations("2")[np.ma.array(1, mask=True)], id="0-d masked index"),
        pytest.param(lambda: symcrys.operations("4mm")[[np.ma.array(True, mask=True)] + [True] * 7], id="masked element"),
        pytest.param(lambda: symcrys.operations("4mm")[[np.ma.array(0, mask=True), 1]], id="masked index in a list"),
        pytest.param(lambda: plane.operations("p4mm")[np.ma.array(0, mask=True)], id="plane"),
    ],
)
def test_a_masked_value_in_any_selection_is_refused(call: Any) -> None:
    with pytest.raises(symcrys.SymcrysError):
        call()


@pytest.mark.parametrize(
    "make",
    [
        pytest.param(lambda o: symcrys.Operations(matrix=o.matrix[:1], cartesian=[[[1.0, False, 0], [0, 1, 0], [0, 0, 1]]]), id="cartesian"),
        pytest.param(lambda o: symcrys.Operations(matrix=[[[1, False, 0], [0, 1, 0], [0, 0, 1]]], cartesian=o.cartesian[:1]), id="matrix"),
        pytest.param(lambda o: symcrys.Operations(matrix=o.matrix[:2], cartesian=[np.eye(3, dtype=bool), np.eye(3)]), id="arrays"),
    ],
)
def test_a_boolean_in_a_field_of_numbers_of_an_operations_record_is_refused(make: Any) -> None:
    with pytest.raises(symcrys.SymcrysError, match="not booleans"):
        make(symcrys.operations("m"))


@pytest.mark.parametrize(
    "call",
    [
        pytest.param(lambda: symcrys.change_of_coordinates(I3, points=np.empty((0, 2))), id="points (0, 2)"),
        pytest.param(lambda: symcrys.change_of_coordinates(I3, directions=np.empty((0, 7))), id="directions (0, 7)"),
        pytest.param(lambda: magnetic.change_of_coordinates(I3, planes=np.empty((0, 2))), id="magnetic planes"),
        pytest.param(lambda: plane.change_of_coordinates(np.eye(2), points=np.empty((0, 3))), id="plane points (0, 3)"),
    ],
)
def test_empty_rows_of_the_wrong_shape_are_refused(call: Any) -> None:
    with pytest.raises(symcrys.SymcrysError, match="rows of"):
        call()


def test_empty_rows_and_an_empty_1d_array_are_taken() -> None:
    assert symcrys.change_of_coordinates(I3, points=np.empty((0, 3)))["points"].shape == (0, 3)
    assert symcrys.change_of_coordinates(I3, points=[])["points"].shape == (0, 3)
    assert symcrys.point_group_of(np.array([])) == {"key": "1", "setting": 1}


@pytest.mark.parametrize("flag", [False, True, np.False_, np.True_], ids=["False", "True", "np.False_", "np.True_"])
def test_time_reversal_stays_a_boolean(flag: Any) -> None:
    ops = [{"cartesian": I3, "time_reversal": False}, {"cartesian": I3, "time_reversal": flag}]
    expected = "11'" if flag else "1"
    if not flag:
        ops = ops[:1]
    assert magnetic.point_group_of(ops) == {"key": expected, "setting": 1}
