"""The installed package: its version, its types, and the examples of its documentation and of its
README."""

import doctest
import functools
import importlib
import inspect
import pickle
import pkgutil
import re
import types
from importlib import metadata, resources
from pathlib import Path

import symcrys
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
            for base in item.__mro__:
                if not base.__module__.startswith("symcrys"):
                    continue
                for member, value in vars(base).items():
                    if not member.startswith("_") and is_documented_member(value):
                        # A static or class method documents its function.
                        if isinstance(value, (staticmethod, classmethod)):
                            value = value.__func__
                        found.append((f"{module.__name__}.{name}.{member}", value, module))
    return found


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
    checked = 0
    for module in modules():
        for name in getattr(module, "__all__", []):
            value = getattr(module, name)
            if not isinstance(value, type) or isinstance(value, types.GenericAlias):
                continue
            nested = [
                v for v in vars(value).values()
                if isinstance(v, type) and v.__qualname__.startswith(value.__qualname__ + ".")
            ]
            for cls in (value, *nested):
                assert not any(p.startswith("_") for p in cls.__module__.split(".")), cls
                assert "._" not in repr(cls), cls
                checked += 1
    assert checked > 100
    assert symcrys.OverflowError.__module__ == "symcrys"
    from symcrys.magnetic_point_groups import MagneticPointGroup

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


def test_every_documented_item_has_an_example() -> None:
    undocumented = [name for name, item, _ in documented() if ">>>" not in (item.__doc__ or "")]
    assert not undocumented, f"without an example in its docstring: {undocumented}"
