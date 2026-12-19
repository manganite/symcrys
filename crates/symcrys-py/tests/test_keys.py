"""The keys of the families (`crates/MAPPING.md`, rule K): `enum.Enum`s whose members are named
by the scheme of `GUIDE.md` §5, "Keys", and whose values are the symbols the crate writes; a key
made from any text the crate reads as one of its family, through the crate; `str`, `repr`,
equality and hash. The members and their order are held to the crate by `test_mapping.py`.
"""

from __future__ import annotations

import enum
import typing

import pytest

import symcrys
from symcrys.crystal_classes import CrystalClass, CrystalClassSymbol
from symcrys.frieze_groups import FriezeGroup
from symcrys.line_groups import LineGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.magnetic_point_groups import BlackWhitePointGroup, MagneticPointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlanePointGroup

KEYS: list[type[enum.Enum]] = [
    CrystalClass,
    MagneticPointGroup,
    BlackWhitePointGroup,
    PlanePointGroup,
    PlaneGroup,
    FriezeGroup,
    LinePointGroup,
    LineGroup,
]


def test_a_member_whose_symbol_begins_with_a_digit_writes_it_as_a_word() -> None:
    # GUIDE.md §5, "Keys": the digit as an English word, the rest of the variant's name kept.
    assert CrystalClass.One.value == "1"
    assert CrystalClass.Two22.value == "222"
    assert CrystalClass.FourMm.value == "4mm"
    assert CrystalClass.SixOverMmm.value == "6/mmm"
    assert MagneticPointGroup.Three21P.value == "321'"
    # The other members are named as their variants.
    assert CrystalClass.MBar3M.value == "m-3m"
    assert PlaneGroup.P2mg.value == "p2mg"
    # No member is private to Python.
    for key in KEYS:
        assert all(not name.startswith("_") for name in key.__members__), key


def test_a_key_is_made_from_its_symbol_and_written_as_it() -> None:
    for key in KEYS:
        for member in key:
            assert key(member.value) is member
            assert str(member) == member.value
            assert repr(member) == f"<{key.__name__}.{member.name}: {member.value!r}>"


def test_a_key_is_made_from_any_text_that_the_crate_reads() -> None:
    # The full symbol, the symbol without spaces, other spellings and the Schoenflies symbol of a
    # crystal class (ITA 2016 Table 3.2.3.2), and the short symbols of 1952 of the plane groups.
    assert CrystalClass("4/m 2/m 2/m") is CrystalClass.FourOverMmm
    assert CrystalClass("4/m2/m2/m") is CrystalClass.FourOverMmm
    assert CrystalClass("D4h") is CrystalClass.FourOverMmm
    assert CrystalClass("m3m") is CrystalClass.MBar3M
    assert CrystalClass("-4 2 m") is CrystalClass.Bar42M
    assert PlaneGroup("pmg") is PlaneGroup.P2mg
    assert LinePointGroup("-1") is LinePointGroup.M
    assert LineGroup("p-1") is LineGroup.Pm
    # A key is read as its family reads it: `32` is the white magnetic point group.
    assert MagneticPointGroup("32") is MagneticPointGroup.Three2
    assert MagneticPointGroup("D4h") is MagneticPointGroup.FourOverMmm
    assert BlackWhitePointGroup("4'/mmm'") is BlackWhitePointGroup.FourPOverMmmP


def test_a_text_that_the_crate_does_not_read_is_its_parse_error() -> None:
    with pytest.raises(symcrys.ParseError) as raised:
        CrystalClass("4/mmmm")
    assert raised.value.input == "4/mmmm"
    assert raised.value.expected == "the symbol of a crystal class"
    with pytest.raises(symcrys.ParseError) as frieze:
        FriezeGroup("p1a1")
    assert frieze.value.input == "p1a1"
    # A symbol of another family is no key of this one.
    with pytest.raises(symcrys.ParseError):
        CrystalClass("321'")
    with pytest.raises(symcrys.ParseError):
        PlanePointGroup("m-3m")


def test_a_value_that_is_no_text_is_a_type_error() -> None:
    with pytest.raises(TypeError, match=r"^CrystalClass: the symbol must be a str, not int$"):
        CrystalClass(32)
    with pytest.raises(TypeError, match=r"^PlaneGroup: the symbol must be a str, not NoneType$"):
        PlaneGroup(None)


def test_keys_compare_and_hash_as_members() -> None:
    assert CrystalClass("4mm") == CrystalClass.FourMm
    plane: object = PlanePointGroup.FourMm
    assert CrystalClass.FourMm != plane
    magnetic: object = MagneticPointGroup.FourMm
    assert CrystalClass.FourMm != magnetic
    groups = {CrystalClass.FourMm: 8, PlanePointGroup.FourMm: 8}
    assert groups[CrystalClass("4 m m")] == 8 and len(groups) == 2


def test_the_union_of_the_symbols_types_the_value() -> None:
    literals = typing.get_args(CrystalClassSymbol)
    assert [typing.get_args(literal)[0] for literal in literals] == [c.value for c in CrystalClass]
    symbol: CrystalClassSymbol = CrystalClass.Mmm.value
    assert symbol == "mmm"
