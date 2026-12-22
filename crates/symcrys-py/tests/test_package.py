"""The installed package: its version, its types, and the examples of its documentation and of its
README."""

import doctest
import enum
import functools
import importlib
import inspect
import pickle
import pkgutil
import re
import types
from importlib import metadata, resources
from pathlib import Path
from typing import Any

import pytest

import symcrys
from symcrys.crystal_classes import CrystalClass
from symcrys.frieze_groups import FriezeGroup
from symcrys.lattices import UniqueAxis
from symcrys.line_groups import LineGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.magnetic_point_groups import BlackWhitePointGroup, MagneticPointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlanePointGroup
from test_mapping import ALIAS, read_mapping

README = Path(__file__).resolve().parents[1] / "README.md"
WORKSPACE_MANIFEST = Path(__file__).resolve().parents[3] / "Cargo.toml"


def crate_version() -> str:
    """The version of `[workspace.package]` in the manifest of the workspace."""
    text = WORKSPACE_MANIFEST.read_text(encoding="utf-8")
    section = re.search(r"^\[workspace\.package\]\n(.*?)(?=^\[)", text, re.M | re.S)
    assert section is not None, "Cargo.toml has a section [workspace.package]"
    found = re.search(r'^version = "([^"]+)"$', section.group(1), re.M)
    assert found is not None, "[workspace.package] holds the version"
    return found.group(1)


def modules() -> list[types.ModuleType]:
    """The package and each of its modules whose name has no part beginning with `_`."""
    found = [symcrys]
    for info in pkgutil.walk_packages(symcrys.__path__, "symcrys."):
        if not any(part.startswith("_") for part in info.name.split(".")):
            found.append(importlib.import_module(info.name))
    return found


def test_version_is_that_of_the_package_and_of_the_crate() -> None:
    assert symcrys.__version__ == metadata.version("symcrys")
    assert symcrys.__version__ == crate_version()


def test_the_package_ships_its_types() -> None:
    package = resources.files("symcrys")
    assert package.joinpath("py.typed").is_file()
    assert package.joinpath("_native.pyi").is_file()


@functools.cache
def class_aliases() -> set[str]:
    """The names of the type aliases of the mapping whose value is a class
    (``MagneticGroupKey = MagneticPointGroup``), read from the cells `X = …` of
    `crates/MAPPING.md`."""
    found = set()
    for row in read_mapping().values():
        m = ALIAS.match(row.cell)
        if m is not None and isinstance(getattr(symcrys, m.group(1), None), type):
            found.add(m.group(1))
    return found


def is_documented_member(value: object) -> bool:
    """Whether a member of a class has a docstring of its own: a method, a property or a getter
    of a native class (an enum's member or a constant has none)."""
    return (
        inspect.isroutine(value)
        or isinstance(value, (property, staticmethod, classmethod))
        or inspect.isgetsetdescriptor(value)
    )


def documented() -> list[tuple[str, object, types.ModuleType]]:
    """What the package documents for its callers: its modules, the classes and functions they
    export, and the public methods, properties and getters of the exported classes of the package,
    with the module whose names their examples see."""
    found: list[tuple[str, object, types.ModuleType]] = []
    for module in modules():
        found.append((module.__name__, module, module))
        for name in getattr(module, "__all__", []):
            item = getattr(module, name)
            # An alias of a generic type (`NDArray[int64]`) is no class, though Python 3.10 says so.
            is_class = isinstance(item, type) and not isinstance(item, types.GenericAlias)
            if not (is_class or inspect.isroutine(item)):
                continue  # a constant or an alias has no docstring of its own
            if is_class and name in class_aliases():
                continue  # an alias of a class, documented under the name of the class
            found.append((f"{module.__name__}.{name}", item, module))
            if not isinstance(item, type):
                continue
            found += [(f"{module.__name__}.{name}.{m}", v, module) for m, v in members(item)]
    return found


