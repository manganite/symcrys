"""The families of the keys are listed once (`crates/MAPPING.md`, decision 23), as far as the text
of the code shows it. In the native module no item of its sources but `every_family!` of
`src/families.rs` names the classes of several families, its comments and its imports (`use`)
aside; the families of `every_family!` are the classes of the layer, each with the module, the
kind and the query of its class, and a subset with the family of which it is a subset. In the
layer no code names several families, its comments, docstrings, imports, exports (`__all__`),
annotations, type aliases and the types of `cast` aside, and the unions of the key types of
`symcrys._types` are those of the bases of the classes. A list that names each family in an item
of its own, or by another name than that of its class, is not seen.
"""

from __future__ import annotations

import ast
import importlib
import inspect
import pkgutil
import re
import typing
from pathlib import Path

import pytest

import symcrys
from symcrys import _types
from symcrys._keys import (
    _AffineGroupKey,
    _AxesQueryKey,
    _Key,
    _KeyWithSettings,
    _PlainPointGroupKey,
    _PointGroupKey,
    _SymbolQueryKey,
)

# The sources of the native module, in the checkout.
SOURCES = Path(__file__).resolve().parents[1] / "src"
# The sources of the layer, in the checkout.
LAYER = Path(__file__).resolve().parents[1] / "python" / "symcrys"
# A family of the list of the native module: `Name => module, dimension, kind, query;`, the kind
# of a subset `subset of Family`.
ENTRY = re.compile(r"(\w+) => (\w+), (\d), (\w+)(?: of (\w+))?, (\w+);")
# A literal of Rust, whose braces and slashes are no braces or comments of the code: a raw string
# (`r"…"`, `r#"…"#`, also of bytes), a string, a character.
LITERAL = re.compile(r'(?<![\w])b?r(#*)"[\s\S]*?"\1|"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)\'', re.S)
# The name of an item of Rust, after its attributes: `fn f`, `macro_rules! m`, `impl T`, a call of
# a macro.
ITEM = re.compile(
    r"macro_rules!\s*\w+|(?:fn|struct|enum|trait|const|static|mod|type|union)\s+\w+"
    r"|impl\b[^{;]*?(?=\s*[{;])|\w+!"
)
# The attributes before an item.
ATTRIBUTES = re.compile(r"(?:\s*#!?\[[^\]]*\])*\s*")


def families() -> dict[str, type[_Key]]:
    """The families of the keys: the classes of keys of the modules of the package, by name."""
    found: dict[str, type[_Key]] = {}
    for info in pkgutil.iter_modules(symcrys.__path__):
        module = importlib.import_module(f"symcrys.{info.name}")
        for name, value in vars(module).items():
            if (
                isinstance(value, type)
                and issubclass(value, _Key)
                and not name.startswith("_")
                and value.__module__ == module.__name__
            ):
                found[name] = value
    return found


def comment_end(source: str, i: int) -> int:
    """The end of the comment of the Rust source `source` at `i`: of a line comment its line, of a
    block comment its closing `*/`, block comments nested."""
    if source.startswith("//", i):
        end = source.find("\n", i)
        return len(source) if end < 0 else end
    depth, i = 1, i + 2
    while depth and i < len(source):
        if source.startswith("/*", i):
            depth, i = depth + 1, i + 2
        elif source.startswith("*/", i):
            depth, i = depth - 1, i + 2
        else:
            i += 1
    return i


def pieces(source: str) -> list[tuple[str, bool]]:
    """The Rust source `source` without its comments, in pieces: each literal, marked as one, and
    the code between them."""
    found: list[tuple[str, bool]] = []
    start = i = 0
    while i < len(source):
        literal = LITERAL.match(source, i)
        if literal is not None:
            found += [(source[start:i], False), (literal.group(0), True)]
            start = i = literal.end()
        elif source.startswith(("//", "/*"), i):
            found.append((source[start:i], False))
            start = i = comment_end(source, i)
        else:
            i += 1
    found.append((source[start:], False))
    return found


