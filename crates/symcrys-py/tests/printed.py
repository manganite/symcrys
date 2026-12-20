"""The transcriptions of print in `references/` that the tests read, as the tables they hold.

The expected values of the tests come from these transcriptions, which the crate's own tests hold
to print (`tests/*_reference.rs`), never from the crate (GUIDE.md §6).
"""

from __future__ import annotations

import math
import re
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path

REFERENCES = Path(__file__).resolve().parents[3] / "references"


def text(path: str) -> str:
    """The text of the transcription `path`, relative to `references/`."""
    return (REFERENCES / path).read_text(encoding="utf-8")


def section(path: str, heading: str) -> str:
    """The text of the section of the transcription `path` whose heading of level 2 begins with
    `heading`, up to the next heading of that level."""
    parts = re.split(r"^## ", text(path), flags=re.M)
    found = [p for p in parts[1:] if p.startswith(heading)]
    assert len(found) == 1, f"one section {heading!r} in {path}"
    return found[0]


def table(source: str, head: list[str]) -> list[list[str]]:
    """The rows of the tables whose head is `head` in `source`, a text or the path of a
    transcription, as cells."""
    body = text(source) if source.endswith(".md") and "\n" not in source else source
    found: list[list[str]] = []
    in_table = False
    for line in body.splitlines():
        if not line.startswith("|"):
            in_table = False
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if cells == head:
            in_table = True
        elif in_table and not (cells[0] and set(cells[0]) <= set("-: ")):
            found.append(cells)
    return found


# General values of h, k, l and of a coordinate: no face of a form lies on a symmetry element
# that the form does not, and no direction of a line through the origin on another.
VALUES = {"h": 7, "k": 3, "l": 1}


def indices(printed: str, dimension: int) -> tuple[int, ...]:
    """The Miller indices of a printed face of the dimension `dimension` with the general values
    of h, k and l (``h,k,-h-k,l``, ``1,1,-2``, ``h,h,l``): the integers of a sum of signed
    letters and digits; the Bravais–Miller indices of hexagonal axes, one more, read without
    their third, i, checked to be −(h + k)."""
    values = []
    for component in printed.split(","):
        total = 0
        for sign, factor, letter in re.findall(r"([+-]?)(\d*)([hkil]?)", component):
            if not factor and not letter:
                continue
            value = -(VALUES["h"] + VALUES["k"]) if letter == "i" else VALUES.get(letter, 1)
            n = int(factor or 1) * value
            total += -n if sign == "-" else n
        values.append(total)
    if len(values) == dimension + 1:
        assert values[2] == -(values[0] + values[1]), printed
        del values[2]
    assert len(values) == dimension, printed
    return tuple(values)


# The groups with translations: the plane groups (ITA 2016 Chapter 2.2), the frieze groups (ITC
# Vol. E Part 2) and the line groups (Litvin 2007, Table 3-1D), each as its page prints it.

PLANE_GROUPS = "itc/vol-a-2016-plane-groups.md"
FRIEZE_GROUPS = "itc/vol-e-2010-frieze-groups.md"
LINE_GROUPS = "litvin/magnetic-space-groups-2007-line-groups.md"
POSITIONS_HEAD = ["Multiplicity", "Letter", "Site symmetry", "Coordinates"]


@dataclass(frozen=True)
class Position:
    """A printed Wyckoff position: its multiplicity, letter, oriented site-symmetry symbol and
    coordinates (of a centred group those of the (0,0)+ set)."""

    multiplicity: int
    letter: str
    site: str
    coordinates: list[str]


@dataclass(frozen=True)
class Group:
    """A printed page of a group with translations: the fields of its headline and blocks as the
    transcription writes them, its symmetry operations as (symbol, location) per set, the location
    `None` where print writes none, and its Wyckoff positions."""

    number: int
    symbol: str
    fields: dict[str, str]
    operations: list[list[tuple[str, str | None]]]
    positions: list[Position]


def operations_of(printed: str) -> list[tuple[str, str | None]]:
    """The printed symmetry operations ``(1) 1; (2) 2 0,0; (7) g(1/2,1/2) x,x`` as (symbol,
    location)."""
    found: list[tuple[str, str | None]] = []
    for op in printed.split("; "):
        m = re.fullmatch(r"\(\d+\) (\S+)(?: (\S+))?", op)
        assert m is not None, op
        found.append((m.group(1), m.group(2)))
    return found


def groups(path: str) -> list[Group]:
    """The groups of the transcription of the plane or of the frieze groups, in printed order."""
    found = []
    for part in re.split(r"^## ", text(path), flags=re.M)[1:]:
        heading = re.match(r"(\d+) — (\S+), p\. \d+\n", part)
        if heading is None:
            continue
        fields = dict(re.findall(r"^([A-Z][\w ()+/,]*?): (.*?) *$", part, flags=re.M))
        sets = [v for k, v in fields.items() if k.startswith("Symmetry operations")]
        positions = [
            Position(int(m), letter, site, coordinates.split("; "))
            for m, letter, site, coordinates in table(part, POSITIONS_HEAD)
        ]
        found.append(
            Group(int(heading.group(1)), heading.group(2), fields,
                  [operations_of(s) for s in sets], positions)
        )
    return found


