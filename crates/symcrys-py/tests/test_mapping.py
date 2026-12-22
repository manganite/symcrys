"""The installed package against the mapping of the API, `crates/MAPPING.md`, in both directions.

Every row that the package is to bind has its counterpart in the package, every standard trait
that a bound type lists has the counterpart of rule T, and every item of the bindings only is in
the package, or the line of each is in `tests/missing.txt`, and only then. Every key and
enumeration that is bound has the members of the crate (`crates/members.txt`), and every name that
the package exports, and every public member of its classes, is a counterpart of a row or an item
of the bindings only. The head of the mapping says how a row is read: which rows a binding is to
bind ("How to read it": the marks), how the name of a counterpart is read from the column Python
("Reading a counterpart"), and what the lines of `tests/missing.txt` are.
"""

from __future__ import annotations

import ast
import builtins
import enum
import functools
import importlib
import importlib.util
import inspect
import pkgutil
import re
import types
import typing
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path

MAPPING = Path(__file__).resolve().parents[2] / "MAPPING.md"
MEMBERS = Path(__file__).resolve().parents[2] / "members.txt"
MISSING = Path(__file__).resolve().parent / "missing.txt"
SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "members.py"

HEADER = ["Rust", "Python", "TypeScript", "Note"]
ONLY_HEADER = ["Python", "TypeScript", "Note"]
BINDING = "Python"
MARK = re.compile(r"\*\*(Excluded|Folded|Native|Array):\*\*\s*(?:(Python|TypeScript):)?")
# The list of traits at the end of a note, and the exclusion of some of them from bindings.
TRAITS = re.compile(r"Traits: ([\w, ]+?)(?: \(([\w, ]+): no ([\w, ]+) — [^()]+\))?\.$")
PACKAGE = "symcrys"
# The line of an item of the bindings only in `tests/missing.txt`.
ONLY = "[only] "
# The line of a signature of a bound row that the package does not declare yet.
OVERLOAD = re.compile(r"^(.+) \(overload: ([^()]+)\)$")
# The cell of a type alias, `X = …`.
ALIAS = re.compile(r"`(\w+) = ")
# The methods of the order of rule T, the rich comparisons, and the constructors.
ORDER = ("__lt__", "__le__", "__gt__", "__ge__")
RICH_COMPARISONS = ("__eq__", "__ne__", *ORDER)
CONSTRUCTORS = ("__new__", "__init__")
# What the dict of a native class holds for its methods and slots.
NATIVE = (
    types.WrapperDescriptorType,
    types.BuiltinFunctionType,
    types.MethodDescriptorType,
    types.ClassMethodDescriptorType,
)


@dataclass(frozen=True)
class Row:
    """A row of the mapping: the path of its column Rust, its cell for Python, whether its mark
    applies to Python, and the standard traits its note lists."""

    rust: str
    cell: str
    marked: bool
    traits: tuple[str, ...]


class Unreadable(Exception):
    """A cell that the rule of the head of the mapping does not read."""


def split_row(line: str) -> list[str]:
    """The cells of a row of a table, with `\\|` read as `|`."""
    inner = line.strip().removeprefix("|").removesuffix("|")
    return [cell.strip().replace("\\|", "|") for cell in re.split(r"(?<!\\)\|", inner)]


def read_tables(header: list[str]) -> list[list[str]]:
    """The rows of the tables of the mapping with the header, as cells."""
    found: list[list[str]] = []
    in_table = False
    for line in MAPPING.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            in_table = False
            continue
        cells = split_row(line)
        if cells == header:
            in_table = True
            continue
        if in_table and not set(cells[0]) <= set("-: "):
            found.append(cells)
    return found


