"""The installed package against the mapping of the API, `crates/MAPPING.md`.

Every row that the package is to bind has its counterpart in the package, or is listed in
`tests/missing.txt`, and only then. The head of the mapping says how a row is read: which rows a
binding is to bind ("How to read it": the marks), and how the name of a counterpart is read from
the column Python ("Reading a counterpart").
"""

from __future__ import annotations

import importlib
import inspect
import re
import types
import typing
from dataclasses import dataclass
from pathlib import Path

MAPPING = Path(__file__).resolve().parents[2] / "MAPPING.md"
MISSING = Path(__file__).resolve().parent / "missing.txt"

HEADER = ["Rust", "Python", "TypeScript", "Note"]
BINDING = "Python"
MARK = re.compile(r"\*\*(Excluded|Folded|Native|Array):\*\*\s*(?:(Python|TypeScript):)?")


@dataclass(frozen=True)
class Row:
    """A row of the mapping: the path of its column Rust, its cell for Python, and whether its
    mark applies to Python."""

    rust: str
    cell: str
    marked: bool


class Unreadable(Exception):
    """A cell that the rule of the head of the mapping does not read."""


def split_row(line: str) -> list[str]:
    """The cells of a row of a table, with `\\|` read as `|`."""
    inner = line.strip().removeprefix("|").removesuffix("|")
    return [cell.strip().replace("\\|", "|") for cell in re.split(r"(?<!\\)\|", inner)]


def read_mapping() -> dict[str, Row]:
    """The rows of the tables of the mapping, by the path of their column Rust."""
    rows: dict[str, Row] = {}
    in_table = False
    for line in MAPPING.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            in_table = False
            continue
        cells = split_row(line)
        if cells == HEADER:
            in_table = True
            continue
        if not in_table or set(cells[0]) <= set("-: "):
            continue
        rust, python, _, note = cells
        assert rust.startswith("`") and rust.endswith("`"), f"a path in backticks: {rust}"
        path = rust[1:-1]
        mark = MARK.match(note)
        marked = mark is not None and mark.group(2) in (None, BINDING)
        assert path not in rows, f"`{path}` has two rows"
        rows[path] = Row(path, python, marked)
    return rows


def parent(path: str) -> str | None:
    """The path of the type an item belongs to (`B` of a conversion `impl From<A> for B`), or of
    its module; `None` at the root of the crate."""
    conversion = re.fullmatch(r"impl .* for (.+)", path)
    if conversion:
        return conversion.group(1)
    return path.rsplit("::", 1)[0] if "::" in path else None


def is_to_bind(row: Row, rows: dict[str, Row]) -> bool:
    """Whether the package is to bind the row: neither the row nor the type it is a member of is
    marked for Python (a conversion is no member)."""
    if row.marked:
        return False
    if row.rust.startswith("impl ") and not row.rust.startswith("impl Neg for "):
        return True
    owner = parent(row.rust)
    return owner is None or owner not in rows or not rows[owner].marked


Spec = tuple[str, ...]


def read_cell(cell: str) -> list[Spec]:
    """The counterparts a cell names: `("module", name)`, `("top", name)`,
    `("member", owner, name)` with the owner `""` for the type of the parent row."""
    if not (cell.startswith("`") and cell.endswith("`")):
        raise Unreadable(cell)
    text = cell[1:-1]
    if m := re.match(r"module (symcrys(?:\.\w+)*)$", text):
        return [("module", m.group(1))]
    if m := re.match(r"class (\w+)\b", text):
        return [("top", m.group(1))]
    if m := re.match(r"(\w+) = ", text):
        return [("top", m.group(1))]
    if m := re.match(r"([\w.]+(?:, [\w.]+)+)(?:: .*)?$", text):
        return [spec for name in m.group(1).split(", ") for spec in read_cell(f"`{name}`")]
    if m := re.match(r"(\w+)\.(\w+)(?=[(:\s]|$)", text):
        return [("member", m.group(1), m.group(2))]
    if m := re.match(r"([A-Z]\w*)\(", text):
        return [("top", m.group(1))]
    if m := re.match(r"(?:static )?(\w+)(?=\(|<|: )", text):
        return [("member", "", m.group(1))]
    raise Unreadable(cell)


