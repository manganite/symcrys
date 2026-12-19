"""The transcriptions of print in `references/` that the tests read, as the tables they hold.

The expected values of the tests come from these transcriptions, which the crate's own tests hold
to print (`tests/*_reference.rs`), never from the crate (GUIDE.md §6).
"""

from __future__ import annotations

import re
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