def read_mapping() -> dict[str, Row]:
    """The rows of the tables of the mapping, by the path of their column Rust."""
    rows: dict[str, Row] = {}
    for rust, python, _, note in read_tables(HEADER):
        assert rust.startswith("`") and rust.endswith("`"), f"a path in backticks: {rust}"
        path = rust[1:-1]
        mark = MARK.match(note)
        marked = mark is not None and mark.group(2) in (None, BINDING)
        listed = TRAITS.search(note)
        traits: tuple[str, ...] = ()
        if listed:
            excluded = listed.group(3).split(", ") if BINDING in (listed.group(2) or "") else []
            traits = tuple(t for t in listed.group(1).split(", ") if t not in excluded)
        assert path not in rows, f"`{path}` has two rows"
        rows[path] = Row(path, python, marked, traits)
    return rows


def read_only() -> list[str]:
    """The items of the bindings only that Python has: `module:name`, `module:Class.member`."""
    items = []
    for python, _, _ in read_tables(ONLY_HEADER):
        if python == "—":
            continue
        m = re.fullmatch(r"`(symcrys(?:\.\w+)*:\w+(?:\.\w+)?)(?:: .*| = .*)?`", python)
        if m is None:
            raise Unreadable(f"an item of the bindings only: {python}")
        items.append(m.group(1))
    return items


@functools.cache
def members_script() -> types.ModuleType:
    """The script that writes the members into the modules of the package, `scripts/members.py`."""
    spec = importlib.util.spec_from_file_location("members", SCRIPT)
    assert spec is not None and spec.loader is not None, f"the script {SCRIPT}"
    script = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(script)
    return script


def python_name(variant: str) -> str:
    """The name in Python of the member of the variant `variant` (rule K), by the scheme of the
    script that writes the members."""
    name: str = members_script().python_name(variant)
    return name


def read_members() -> dict[str, list[tuple[str, str]]]:
    """The members of the keys and enumerations of the crate, by the path of their type: the
    name in Python and the value of each, in their order."""
    members: dict[str, list[tuple[str, str]]] = defaultdict(list)
    for line in MEMBERS.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            path, name, value = line.split("\t")
            members[path].append((python_name(name), value))
    return dict(members)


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
    if m := re.match(r"class (\w+)(?:\([^)]*\))?(?:: (.*))?$", text):
        fields = re.findall(r"(?:^|, )(\w+): ", m.group(2) or "")
        return [("top", m.group(1))] + [("member", m.group(1), f) for f in fields]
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
    return PACKAGE


def is_package_class(owner: object) -> bool:
    """Whether `owner` is a class that the package defines, in one of its modules."""
    return isinstance(owner, type) and (
        owner.__module__ == PACKAGE or owner.__module__.startswith(PACKAGE + ".")
    )


@functools.cache
def stubs() -> dict[str, ast.ClassDef]:
    """The classes of the stubs of the package (its `.pyi` files), by name."""
    found: dict[str, ast.ClassDef] = {}
    package = importlib.import_module(PACKAGE)
    assert package.__file__ is not None
    for file in sorted(Path(package.__file__).parent.rglob("*.pyi")):
        for node in ast.walk(ast.parse(file.read_text(encoding="utf-8"))):
            if isinstance(node, ast.ClassDef):
                found.setdefault(node.name, node)
    return found


def signatures_of(cell: str) -> int:
    """The number of the signatures that a cell names: its text in backticks, split at each `;`
    outside brackets (overloads, rule S and decision 3); 1 for a cell of one signature."""
    depth, count = 0, 1
    for c in cell[1:-1]:
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == ";" and depth == 0:
            count += 1
    return count


def is_overload(node: ast.FunctionDef) -> bool:
    """Whether a function of a class is decorated `@overload`."""
    return any(
        (isinstance(d, ast.Name) and d.id == "overload")
        or (isinstance(d, ast.Attribute) and d.attr == "overload")
        for d in node.decorator_list
    )


