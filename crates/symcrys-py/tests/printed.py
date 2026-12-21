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


# The crystal systems and their lattices, and the properties of the crystal classes: ITA 2016
# Tables 1.3.4.1, 2.1.1.1 and 3.2.2.1.

SYSTEMS = "itc/vol-a-table-2.1.1.1.md"
SYSTEMS_HEAD = [
    "Crystal family",
    "Symbol",
    "Crystal system",
    "Crystallographic point groups",
    "No. of space groups",
    "Restrictions on cell parameters",
    "Parameters to be determined",
    "Bravais lattices",
]
LATTICE_SYSTEMS = "itc/vol-a-table-1.3.4.1.md"
PROPERTIES = "itc/vol-a-table-3.2.2.1.md"
PROPERTIES_HEAD = [
    "System",
    "Laue class",
    "Group",
    "Rank-1 (pyroelectricity)",
    "Rank-3 (piezo/SHG)",
    "Enantiomorphism",
    "Axial rank-2 (optical activity)",
]


def lattice_systems_of_crystal_systems() -> dict[str, set[str]]:
    """The lattice systems of each crystal system of space, by their names: those of its Bravais
    lattices in ITA 2016 Table 2.1.1.1 (p. 143), each of the lattice system that Table 1.3.4.1
    (p. 33) gives it."""
    lattice_of: dict[str, str] = {}
    for name, bravais, _ in table(LATTICE_SYSTEMS, ["Lattice system", "Bravais types of lattices",
                                                    "Holohedry"]):
        lattice_of.update({b: name.split()[0] for b in bravais.split(", ")})
    found: dict[str, set[str]] = {}
    system = ""
    for row in table(text(SYSTEMS).split("## Two dimensions")[0], SYSTEMS_HEAD):
        system = row[2] or system
        for b in re.findall(r"\b([a-z][A-Z])\b", re.sub(r"\(.*?\)", "", row[7])):
            found.setdefault(system, set()).add(lattice_of[b])
    return found


@dataclass(frozen=True)
class ClassProperties:
    """What ITA 2016 Table 3.2.2.1 (p. 738) prints of a noncentrosymmetric crystal class: its
    Laue class, whether it is polar (pyroelectric) and enantiomorphic, and the cells of its
    numbers of pyroelectric, piezoelectric and optically active components."""

    laue_class: str
    polar: bool
    enantiomorphic: bool
    pyroelectric: str
    piezoelectric: str
    gyrotropic: str


def noncentrosymmetric_classes() -> dict[str, ClassProperties]:
    """The 21 noncentrosymmetric crystal classes of ITA 2016 Table 3.2.2.1 (p. 738), by their
    printed symbols, the Laue class of a row the last one printed above it."""
    found = {}
    laue = ""
    for system, laue_class, group, pyro, piezo, enantiomorphic, optical in table(
        PROPERTIES, PROPERTIES_HEAD
    ):
        if system in ("Icosahedral", "Spherical"):
            continue
        laue = laue_class or laue
        found[group] = ClassProperties(laue, pyro.startswith("+"), enantiomorphic == "+", pyro,
                                       piezo, optical)
    assert len(found) == 21
    return found


# The magnetic point groups and the property tensors: ITC Vol. D Chapters 1.1 and 1.5, ITA 2016
# Table 3.2.2.1, Litvin 2007 and Yariv 1975, each as its transcription writes it.

MAGNETIC_GROUPS = "itc/vol-d-table-1.5.2.3.md"
MAGNETIC_HEAD = ["System", "Schoenflies", "Shubnikov", "Short", "Full", "Symmetry operators"]


def operator_count(printed: str) -> int:
    """The number of the operations a printed list of operators names (``1, 2_z, ±4'_z``,
    ``3(2_⊥)``): ``n(op)`` n of them, an operator with ``±`` two."""
    total = 0
    for op in printed.split(", "):
        m = re.fullmatch(r"(\d+)\((.*)\)", op)
        n, name = (int(m.group(1)), m.group(2)) if m else (1, op)
        total += n * (2 if name.startswith("±") else 1)
    return total


def shubnikov(printed: str) -> str:
    """A Shubnikov symbol of the transcription as print shows it: an underlined element (``_2``)
    with the combining low line U+0332 after its character, an overbar (``-6``) with the
    combining overline U+0305, the low line first where both mark one, ``.`` the centred dot."""
    out = ""
    i = 0
    while i < len(printed):
        underlined = printed[i] == "_"
        i += underlined
        barred = printed[i] == "-"
        i += barred
        c = "·" if printed[i] == "." else printed[i]
        out += c + ("̲" if underlined else "") + ("̅" if barred else "")
        i += 1
    return out


def moment(printed: str) -> list[list[int]]:
    """The integer matrix of a printed magnetic moment (``[u,2u,0]``, ``[-u+v,-u,w]``): its rows
    the components, its columns the coefficients of u, v and w."""
    rows = []
    for component in printed.strip("[]").split(","):
        row = [0, 0, 0]
        for sign, digits, parameter in re.findall(r"([+-]?)(\d*)([uvw])", component):
            row["uvw".index(parameter)] += (-1 if sign == "-" else 1) * int(digits or 1)
        rows.append(row)
    return rows


# The pairs of indices of Voigt's notation, α = 1 … 6 for 11, 22, 33, 23, 31, 12 (ITC Vol. D
# § 1.1.4.10.2, eq. (1.1.4.6), p. 24), 0-based.
VOIGT_PAIRS = [(0, 0), (1, 1), (2, 2), (1, 2), (2, 0), (0, 1)]


def voigt_symbols(rows: list[str]) -> tuple[set[str], list[int]]:
    """The independent coefficients of a printed matrix in Voigt's notation (``L14 0 -2L22``),
    each named once without its sign and factor, and the indices of its zero entries, row by
    row."""
    names: set[str] = set()
    zeros: list[int] = []
    for i, entry in enumerate(" ".join(rows).split()):
        if entry == "0":
            zeros.append(i)
        else:
            names.add(re.sub(r"^-?\d*", "", entry))
    return names, zeros