def module_of(path: str, rows: dict[str, Row]) -> str:
    """The Python module of an item: that of the nearest module among the prefixes of its path
    (of the type `B` of a conversion), `symcrys` at the root."""
    target = parent(path) if path.startswith("impl ") else path
    segments = (target or "").split("::")
    for end in range(len(segments) - 1, 0, -1):
        row = rows.get("::".join(segments[:end]))
        if row is not None and (m := re.match(r"`module (symcrys(?:\.\w+)*)`$", row.cell)):
            return m.group(1)
    return "symcrys"


class Package:
    """The installed package, read by the names of the mapping."""

    def __init__(self, rows: dict[str, Row]) -> None:
        self.rows = rows
        # The module of each name of a class or alias of a row, and the modules by their names.
        self.names: dict[str, str] = {}
        self.modules: dict[str, str] = {}
        for row in rows.values():
            try:
                specs = read_cell(row.cell)
            except Unreadable:
                continue
            for spec in specs:
                if spec[0] == "top":
                    self.names.setdefault(spec[1], module_of(row.rust, rows))
                elif spec[0] == "module":
                    self.modules.setdefault(spec[1].rsplit(".", 1)[-1], spec[1])

    @staticmethod
    def module(name: str) -> types.ModuleType | None:
        """The module `name`, `None` where the package has no such module."""
        try:
            return importlib.import_module(name)
        except ModuleNotFoundError as e:
            if e.name != name:
                raise
            return None

    def top(self, name: str, row: Row) -> object | None:
        """The exported class, alias or module `name`."""
        if name in self.modules:
            return self.module(self.modules[name])
        module = self.module(self.names.get(name, module_of(row.rust, self.rows)))
        return getattr(module, name, None) if module is not None else None

    def owner(self, row: Row) -> object | None:
        """The counterpart of the type, or the module, the item of the row belongs to."""
        path = parent(row.rust)
        if path is None:
            return self.module("symcrys")
        owner = self.rows.get(path)
        if owner is None:
            raise Unreadable(f"the parent `{path}` has no row")
        specs = read_cell(owner.cell)
        if len(specs) != 1 or specs[0][0] not in ("top", "module"):
            raise Unreadable(f"the parent `{path}` is no class, alias or module: {owner.cell}")
        kind, name = specs[0]
        return self.module(name) if kind == "module" else self.top(name, owner)

    @staticmethod
    def has_member(owner: object, name: str) -> bool:
        """Whether a class, a module or each class of a union has the member: an attribute (a
        method, a property, a slot, a constant) or a field the class annotates."""
        if isinstance(owner, types.UnionType) or typing.get_origin(owner) is typing.Union:
            return all(Package.has_member(arg, name) for arg in typing.get_args(owner))
        if hasattr(owner, name):
            return True
        return isinstance(owner, type) and any(
            name in inspect.get_annotations(c) for c in owner.__mro__
        )

    def exists(self, row: Row) -> bool:
        """Whether every counterpart the cell of the row names is in the package."""
        for spec in read_cell(row.cell):
            if spec[0] == "module":
                found = self.module(spec[1]) is not None
            elif spec[0] == "top":
                found = self.top(spec[1], row) is not None
            else:
                owner = self.top(spec[1], row) if spec[1] else self.owner(row)
                found = owner is not None and self.has_member(owner, spec[2])
            if not found:
                return False
        return True


def test_the_mapping_is_read() -> None:
    rows = read_mapping()
    assert len(rows) > 100
    assert any(not is_to_bind(row, rows) for row in rows.values())


def test_every_row_to_bind_is_bound_or_listed_as_missing() -> None:
    rows = read_mapping()
    package = Package(rows)
    errors: list[str] = []
    missing: set[str] = set()
    for row in rows.values():
        if not is_to_bind(row, rows):
            continue
        try:
            if not package.exists(row):
                missing.add(row.rust)
        except Unreadable as e:
            errors.append(f"`{row.rust}`: the cell is not read by the rule of the mapping: {e}")
    listed = MISSING.read_text(encoding="utf-8").splitlines()
    if "" in listed:
        errors.append("tests/missing.txt has no blank lines")
    if listed != sorted(set(listed)):
        errors.append("tests/missing.txt is sorted and holds each path once")
    for path in sorted(set(listed) - missing):
        if path in rows and is_to_bind(rows[path], rows):
            errors.append(f"`{path}` is bound: remove it from tests/missing.txt")
        else:
            errors.append(f"`{path}` is no row to bind: remove it from tests/missing.txt")
    for path in sorted(missing - set(listed)):
        errors.append(f"`{path}` has no counterpart in the package: bind it, or list it in tests/missing.txt")
    assert not errors, "\n".join(errors)
