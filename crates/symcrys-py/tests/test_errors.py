"""The exceptions of the package (`crates/MAPPING.md`, rule X) and the defects they carry (rule D):
one class `<Variant>Error` per variant of the crate's error, a subclass of `SymcrysError` and of
`ValueError`, `OverflowError` also of Python's own; the fields as attributes; the defects as
classes nested in their class, with the crate's text, equality and `match`. Which refusals each
function raises is tested with the function; the kinds of error that a test of a function does not
raise are raised here, or stated unreachable.
"""

from __future__ import annotations

import builtins
import math
import pickle
from collections.abc import Callable
from fractions import Fraction

import pytest

import symcrys
from symcrys import (
    CartesianGroup,
    CartesianOp,
    ConventionalDefect,
    CoordinateChange,
    Coordinates,
    GroupDefect,
    SymOp,
    TensorProperty,
    ToleranceDefect,
)
from symcrys.crystal_classes import CrystalClass
from symcrys.lattices import LatticeBasis


def error_classes() -> list[type[symcrys.SymcrysError]]:
    """The exception class of each variant of the crate's error."""
    names = [n for n in symcrys.__all__ if n.endswith("Error") and n != "SymcrysError"]
    classes = [getattr(symcrys, n) for n in names] + [symcrys.OverflowError]
    return classes


def test_each_variant_has_a_subclass_of_symcrys_error() -> None:
    classes = error_classes()
    assert len(classes) == 30
    for cls in classes:
        assert issubclass(cls, symcrys.SymcrysError) and issubclass(cls, ValueError), cls
        assert cls.__name__.endswith("Error")
    assert issubclass(symcrys.SymcrysError, ValueError)
    # `OverflowError` is also Python's own, and no name of `__all__`, so that
    # `from symcrys import *` does not hide Python's own.
    assert issubclass(symcrys.OverflowError, builtins.OverflowError)
    assert "OverflowError" not in symcrys.__all__
    namespace: dict[str, object] = {}
    exec("from symcrys import *", namespace)
    assert "OverflowError" not in namespace


def operation_of(error: symcrys.SymcrysError) -> str:
    """The operation an error names, read on the base class, typed as `str` by the stubs."""
    return error.operation


def test_every_error_names_the_function_the_caller_called() -> None:
    # The first field of every class is the operation, the function as the caller called it, with
    # which the message begins; the base class holds it, so that a caller reads it of any error.
    assert symcrys.SymcrysError._fields == ("operation",)
    for cls in error_classes():
        assert cls._fields[0] == "operation", cls
    try:
        CrystalClass("4/mmmm")
    except symcrys.SymcrysError as error:
        assert operation_of(error) == "CrystalClass"
    else:
        pytest.fail("the symbol is refused")
    with pytest.raises(symcrys.ParseError) as parse:
        CrystalClass("4/mmmm")
    assert parse.value.operation == "CrystalClass"
    assert str(parse.value).startswith('CrystalClass: "4/mmmm" is not ')
    with pytest.raises(symcrys.UnknownSettingError) as unknown:
        CrystalClass.Two.setting(4)
    assert unknown.value.operation == "CrystalClass.setting"
    assert str(unknown.value).startswith("CrystalClass.setting: setting 4 does not exist")


def test_an_error_holds_the_fields_of_its_variant_and_pickles() -> None:
    with pytest.raises(symcrys.NotRationalError) as raised:
        symcrys.CoordinateChange.read([[0.123456]], [0.0])
    error = raised.value
    copy = pickle.loads(pickle.dumps(error))
    assert type(copy) is symcrys.NotRationalError and str(copy) == str(error)
    assert copy.operation == "CoordinateChange.read"
    assert (copy.entry, copy.tolerance, copy.largest_denominator) == (0.123456, 1e-5, 46)
    # A field that is a fraction is a `Fraction`, a defect a value of its class.
    not_integer = symcrys.NotIntegerError("text", "f", 0, 1, Fraction(1, 2))
    assert not_integer.entry == Fraction(1, 2) and str(not_integer) == "text"
    not_group = symcrys.NotGroupError("text", "f", GroupDefect.Duplicate(0, 2))
    copied = pickle.loads(pickle.dumps(not_group))
    assert copied.operation == "f" and copied.group_defect == GroupDefect.Duplicate(0, 2)