def members(cls: type) -> list[tuple[str, object]]:
    """The public methods, properties and getters of the class `cls` of the package, each as a
    caller finds it: that of the first class of its order of resolution that defines the name."""
    found: dict[str, object] = {}
    for base in cls.__mro__:
        if not base.__module__.startswith("symcrys"):
            continue
        for member, value in vars(base).items():
            if member.startswith("_") or member in found or not is_documented_member(value):
                continue
            # A static or class method documents its function.
            found[member] = (
                value.__func__ if isinstance(value, (staticmethod, classmethod)) else value
            )
    return list(found.items())


def exported_classes() -> list[type]:
    """The classes of the package that its modules export, and the variants nested in them."""
    found: dict[type, None] = {}
    for module in modules():
        for name in getattr(module, "__all__", []):
            value = getattr(module, name)
            if not isinstance(value, type) or isinstance(value, types.GenericAlias):
                continue
            found[value] = None
            for nested in vars(value).values():
                if isinstance(nested, type) and nested.__qualname__.startswith(
                    value.__qualname__ + "."
                ):
                    found[nested] = None
    return list(found)


def test_the_examples_of_the_documentation_run() -> None:
    # GUIDE.md §5, "Bindings": every doc comment has an example that runs. The examples of a
    # getter of a native class, which `doctest.testmod` does not find, run here as well.
    finder = doctest.DocTestFinder(recurse=False)
    runner = doctest.DocTestRunner(optionflags=doctest.ELLIPSIS)
    for name, item, module in documented():
        for example in finder.find(item, name, module=False, globs=dict(vars(module))):
            runner.run(example)
    result = runner.summarize(verbose=False)
    assert result.failed == 0, "the examples of the documentation run"
    assert result.attempted > 0, "the documentation has examples"


def test_the_examples_of_the_readme_run() -> None:
    # The README as the package holds it: the description of its metadata, which PyPI shows.
    readme = metadata.metadata("symcrys")["Description"]
    assert readme.strip() == README.read_text(encoding="utf-8").strip()
    # A fence is of backticks or of tildes; an indented or longer one is refused as unmatched.
    found = re.findall(r"^(```|~~~)([^\n]*)\n(.*?)^\1$", readme, re.M | re.S)
    blocks = [(info, text) for _, info, text in found]
    fences = re.findall(r"^\s*(?:```|~~~)", readme, re.M)
    assert len(fences) == 2 * len(blocks), "every fence opens or closes a block"
    # A session (`pycon`) runs, a command (`sh`) does not; a block fenced otherwise is refused, so
    # that no example is left unchecked.
    assert {info for info, _ in blocks} == {"pycon", "sh"}
    runner = doctest.DocTestRunner()
    for info, text in blocks:
        if info == "pycon":
            session = doctest.DocTestParser().get_doctest(text, {}, README.name, None, None)
            assert session.examples and session.examples[-1].want, "a session shows its result"
            runner.run(session)
    assert runner.summarize(verbose=False).failed == 0, "the examples of the README run"


def test_no_class_names_a_private_module() -> None:
    # Every class the package exports, and every variant nested in it, names a module that a
    # caller imports, in a message of the package, its `repr` and its pickle.
    classes = exported_classes()
    assert len(classes) > 100
    for cls in classes:
        assert not any(p.startswith("_") for p in cls.__module__.split(".")), cls
        assert "._" not in repr(cls), cls
    assert symcrys.OverflowError.__module__ == "symcrys"
    try:
        MagneticPointGroup.One.allows_property(symcrys.TensorProperty.Pyroelectric)  # type: ignore[arg-type]
    except TypeError as error:
        assert str(error).endswith("not symcrys.TensorProperty"), error
    else:
        raise AssertionError("refused")
    defect = symcrys.GroupDefect.Duplicate(0, 2)
    assert "._" not in repr(defect) and pickle.loads(pickle.dumps(defect)) == defect
    member = symcrys.MagneticTensorProperty.Ferromagnetic
    assert pickle.loads(pickle.dumps(member)) is member


