"""The installed package: its version, its types and the examples of its documentation."""

import doctest
import importlib
import inspect
import pkgutil
import re
import types
from importlib import metadata, resources
from pathlib import Path

import symcrys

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
            if is_class and item.__name__ != name:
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


def test_every_documented_item_has_an_example() -> None:
    undocumented = [name for name, item, _ in documented() if ">>>" not in (item.__doc__ or "")]
    assert not undocumented, f"without an example in its docstring: {undocumented}"