def test_the_defects_are_classes_nested_in_their_class() -> None:
    defects = [
        GroupDefect.IdentityMissing(),
        GroupDefect.Duplicate(0, 2),
        GroupDefect.ProductMissing(1, 2),
        ToleranceDefect.NearCopies(0, 3),
        ToleranceDefect.Unsettled(),
        ToleranceDefect.Residual(1e-3, 2e-3),
        ToleranceDefect.FarFrom(1, 0.25),
        ConventionalDefect.Translation(2),
        ConventionalDefect.LinearParts(),
    ]
    for defect in defects:
        outer = {GroupDefect, ToleranceDefect, ConventionalDefect} & set(type(defect).__mro__)
        assert len(outer) == 1, defect
        (cls,) = outer
        assert type(defect).__qualname__.startswith(f"{cls.__name__}.")
        assert getattr(cls, type(defect).__name__) is type(defect)
        # The crate's text, which names no item of Rust.
        assert str(defect) and "::" not in str(defect)
        # Equal where of one variant with equal fields; no hash, as in the crate.
        assert defect == type(defect)(*(getattr(defect, f) for f in defect.__match_args__))
        with pytest.raises(TypeError):
            hash(defect)
        # Immutable.
        with pytest.raises(AttributeError):
            defect.first = 5  # type: ignore[attr-defined]
    assert GroupDefect.Duplicate(0, 2) != GroupDefect.Duplicate(0, 3)
    assert GroupDefect.IdentityMissing() != ConventionalDefect.LinearParts()
    far_from = ToleranceDefect.FarFrom(1, 0.25)
    assert repr(far_from) == "ToleranceDefect.FarFrom(index=1, deviation=0.25)"
    match ToleranceDefect.Residual(1e-3, 2e-3):
        case ToleranceDefect.Residual(orthogonality, closure):
            assert (orthogonality, closure) == (1e-3, 2e-3)
        case _:
            pytest.fail("a variant is matched by its class")


def test_the_text_of_a_defect_reads_its_fields_as_the_crate_holds_them() -> None:
    assert "0" in str(GroupDefect.Duplicate(0, 2)) and "2" in str(GroupDefect.Duplicate(0, 2))
    with pytest.raises(ValueError, match=r"^GroupDefect\.Duplicate: first is -1, "):
        str(GroupDefect.Duplicate(-1, 2))
    with pytest.raises(TypeError, match=r"^ToleranceDefect\.FarFrom: deviation must be a float or"):
        str(ToleranceDefect.FarFrom(1, Fraction(1, 4)))  # type: ignore[arg-type]
    with pytest.raises(symcrys.OverflowError):
        str(ConventionalDefect.Translation(2**64))
    # Each refusal names the types that the field takes.
    with pytest.raises(TypeError) as boolean:
        str(GroupDefect.Duplicate(True, 2))
    assert str(boolean.value) == "GroupDefect.Duplicate: first must be an int, not bool"
    with pytest.raises(ValueError) as negative:
        str(GroupDefect.Duplicate(-1, 2))
    assert str(negative.value) == "GroupDefect.Duplicate: first is -1, below every count and index"


def test_a_class_of_reasons_has_no_value_of_its_own() -> None:
    # A defect is a value of one of its variants, as the crate's enumeration has no other.
    for cls in (GroupDefect, ToleranceDefect, ConventionalDefect):
        with pytest.raises(TypeError, match=rf"^{cls.__name__} is made as one of its variants: "):
            cls()