def declared_signatures(cls: type, names: tuple[str, ...]) -> int:
    """The number of the signatures that the package declares for the member of the class with
    one of the names: its overloads, or 1 for a member without overloads. Of a native class its
    stub, of a class of the layer its source, of the first class in its order that defines it."""
    for base in cls.__mro__:
        if not is_package_class(base) or not any(n in vars(base) for n in names):
            continue
        values = [vars(base)[n] for n in names if n in vars(base)]
        if any(is_native(getattr(v, "__func__", v)) for v in values):
            functions = stub_functions(base, names)
        elif not any(
            inspect.isfunction(v) or isinstance(v, (staticmethod, classmethod)) for v in values
        ):
            return 1  # a property, a getter or a constant has one signature
        else:
            # The class of the source that holds the function, by the line of its code: its name is
            # that of the class of the caller, not of the base or the variant that defines it
            # (`symcrys._methods`); a function without a source (of a `dataclass`) has one signature.
            function = next(v for v in values if inspect.isfunction(v) or hasattr(v, "__func__"))
            code = getattr(function, "__func__", function).__code__
            source = Path(code.co_filename)
            if not source.is_file():
                return 1
            classes = [
                n for n in ast.parse(source.read_text(encoding="utf-8")).body
                if isinstance(n, ast.ClassDef)
                and n.lineno <= code.co_firstlineno <= (n.end_lineno or n.lineno)
            ]
            assert classes, f"{cls.__qualname__}: the class of the source that defines {names}"
            functions = [
                n
                for c in classes
                for n in c.body
                if isinstance(n, ast.FunctionDef) and n.name in names
            ]
        overloads = [f for f in functions if is_overload(f)]
        return len(overloads) or 1
    raise Unreadable(f"{cls.__qualname__} defines none of {names}")


def stub_functions(cls: type, names: tuple[str, ...]) -> list[ast.FunctionDef]:
    """The functions of the stub of a native class with one of the names, overloads included."""
    stub = stubs().get(cls.__name__)
    if stub is None:
        raise Unreadable(f"the native class {cls.__module__}.{cls.__qualname__} has no stub")
    return [n for n in stub.body if isinstance(n, ast.FunctionDef) and n.name in names]


def is_native(value: object) -> bool:
    """Whether a value of a class's dict comes from a native class (PyO3): a slot wrapper or a
    built-in method, not a Python function."""
    return isinstance(value, NATIVE)


def defines(cls: type, name: str) -> bool:
    """Whether the attribute `name` of the class comes from a class of the package (a value
    `None`, as Python sets `__hash__` beside `__eq__`, defines nothing). CPython puts all six
    rich comparisons into the dict of a native class that has one, and a native constructor takes
    any arguments: for these the stub of the class decides, which `stubtest` holds to it."""
    for base in cls.__mro__:
        if name in vars(base):
            value = vars(base)[name]
            if not is_package_class(base) or value is None:
                return False
            if is_native(value) and name in RICH_COMPARISONS + CONSTRUCTORS:
                return bool(stub_functions(base, (name,)))
            return True
    return False


def reads_text(cls: type) -> bool:
    """Whether the class makes a value from a text (rule T, `FromStr`): an enum by `_missing_`,
    a class by `parse` or by a constructor that takes a `str`."""
    if issubclass(cls, enum.Enum):
        return defines(cls, "_missing_")
    if defines(cls, "parse"):
        return True
    text = re.compile(r"\bstr\b")
    for base in cls.__mro__:
        constructors = [vars(base)[c] for c in CONSTRUCTORS if c in vars(base)]
        if not is_package_class(base) or not constructors:
            continue
        if any(is_native(c) for c in constructors):
            functions = stub_functions(base, CONSTRUCTORS)
            arguments = [
                a
                for f in functions
                for a in (f.args.posonlyargs + f.args.args)[1:] + f.args.kwonlyargs
            ]
            return any(
                a.annotation is not None and text.search(ast.unparse(a.annotation))
                for a in arguments
            )
        return any(
            text.search(str(p.annotation))
            for c in constructors
            for p in inspect.signature(c).parameters.values()
        )
    return False


