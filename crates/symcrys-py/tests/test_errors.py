"""The exceptions of the package (`crates/MAPPING.md`, rule X) and the defects they carry (rule D):
one class `<Variant>Error` per variant of the crate's error, a subclass of `SymcrysError` and of
`ValueError`, `OverflowError` also of Python's own; the fields as attributes; the defects as
classes nested in their class, with the crate's text, equality and `match`. Which refusals each
function raises is tested with the function.
"""

from __future__ import annotations

import builtins
import pickle
from fractions import Fraction

import pytest

import symcrys
from symcrys import ConventionalDefect, GroupDefect, ToleranceDefect


def error_classes() -> list[type[symcrys.SymcrysError]]:
    """The exception class of each variant of the crate's error."""
    names = [n for n in symcrys.__all__ if n.endswith("Error") and n != "SymcrysError"]
    classes = [getattr(symcrys, n) for n in names] + [symcrys.OverflowError]
    return classes


def test_each_variant_has_a_subclass_of_symcrys_error() -> None:
    classes = error_classes()
    assert len(classes) == 29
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


def test_an_error_holds_the_fields_of_its_variant_and_pickles() -> None:
    with pytest.raises(symcrys.NotRationalError) as raised:
        symcrys.CoordinateChange.read([[0.123456]], [0.0])
    error = raised.value
    copy = pickle.loads(pickle.dumps(error))
    assert type(copy) is symcrys.NotRationalError and str(copy) == str(error)
    assert (copy.entry, copy.tolerance, copy.largest_denominator) == (0.123456, 1e-5, 46)
    # A field that is a fraction is a `Fraction`, a defect a value of its class.
    not_integer = symcrys.NotIntegerError("text", 0, 1, Fraction(1, 2))
    assert not_integer.entry == Fraction(1, 2) and str(not_integer) == "text"
    not_group = symcrys.NotGroupError("text", GroupDefect.Duplicate(0, 2))
    assert pickle.loads(pickle.dumps(not_group)).group_defect == GroupDefect.Duplicate(0, 2)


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