def test_operations_at_the_edge_of_a_tolerance_are_not_closed_or_unresolved() -> None:
    # NotClosed: a, b, c in the ratio 1 : 1 + 3·10⁻⁶ : 1 + 6·10⁻⁶, between two distortions of m-3m:
    # the tolerance 10⁻⁵ keeps two operations whose product distorts the cell beyond it.
    operations = CrystalClass.MBar3M.standard_setting().operations()
    cell = LatticeBasis([[1, 0, 0], [0, 1.000003, 0], [0, 0, 1.000006]])
    with pytest.raises(symcrys.NotClosedError) as not_closed:
        cell.operations_in_bravais_group(operations, tolerance=1e-5)
    error = not_closed.value
    assert operations[error.left].compose(operations[error.right]) == operations[error.product]
    assert math.isclose(error.deviation, 1 - 1.000006**-2, rel_tol=1e-9)
    above = cell.operations_in_bravais_group(operations, tolerance=1.001 * error.deviation)
    assert len(above) == 48
    # FormUnresolved: the identity turned by 0.2 rad about z, made exact within the tolerance 0.23
    # as the group 1, whose deviation of about 0.2 per entry lies above the remainders of the
    # components: the gyrotropic tensor, a symmetric tensor of rank 2 with its 6 dimensions under
    # the group 1, is not resolved.
    c, s = math.cos(0.2), math.sin(0.2)
    turned = CartesianGroup([CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, 1]])], tolerance=0.23)
    identified = turned.point_group()
    assert identified is not None and identified.key() is CrystalClass.One
    with pytest.raises(symcrys.FormUnresolvedError) as unresolved:
        turned.tensor_form(TensorProperty.Gyrotropic.spec())
    assert unresolved.value.dimension == 6 and unresolved.value.pivots == 0


def test_a_denominator_of_zero_in_a_text_is_a_division_by_zero() -> None:
    calls: list[tuple[str, Callable[[], object]]] = [
        ("SymOp.parse", lambda: SymOp.parse("x+1/0,-y", affine=True)),
        ("SymOp.parse", lambda: SymOp.parse("x+1/0,-y")),
        ("SymOp.parse", lambda: SymOp.parse("x,-y [u+1/0,-v]", magnetic=True)),
        ("Coordinates.parse", lambda: Coordinates.parse("x,1/0,z")),
        ("CoordinateChange.parse", lambda: CoordinateChange.parse("(a+b)/0,b")),
        ("CoordinateChange.parse", lambda: CoordinateChange.parse("1/0(a+b),b")),
        ("CoordinateChange.parse", lambda: CoordinateChange.parse("a,b;1/0,0")),
    ]
    for operation, call in calls:
        with pytest.raises(symcrys.DivisionByZeroError) as zero:
            call()
        assert zero.value.operation == operation
        assert str(zero.value).startswith(f"{operation}: ")


def test_a_fraction_whose_denominator_reads_zero_is_refused_by_the_crate() -> None:
    # A `Fraction` of Python has a positive denominator, but the package reads the parts of a
    # subclass as it gives them, and the crate refuses a zero denominator.
    class ZeroDenominator(Fraction):
        @property
        def denominator(self) -> int:
            return 0

    with pytest.raises(symcrys.DivisionByZeroError) as zero:
        CoordinateChange([[1]], [ZeroDenominator(1, 2)])
    assert zero.value.operation == "CoordinateChange"
    assert str(zero.value).startswith("CoordinateChange: ")


# The other kinds of the crate's error that no test of the package raises cannot be reached from
# Python:
# - `NotIntegerError` is the refusal of the crate's conversion of a matrix of fractions into one of
#   integers alone, a method of the crate's matrices, which are arrays in the package (rule N).
# - `AmbiguousError` is the refusal of a symbol that names several groups, or several settings
#   without the standard setting among those that meet the qualifier or the criteria of the query,
#   which no symbol of the crate does (the crate's test of its readings).
# - `NotGroupError` is the refusal of a site symmetry whose operations are no group, which only a
#   site symmetry made of its fields can be, and a `SiteSymmetry` of the package is made by the
#   crate only; a list of a caller that is no group is closed, not refused.