def has_trait(cls: type, trait: str) -> bool:
    """Whether the class has the counterpart of the trait by rule T."""
    is_enum = issubclass(cls, enum.Enum)
    if trait == "Display":
        return issubclass(cls, BaseException) or defines(cls, "__str__")
    if trait == "FromStr":
        return reads_text(cls)
    if trait == "Error":
        return issubclass(cls, Exception)
    if trait in ("Eq", "PartialEq"):
        return is_enum or defines(cls, "__eq__")
    if trait == "Hash":
        return getattr(cls, "__hash__", None) is not None and (is_enum or defines(cls, "__hash__"))
    if trait == "Ord":
        return all(defines(cls, m) for m in ORDER)
    if trait == "Default":
        return hasattr(cls, "default") or hasattr(cls, "identity")
    if trait == "Neg":
        return defines(cls, "__neg__")
    raise Unreadable(f"a trait that rule T does not map: {trait}")


def protocols_without_trait(cls: type, traits: tuple[str, ...]) -> list[str]:
    """The protocols of rule T that the class has, but not the trait of the crate they map."""
    found = []
    if "Display" not in traits and defines(cls, "__str__"):
        found.append("__str__")
    if not {"Eq", "PartialEq"} & set(traits) and defines(cls, "__eq__"):
        found.append("__eq__")
    if "Hash" not in traits and defines(cls, "__hash__"):
        found.append("__hash__")
    if "Ord" not in traits:
        found += [m for m in ORDER if defines(cls, m)]
    if "Neg" not in traits and defines(cls, "__neg__"):
        found.append("__neg__")
    return found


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
            return self.module(PACKAGE)
        owner = self.rows.get(path)
        if owner is None:
            raise Unreadable(f"the parent `{path}` has no row")
        specs = read_cell(owner.cell)
        if len(specs) < 1 or specs[0][0] not in ("top", "module"):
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

    def signature_count(self, row: Row) -> int:
        """The number of the signatures that the package declares for the counterpart of the row:
        of a constructor (`X(…)`) those of the class, of a member those of the member."""
        spec = read_cell(row.cell)[0]
        names: tuple[str, ...]
        if spec[0] == "top" and re.match(r"`[A-Z]\w*\(", row.cell):
            cls = self.top(spec[1], row)
            names = CONSTRUCTORS
        elif spec[0] == "member":
            cls = self.top(spec[1], row) if spec[1] else self.owner(row)
            names = (spec[2],)
        else:
            raise Unreadable(f"`{row.rust}` names several signatures of no member: {row.cell}")
        if not isinstance(cls, type):
            raise Unreadable(f"`{row.rust}`: the signatures of a member of no class")
        return declared_signatures(cls, names)

    def type_of(self, row: Row) -> object | None:
        """The counterpart of the row of a type: the class or alias its cell names first."""
        spec = read_cell(row.cell)[0]
        return self.top(spec[1], row) if spec[0] == "top" else None

    def only(self, item: str) -> tuple[object | None, str]:
        """An item of the bindings only, `module:name` or `module:Class.member`: the module or
        the class that holds it, and its name."""
        module_name, _, qualified = item.partition(":")
        module = self.module(module_name)
        first, _, member = qualified.partition(".")
        if not member:
            return module, first
        return (getattr(module, first, None) if module is not None else None), member

    def has_only(self, item: str) -> bool:
        """Whether the package has the item of the bindings only."""
        owner, name = self.only(item)
        return owner is not None and self.has_member(owner, name)

    def allowed(self) -> tuple[dict[str, set[str]], dict[type, set[str]]]:
        """The names that each module of the package may export, and the public members that
        each class may have: the counterparts of the rows to bind and of the traits they list, the
        members of the keys and enumerations, and the items of the bindings only."""
        exports: dict[str, set[str]] = defaultdict(set)
        members: dict[type, set[str]] = defaultdict(set)

        def allow(owner: object, name: str) -> None:
            if isinstance(owner, types.ModuleType):
                exports[owner.__name__].add(name)
            elif isinstance(owner, types.UnionType) or typing.get_origin(owner) is typing.Union:
                for arg in typing.get_args(owner):
                    allow(arg, name)
            elif isinstance(owner, type):
                members[owner].add(name)

        for row in self.rows.values():
            if not is_to_bind(row, self.rows):
                continue
            try:
                specs = read_cell(row.cell)
            except Unreadable:
                continue
            for spec in specs:
                if spec[0] == "module":
                    package, _, name = spec[1].rpartition(".")
                    exports[package].add(name)
                elif spec[0] == "top":
                    exports[self.names.get(spec[1], module_of(row.rust, self.rows))].add(spec[1])
                else:
                    try:
                        owner = self.top(spec[1], row) if spec[1] else self.owner(row)
                    except Unreadable:
                        continue
                    allow(owner, spec[2])
            cls = self.type_of(row) if row.traits else None
            if isinstance(cls, type):
                # The public names of rule T: `X.default()` and, where the constructor takes the
                # parts, `X.parse(text)`.
                members[cls].update(
                    name
                    for trait, name in (("Default", "default"), ("FromStr", "parse"))
                    if trait in row.traits
                )
        for path, names in read_members().items():
            entry = self.rows.get(path)
            cls = self.type_of(entry) if entry is not None and is_to_bind(entry, self.rows) else None
            if isinstance(cls, type):
                members[cls].update(name for name, _ in names)
        for item in read_only():
            owner, name = self.only(item)
            allow(owner, name)
        return exports, members


