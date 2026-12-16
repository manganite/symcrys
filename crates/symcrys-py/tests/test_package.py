"""The installed package: its version, its native module and its types."""

import re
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


def test_version_is_that_of_the_package_and_of_the_crate() -> None:
    assert symcrys.version() == metadata.version("symcrys")
    assert symcrys.version() == crate_version()


def test_version_comes_from_the_native_module() -> None:
    assert symcrys.version.__module__ == "symcrys._native"


def test_the_package_ships_its_types() -> None:
    package = resources.files("symcrys")
    assert package.joinpath("py.typed").is_file()
    assert package.joinpath("_native.pyi").is_file()