def items(source: str) -> list[str]:
    """The items of the Rust module `source` at its top level, without comments, each up to its
    `;` or `}`."""
    found, item, depth = [], "", 0
    for piece, literal in pieces(source):
        if literal:
            item += piece
            continue
        for c in piece:
            item += c
            if c in "{([":
                depth += 1
            elif c in "})]":
                depth -= 1
            if depth == 0 and c in ";}":
                found.append(item)
                item = ""
    return found


def item_name(item: str) -> str:
    """The name of the item `item`, after its attributes."""
    attributes = ATTRIBUTES.match(item)
    m = ITEM.search(item, attributes.end() if attributes else 0)
    return " ".join(m.group(0).split()) if m else item.strip().splitlines()[0]


def named(text: str, names: typing.Iterable[str]) -> set[str]:
    """The names of `names` that occur in `text` as words of their own."""
    return {name for name in names if re.search(rf"(?<!\w){name}(?!\w)", text)}


def test_the_tokenizer_reads_raw_strings_and_block_comments() -> None:
    source = (
        'const A: &str = r#"a } " b"#; /* } /* { */ } */ fn f() { "}"; \'{\'; }\n'
        "// fn g() {\nmacro_rules! m { () => {}; }"
    )
    assert [item_name(i) for i in items(source)] == ["const A", "fn f", "macro_rules! m"]
    assert item_name('#[pyfunction]\n#[pyo3(signature = (x))]\nfn key_order(') == "fn key_order"


@pytest.mark.skipif(not SOURCES.is_dir(), reason="an installed package has no sources")
def test_the_families_are_listed_once_in_the_native_module() -> None:
    names = families()
    assert len(names) == 8, "the key types the package binds"
    lists = []
    for source in sorted(SOURCES.glob("*.rs")):
        for item in items(source.read_text(encoding="utf-8")):
            if re.match(r"\s*(?:pub(?:\(crate\))? )?use ", item):
                continue
            if len(named(item, names)) > 1:
                lists.append(f"src/{source.name}: {item_name(item)}")
    assert lists == ["src/families.rs: macro_rules! every_family"], (
        "the items that name several families, of which every_family! is to be the only one:\n"
        + "\n".join(lists)
    )


@pytest.mark.skipif(not SOURCES.is_dir(), reason="an installed package has no sources")
def test_the_list_of_the_native_module_has_the_classes_and_kinds_of_the_layer() -> None:
    table = ENTRY.findall((SOURCES / "families.rs").read_text(encoding="utf-8"))
    names = families()
    assert sorted(name for name, *_ in table) == sorted(names), "every family once"
    for name, module, _dimension, kind, whole, query in table:
        cls = names[name]
        assert cls.__module__ == f"symcrys.{module}", f"{name}: the module of its class"
        if kind == "point":
            assert issubclass(cls, _PlainPointGroupKey), name
        elif kind == "magnetic":
            assert issubclass(cls, _PointGroupKey), name
            assert not issubclass(cls, _PlainPointGroupKey), name
        elif kind == "affine":
            assert issubclass(cls, _AffineGroupKey), name
        else:
            assert kind == "subset", f"{name}: the kind {kind}"
            assert not issubclass(cls, _KeyWithSettings), f"{name}: a subset has no settings"
            assert issubclass(names[whole], _KeyWithSettings), f"{name}: the family of a subset"
            assert names[whole].__module__ == cls.__module__, f"{name}: the module of its family"
        assert (whole != "") == (kind == "subset"), f"{name}: a family of a subset only"


@pytest.mark.skipif(not SOURCES.is_dir(), reason="an installed package has no sources")
def test_the_query_of_each_family_of_the_native_module_is_that_of_its_class() -> None:
    table = ENTRY.findall((SOURCES / "families.rs").read_text(encoding="utf-8"))
    names = families()
    for name, _module, _dimension, _kind, _whole, query in table:
        cls = names[name]
        if query == "none":
            assert not hasattr(cls, "setting_with"), name
            continue
        criteria = list(inspect.signature(getattr(cls, "setting_with")).parameters)[1:]
        if query == "symbol":
            assert issubclass(cls, _SymbolQueryKey), name
            assert criteria == ["symbol"], name
        else:
            assert query == "axes", f"{name}: the query {query}"
            assert issubclass(cls, _AxesQueryKey), name
            assert criteria == ["symbol", "axes", "unique_axis"], name