def public_modules() -> list[types.ModuleType]:
    """The package and each of its modules whose name has no part beginning with `_`."""
    package = importlib.import_module(PACKAGE)
    found = [package]
    for info in pkgutil.walk_packages(package.__path__, PACKAGE + "."):
        if not any(part.startswith("_") for part in info.name.split(".")):
            found.append(importlib.import_module(info.name))
    return found


def test_the_mapping_is_read() -> None:
    rows = read_mapping()
    assert len(rows) > 100
    assert any(not is_to_bind(row, rows) for row in rows.values())
    assert any(row.traits for row in rows.values())
    assert len(read_only()) > 0
    assert len(read_members()) > 30


def test_every_counterpart_is_bound_or_listed_as_missing() -> None:
    rows = read_mapping()
    package = Package(rows)
    errors: list[str] = []
    missing: set[str] = set()
    bound_traits: dict[str, tuple[str, ...]] = {}
    # The bound rows whose cells name several signatures: the number named and declared.
    overloaded: dict[str, tuple[int, int]] = {}
    for row in rows.values():
        if not is_to_bind(row, rows):
            continue
        try:
            if not package.exists(row):
                missing.add(row.rust)
                continue
            # Every row of a member or a constructor: a cell of one signature has no more declared;
            # a conversion that is one signature of a constructor leaves the signatures to the
            # row of the constructor.
            if row.rust.startswith("impl ") and re.match(r"`[A-Z]\w*\(", row.cell):
                continue
            named = signatures_of(row.cell)
            try:
                overloaded[row.rust] = (named, package.signature_count(row))
            except Unreadable:
                if named > 1:
                    raise
        except Unreadable as e:
            errors.append(f"`{row.rust}`: the cell is not read by the rule of the mapping: {e}")
            continue
        if not row.traits:
            continue
        cls = package.type_of(row)
        if not isinstance(cls, type):
            errors.append(f"`{row.rust}` lists traits, but its counterpart is no class")
            continue
        bound_traits[row.rust] = row.traits
        try:
            missing.update(f"{row.rust}: {t}" for t in row.traits if not has_trait(cls, t))
        except Unreadable as e:
            errors.append(f"`{row.rust}`: {e}")
    only = read_only()
    missing.update(ONLY + item for item in only if not package.has_only(item))
    listed = MISSING.read_text(encoding="utf-8").splitlines()
    if "" in listed:
        errors.append("tests/missing.txt has no blank lines")
    if listed != sorted(set(listed)):
        errors.append("tests/missing.txt is sorted and holds each line once")
    # The signatures of a bound row that the package does not declare: one line each, as many as
    # the cell names beyond those declared.
    listed_overloads: dict[str, int] = defaultdict(int)
    for line in listed:
        if m := OVERLOAD.match(line):
            if overloaded.get(m.group(1), (1, 0))[0] < 2:
                errors.append(
                    f"`{line}` names a signature of no bound row whose cell names several: "
                    "remove it from tests/missing.txt"
                )
            listed_overloads[m.group(1)] += 1
    for path, (named, declared) in sorted(overloaded.items()):
        count = listed_overloads[path]
        if declared > named:
            errors.append(
                f"`{path}`: the package declares {declared} signatures, the mapping names "
                f"{named}: name each in the mapping"
            )
        elif declared + count != named:
            errors.append(
                f"`{path}`: the mapping names {named} signatures, the package declares "
                f"{declared}, and tests/missing.txt lists {count}: list each signature that is "
                "not declared as `path (overload: …)`, and only those"
            )
    listed = [line for line in listed if not OVERLOAD.match(line)]
    for line in sorted(set(listed) - missing):
        path, _, trait = line.partition(": ")
        listed_row = rows.get(path)
        if line.startswith(ONLY):
            known = line.removeprefix(ONLY) in only
            reason = "is bound" if known else "is no item of the bindings only"
        elif (
            listed_row is None
            or not is_to_bind(listed_row, rows)
            or trait not in (*listed_row.traits, "")
        ):
            reason = "is no row to bind, nor a trait that one lists"
        elif trait and path not in bound_traits:
            reason = f"names a trait of `{path}`, which is not bound and whose line covers it"
        else:
            reason = "is bound"
        errors.append(f"`{line}` {reason}: remove it from tests/missing.txt")
    for line in sorted(missing - set(listed)):
        errors.append(
            f"`{line}` has no counterpart in the package: bind it, or list it in tests/missing.txt"
        )
    assert not errors, "\n".join(errors)


