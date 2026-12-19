"""The keys of the families (`crates/MAPPING.md`, rule K): `enum.Enum`s whose members are named
by the scheme of `GUIDE.md` §5, "Keys", and whose values are the symbols the crate writes; a key
made from any text the crate reads as one of its family, through the crate; `str`, `repr`,
equality and hash. The members and their order are held to the crate by `test_mapping.py`.
"""

from __future__ import annotations

import enum
import re
import typing
from pathlib import Path
from typing import Any

import pytest

import symcrys
from symcrys.crystal_classes import CrystalClass, CrystalClassSymbol
from symcrys.frieze_groups import FriezeGroup
from symcrys.line_groups import LineGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.magnetic_point_groups import BlackWhitePointGroup, MagneticPointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlanePointGroup

REFERENCES = Path(__file__).resolve().parents[3] / "references"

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


def table(path: str, head: list[str]) -> list[list[str]]:
    """The rows of the table of the transcription `path` whose head is `head`, as cells."""
    found: list[list[str]] = []
    in_table = False
    for line in (REFERENCES / path).read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if not line.startswith("|"):
            in_table = False
        elif cells == head:
            in_table = True
        elif in_table and not set(cells[0]) <= set("-"):
            found.append(cells)
    return found


def test_a_key_is_made_from_the_symbols_that_print_gives_it() -> None:
    # The short, full and Schoenflies symbols of each crystal class (ITA 2016 Table 3.2.3.2,
    # pp. 745–769); a magnetic point group reads them as the white group of the class.
    headlines = table(
        "itc/vol-a-table-3.2.3.2-headlines.md",
        ["System", "Short", "Full", "Schoenflies", "Axes", "Page"],
    )
    assert len(headlines) > 32
    for _, short, full, schoenflies, _, page in headlines:
        key = CrystalClass(short)
        assert CrystalClass(schoenflies) is key, (schoenflies, page)
        assert MagneticPointGroup(schoenflies).value == MagneticPointGroup(short).value
        if full:
            assert CrystalClass(full) is key, (full, page)
    # The short symbols of the plane groups in IT (1952) (ITA 2016 Table 2.1.3.2, p. 152).
    changes = table("itc/vol-a-table-2.1.3.2.md", ["No.", "IT (1952)", "Present edition"])
    assert len(changes) == 7
    for _, old, present in changes:
        assert PlaneGroup(old) is PlaneGroup(present) and str(PlaneGroup(old)) == present
    # The point groups and line groups of one dimension, `m` ≡ `-1` and `pm` ≡ `p-1`
    # (ITA 2016 § 2.1.3.16, p. 172, as Litvin's tables print them).
    text = (REFERENCES / "litvin/magnetic-space-groups-2007-line-groups.md").read_text("utf-8")
    families: list[tuple[str, Any]] = [
        ("Point groups: ", LinePointGroup),
        ("Line groups ", LineGroup),
    ]
    for prefix, family in families:
        (line,) = [line for line in text.splitlines() if line.startswith(prefix)]
        pairs = re.findall(r"`([\w-]+)` \(≡ `([\w-]+)`\)", line)
        assert len(pairs) == 1, line
        for symbol, same in pairs:
            assert family(same) is family(symbol) and str(family(same)) == symbol


def test_a_key_is_made_from_other_spellings_of_its_symbol() -> None:
    # Spaces, the cubic symbols without their overbar, and the symbol of a family as its family
    # reads it: `32` is the white magnetic point group.
    assert CrystalClass("4/m2/m2/m") is CrystalClass.FourOverMmm
    assert CrystalClass("-4 2 m") is CrystalClass.Bar42M
    assert CrystalClass("m3m") is CrystalClass.MBar3M
    assert MagneticPointGroup("32") is MagneticPointGroup.Three2
    assert BlackWhitePointGroup("4'/mmm'") is BlackWhitePointGroup.FourPOverMmmP


def test_keys_are_ordered_as_the_crate_orders_them() -> None:
    # The crate orders the keys of a family as `ALL`, the order of the members.
    for key in KEYS:
        members: list[Any] = list(key)
        assert sorted(reversed(members)) == members, key
        first, last = members[0], members[-1]
        assert first < last and first <= last and last > first and last >= first
        assert first <= first and first >= first and not first < first
    # Keys of different families are not ordered.
    other: Any = PlanePointGroup.FourMm
    with pytest.raises(TypeError):
        assert CrystalClass.FourMm < other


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
