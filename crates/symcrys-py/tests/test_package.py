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
    """The package and each of its modules, the native one included."""
    found = [symcrys]
    for info in pkgutil.walk_packages(symcrys.__path__, "symcrys."):
        found.append(importlib.import_module(info.name))
    return found


def test_version_is_that_of_the_package_and_of_the_crate() -> None:
    assert symcrys.__version__ == metadata.version("symcrys")
    assert symcrys.__version__ == crate_version()


def test_the_package_ships_its_types() -> None:
    package = resources.files("symcrys")
    assert package.joinpath("py.typed").is_file()
    assert package.joinpath("_native.pyi").is_file()


def test_the_examples_of_the_documentation_run() -> None:
    # GUIDE.md §5, "Bindings": every doc comment has an example that runs.
    attempted = 0
    for module in modules():
        result = doctest.testmod(module, optionflags=doctest.ELLIPSIS)
        assert result.failed == 0, f"the examples of {module.__name__}"
        attempted += result.attempted
    assert attempted > 0, "the documentation has examples"


def test_every_exported_item_has_an_example() -> None:
    # Classes, functions and modules: a constant or an alias has no docstring of its own.
    undocumented = [
        f"{module.__name__}.{name}"
        for module in modules()
        for name in getattr(module, "__all__", [])
        if isinstance(item := getattr(module, name), (type, types.ModuleType))
        or inspect.isroutine(item)
        if ">>>" not in (item.__doc__ or "")
    ]
    assert not undocumented, f"exported without an example in its docstring: {undocumented}"