def test_python_names_a_method_by_the_class_that_the_caller_called() -> None:
    # Python writes the name of a function into its refusal of the arguments: that of the class the
    # caller called, no base private to the package, and no name under which a variant is defined
    # before it is nested in its class.
    classes = exported_classes()
    checked = 0
    for cls in classes:
        for member, _ in members(cls):
            method = getattr(cls, member)
            if not callable(method):
                continue  # a property or a getter
            with pytest.raises(TypeError) as raised:
                method(unknown=1)
            text = str(raised.value)
            assert not re.search(r"\b_\w", text), text
            if inspect.isfunction(method) or inspect.ismethod(method):
                # A variant has the methods of its enumeration, a class of the package as well.
                (defining, *_) = [c for c in cls.__mro__ if member in vars(c)]
                assert defining in classes, (cls, member)
                assert text.startswith(f"{defining.__qualname__}.{member}() "), text
                checked += 1
        if "__dataclass_fields__" in vars(cls):
            with pytest.raises(TypeError) as raised:
                cls(unknown=1)
            assert str(raised.value).startswith(f"{cls.__qualname__}.__init__() "), raised.value
            checked += 1
    assert checked > 200


def test_an_inherited_method_is_a_method_of_its_class() -> None:
    # A method that several classes have alike pickles, by the module and the class of the caller
    # and on a member, and has the arguments and the docstring it is defined with.
    keys = [
        CrystalClass, MagneticPointGroup, BlackWhitePointGroup, PlanePointGroup, PlaneGroup,
        FriezeGroup, LinePointGroup, LineGroup,
    ]
    for key in keys:
        for member, function in members(key):
            if not inspect.isfunction(function):
                continue
            method = getattr(key, member)
            assert pickle.loads(pickle.dumps(method)) == method, (key, member)
            assert (method.__module__, method.__qualname__) == (
                key.__module__, f"{key.__qualname__}.{member}"
            )
            for base in key.__mro__[1:]:
                defined = vars(base).get(member)
                if inspect.isfunction(defined):
                    assert arguments(defined) == arguments(method)
                    assert inspect.getdoc(defined) == inspect.getdoc(method)
        first: Any = next(iter(key))
        assert pickle.loads(pickle.dumps(first)) is first
        assert pickle.loads(pickle.dumps(first.symbol))() == first.symbol()
    assert pickle.loads(pickle.dumps(UniqueAxis.default))() is UniqueAxis.B
    # Its annotations name the class, no type variable private to the package.
    assert str(inspect.signature(CrystalClass.settings)).endswith("Setting[CrystalClass]]'")
    assert str(inspect.signature(UniqueAxis.default)) == "() -> 'UniqueAxis'"


def arguments(function: object) -> list[str]:
    """The names of the arguments that a caller passes to a function or a class."""
    try:
        signature = inspect.signature(function)  # type: ignore[arg-type]
    except ValueError:  # a class that only the crate makes has no signature
        return []
    return [name for name in signature.parameters if name not in ("self", "cls")]


def test_the_docstring_of_a_class_describes_its_constructor() -> None:
    # Python shows no docstring of the constructor of a native class: that of the class names each
    # of its arguments and says what it raises.
    checked = 0
    for cls in exported_classes():
        if "__new__" not in vars(cls) or issubclass(cls, enum.Enum):
            continue
        names = arguments(cls)
        doc = cls.__doc__ or ""
        assert [n for n in names if f"`{n}`" not in doc] == [], cls
        assert not names or "Raises `" in doc, cls
        checked += bool(names)
    assert checked >= 19


def test_what_takes_an_argument_says_what_it_raises() -> None:
    silent = [
        name for name, item, _ in documented()
        if inspect.isroutine(item) and arguments(item) and "Raises " not in (item.__doc__ or "")
    ]
    # A key and an enumeration made from a text, which `_missing_` reads.
    for cls in exported_classes():
        reads = issubclass(cls, enum.Enum) and any(
            "_missing_" in vars(base) for base in cls.__mro__ if base is not enum.Enum
        )
        if reads and "Raises `" not in (cls.__doc__ or ""):
            silent.append(cls.__qualname__)
    assert not silent, silent


def test_every_documented_item_has_an_example() -> None:
    undocumented = [name for name, item, _ in documented() if ">>>" not in (item.__doc__ or "")]
    assert not undocumented, f"without an example in its docstring: {undocumented}"