def test_the_members_of_keys_and_enumerations_are_those_of_the_crate() -> None:
    # The members of an enum, their names, their values and their order, are those that
    # `crates/members.txt` lists (rules K and E), held to the crate by its test.
    rows = read_mapping()
    package = Package(rows)
    errors: list[str] = []
    for path, expected in read_members().items():
        row = rows.get(path)
        if row is None or not is_to_bind(row, rows) or not package.exists(row):
            continue
        cls = package.type_of(row)
        if not (isinstance(cls, type) and issubclass(cls, enum.Enum)):
            errors.append(f"`{path}` is bound, but its counterpart is no enum.Enum")
            continue
        found = [(name, member.value) for name, member in cls.__members__.items()]
        if found != expected:
            extra = [m for m in found if m not in expected]
            lacking = [m for m in expected if m not in found]
            errors.append(
                f"`{path}`: members not of the crate {extra}, members missing {lacking}"
                if extra or lacking
                else f"`{path}`: the members are not in the order of the crate"
            )
        # The union of the symbols of a key (rule K), an item of the bindings only beside it.
        # A union of one `Literal` per symbol, or one `Literal` of a key of one member.
        symbols = getattr(importlib.import_module(cls.__module__), f"{cls.__name__}Symbol", None)
        literals = typing.get_args(symbols) if typing.get_origin(symbols) is typing.Union else ()
        written = [v for literal in literals or (symbols,) for v in typing.get_args(literal)]
        if symbols is not None and written != [v for _, v in expected]:
            errors.append(f"`{path}`: {cls.__name__}Symbol is not the union of its symbols")
    assert not errors, "\n".join(errors)