def line_groups() -> list[Group]:
    """The line groups of Litvin's Table 3-1D as its transcription writes them, in the form of
    `groups`: the asymmetric unit of ``p1``, printed with z, written with x, and the selected
    generators without the identity and the lattice translation t(1), which the transcriptions of
    the other families leave out."""
    found = []
    for part in re.split(r"^## ", text(LINE_GROUPS), flags=re.M)[1:]:
        heading = re.match(r"(\d)\.\d\.\d — (\S+)\n", part)
        if heading is None:
            continue
        fields = dict(re.findall(r"^([A-Z][\w ]*?): (.*?) *$", part, flags=re.M))
        fields["Asymmetric unit"] = (
            fields["Asymmetric unit"].replace(" (printed with z)", "").replace("z", "x")
        )
        generators = [
            g for g in fields["Generators selected"].split("; ") if g not in ("(1)", "t(1)")
        ]
        fields["Generators selected"] = "; ".join(generators) or "none"
        # The column of the symbol, before the operation, whose cells hold an escaped `|`.
        symbols = [row[1] for row in table(part, ["No.", "Symbol", "Operation"])]
        operations: list[tuple[str, str | None]] = [
            (s.split(" ")[0], s.split(" ")[1] if " " in s else None) for s in symbols
        ]
        positions = [
            Position(int(m), letter, site, coordinates.split(", "))
            for m, letter, site, coordinates in table(part, POSITIONS_HEAD)
        ]
        found.append(
            Group(int(heading.group(1)), heading.group(2), fields, [operations], positions)
        )
    return found


def linear(expression: str) -> dict[str, Fraction]:
    """A printed linear expression in x, y and z (``(1 + y)/2``, ``1/2 - x``, ``2x``, ``x/2``,
    ``-x+1/2``) as its coefficients, the constant under ``""``."""
    tokens: list[str] = re.findall(r"\d+|[xyz()+\-*/]", expression.replace(" ", ""))
    position = 0

    def peek() -> str | None:
        return tokens[position] if position < len(tokens) else None

    def take() -> str:
        nonlocal position
        position += 1
        return tokens[position - 1]

    def scaled(terms: dict[str, Fraction], factor: Fraction) -> dict[str, Fraction]:
        return {k: v * factor for k, v in terms.items()}

    def added(a: dict[str, Fraction], b: dict[str, Fraction]) -> dict[str, Fraction]:
        return {k: a.get(k, Fraction(0)) + b.get(k, Fraction(0)) for k in a.keys() | b.keys()}

    def atom() -> dict[str, Fraction]:
        token = take()
        if token == "(":
            inner = total()
            assert take() == ")", expression
            return inner
        if token == "-":
            return scaled(atom(), Fraction(-1))
        if token.isdigit():
            if peek() in ("x", "y", "z"):
                return {take(): Fraction(int(token))}
            return {"": Fraction(int(token))}
        return {token: Fraction(1)}

    def product() -> dict[str, Fraction]:
        terms = atom()
        while peek() in ("*", "/"):
            operator = take()
            factor = atom()
            assert set(factor) == {""}, expression
            terms = scaled(terms, factor[""] if operator == "*" else 1 / factor[""])
        return terms

    def total() -> dict[str, Fraction]:
        terms = product()
        while peek() in ("+", "-"):
            sign = Fraction(1 if take() == "+" else -1)
            terms = added(terms, scaled(product(), sign))
        return terms

    found = total()
    assert position == len(tokens), expression
    return found


def inequalities(printed: str, dimension: int) -> list[tuple[list[int], int]]:
    """The inequalities a·x ≤ c of a printed asymmetric unit (``0 <= x <= 1/2; x <= y``,
    ``y <= min(1 - x, 2x)``) in their printed order, one per bound of a double inequality and one
    per argument of a ``min``, each as its integer coefficients without a common factor and its
    bound."""
    variables = "xyz"[:dimension]
    found = []
    for clause in printed.split("; "):
        sides = [s.strip() for s in clause.split("<=")]
        for lower, upper in zip(sides, sides[1:]):
            arguments = re.fullmatch(r"min\((.*)\)", upper)
            uppers = re.split(r",\s*(?![^()]*\))", arguments.group(1)) if arguments else [upper]
            for bound in uppers:
                terms = dict(linear(lower))
                for k, v in linear(bound).items():
                    terms[k] = terms.get(k, Fraction(0)) - v
                values = [terms.get(v, Fraction(0)) for v in variables]
                values.append(-terms.get("", Fraction(0)))
                scale = math.lcm(*(f.denominator for f in values))
                integers = [int(f * scale) for f in values]
                common = math.gcd(*integers)
                integers = [i // common for i in integers]
                found.append((integers[:-1], integers[-1]))
    return found


def value(component: str, parameters: dict[str, Fraction]) -> Fraction:
    """A printed coordinate (``-x+1/2``, ``2x``, ``1/4``) at the values of its parameters."""
    terms = linear(component)
    return sum((c * (parameters[k] if k else 1) for k, c in terms.items()), Fraction(0))