def test_the_unions_of_the_key_types_are_those_of_the_bases() -> None:
    def members(alias: object) -> set[object]:
        return set(typing.get_args(alias)) or {alias}

    classes = list(families().values())
    point = {c for c in classes if issubclass(c, _PointGroupKey)}
    plain = {c for c in classes if issubclass(c, _PlainPointGroupKey)}
    assert members(_types.CatalogueKey) == set(classes)
    assert members(_types.PointGroupKey) == point
    assert members(_types.AffineGroupKey) == {c for c in classes if issubclass(c, _AffineGroupKey)}
    assert members(_types.MagneticGroupKey) == point - plain


class _Names(ast.NodeVisitor):
    """The families that the code of a node names by a name or a string, but its types."""

    def __init__(self, names: typing.Collection[str]) -> None:
        self.names = names
        self.found: set[str] = set()

    def visit_Name(self, node: ast.Name) -> None:
        if node.id in self.names:
            self.found.add(node.id)

    def visit_Constant(self, node: ast.Constant) -> None:
        if isinstance(node.value, str) and node.value in self.names:
            self.found.add(node.value)

    def visit_arg(self, node: ast.arg) -> None:
        pass  # an annotation

    def visit_FunctionDef(self, node: ast.FunctionDef) -> None:
        for part in (*node.decorator_list, node.args, *node.body):
            self.visit(part)

    def visit_AnnAssign(self, node: ast.AnnAssign) -> None:
        if node.value is not None and not _is_alias(node):
            self.visit(node.value)

    def visit_Call(self, node: ast.Call) -> None:
        # The first argument of `cast` is a type.
        arguments = node.args[1:] if _is_cast(node) else node.args
        for part in (node.func, *arguments, *node.keywords):
            self.visit(part)


def _is_alias(node: ast.AnnAssign) -> bool:
    """Whether `node` is a type alias, `X: TypeAlias = …`."""
    return isinstance(node.annotation, ast.Name) and node.annotation.id == "TypeAlias"


def _is_cast(node: ast.Call) -> bool:
    """Whether `node` is a call of `cast`."""
    return isinstance(node.func, ast.Name) and node.func.id == "cast"


def _is_exports(node: ast.stmt) -> bool:
    """Whether `node` is the list of the exports of a module, `__all__ = …`."""
    return isinstance(node, ast.Assign) and any(
        isinstance(t, ast.Name) and t.id == "__all__" for t in node.targets
    )


def _is_type_checking(node: ast.stmt) -> bool:
    """Whether `node` is a block for type checkers only, `if TYPE_CHECKING:`."""
    return isinstance(node, ast.If) and (
        isinstance(node.test, ast.Name) and node.test.id == "TYPE_CHECKING"
    )


def parts(tree: ast.Module) -> list[ast.stmt]:
    """The parts of a module whose code is checked one by one: each statement, each member of a
    class; no import, no export and no block for type checkers."""
    found: list[ast.stmt] = []
    for statement in tree.body:
        if isinstance(statement, (ast.Import, ast.ImportFrom)):
            continue
        if _is_exports(statement) or _is_type_checking(statement):
            continue
        if isinstance(statement, ast.ClassDef):
            found += statement.body
        else:
            found.append(statement)
    return found


@pytest.mark.skipif(not LAYER.is_dir(), reason="an installed package has no sources")
def test_the_layer_names_several_families_nowhere() -> None:
    names = families()
    lists = []
    for source in sorted(LAYER.glob("*.py")):
        tree = ast.parse(source.read_text(encoding="utf-8"))
        for part in parts(tree):
            visitor = _Names(names)
            visitor.visit(part)
            if len(visitor.found) > 1:
                lists.append(f"{source.name}:{part.lineno}: {sorted(visitor.found)}")
    assert not lists, "the code that names several families:\n" + "\n".join(lists)