def test_every_export_is_a_counterpart() -> None:
    # Every name in `__all__` of a module, and every public member of a class the package
    # exports, is a counterpart of a row to bind, of a trait it lists or of a member of a key or
    # enumeration, or an item of the bindings only.
    rows = read_mapping()
    exports, members = Package(rows).allowed()
    errors: list[str] = []
    for module in public_modules():
        parent_name, _, last = module.__name__.rpartition(".")
        if parent_name and last not in exports[parent_name]:
            errors.append(f"the module {module.__name__} is no counterpart of a row")
        names = getattr(module, "__all__", None)
        if names is None:
            errors.append(f"the module {module.__name__} has no __all__")
            continue
        # What a module defines, and every class or function it gives as its own, it exports.
        for name, value in vars(module).items():
            if (
                not name.startswith("_")
                and getattr(value, "__module__", None) == module.__name__
                and name not in names
                # The one name of a builtin, `OverflowError`, is an attribute only (rule X).
                and not hasattr(builtins, name)
            ):
                errors.append(f"{module.__name__}.{name} is the module's own but not in __all__")
        for name in names:
            value = getattr(module, name, None)
            if name not in exports[module.__name__]:
                errors.append(
                    f"{module.__name__}.{name} is no counterpart of a row and no item of the "
                    "bindings only"
                )
            # An alias of a generic type (`NDArray[int64]`) is no class, though Python 3.10 says so.
            is_class = isinstance(value, type) and not isinstance(value, types.GenericAlias)
            if is_class and not is_package_class(value):
                errors.append(f"{module.__name__}.{name} is a class of no module of the package")
            if not is_package_class(value):
                continue
            assert isinstance(value, type)
            allowed = set().union(*(members[c] for c in value.__mro__ if c in members))
            for base in value.__mro__:
                if not is_package_class(base):
                    continue
                # Attributes, and fields annotated without a default.
                for member in [*vars(base), *inspect.get_annotations(base)]:
                    if not member.startswith("_") and member not in allowed:
                        errors.append(
                            f"{module.__name__}.{name}.{member} is no counterpart of a row and "
                            "no item of the bindings only"
                        )
    assert not errors, "\n".join(sorted(set(errors)))


def is_member(row: Row, rows: dict[str, Row]) -> bool:
    """Whether the item of the row belongs to a type (a member, a variant, a conversion), not to a
    module."""
    owner = rows.get(parent(row.rust) or "")
    return owner is not None and not owner.cell.startswith("`module ")


def test_a_protocol_only_where_the_crate_has_the_trait() -> None:
    # The protocols of rule T (`str`, `==`, `hash`, the order, `-x`) of a class that the package
    # defines for a type of the crate exist only where the type has the trait.
    rows = read_mapping()
    package = Package(rows)
    errors: list[str] = []
    for row in rows.values():
        if not is_to_bind(row, rows) or is_member(row, rows):
            continue
        try:
            cls = package.type_of(row) if package.exists(row) else None
        except Unreadable:
            continue
        # An alias of a generic type (`PointOp`) is no class, though Python 3.10 says so.
        is_class = isinstance(cls, type) and not isinstance(cls, types.GenericAlias)
        # An alias of a class (`MagneticGroupKey = MagneticPointGroup`) has the protocols of the
        # row of the class.
        if is_class and is_package_class(cls) and not ALIAS.match(row.cell):
            assert isinstance(cls, type)
            for protocol in protocols_without_trait(cls, row.traits):
                errors.append(f"`{row.rust}`: {cls.__name__}.{protocol} without the trait")
    assert not errors, "\n".join(errors)


def test_no_export_hides_a_builtin() -> None:
    # Rule X: `from symcrys import *` hides none of Python's own names (`OverflowError`).
    hiding = [
        f"{module.__name__}.{name}"
        for module in public_modules()
        for name in getattr(module, "__all__", [])
        if hasattr(builtins, name)
    ]
    assert not hiding, f"names of builtins in __all__: {hiding}"
