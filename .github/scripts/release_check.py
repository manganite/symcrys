"""Checks that the checkout is ready to be released, and writes the notes of the release.

    python3 .github/scripts/release_check.py [--tag vX.Y.Z] [--repository OWNER/NAME] [--notes FILE]

The manifests and the lock files name one version, that of `[workspace.package]` of `Cargo.toml`;
with `--tag`, the tag is `v` and that version, and `CHANGELOG.md` has its section with a date and
its link. With `--repository`, the manifests name that repository: npm refuses a package whose
manifest names another one than the workflow runs in. `--notes` writes the section of the version,
without `--tag` that of `[Unreleased]`. Run by `.github/workflows/release.yml`; needs Python 3.11.
"""

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).parents[2]


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")


def versions() -> dict[str, str]:
    """The version of the package `symcrys` by the place that names it."""
    manifest = json.loads(read("crates/symcrys-wasm/package.json"))
    lock = json.loads(read("crates/symcrys-wasm/package-lock.json"))
    site = json.loads(read("docs/package-lock.json"))
    found = {
        "Cargo.toml": tomllib.loads(read("Cargo.toml"))["workspace"]["package"]["version"],
        "crates/symcrys-wasm/package.json": manifest["version"],
        "crates/symcrys-wasm/package-lock.json": lock["version"],
        "crates/symcrys-wasm/package-lock.json, packages": lock["packages"][""]["version"],
        "docs/package-lock.json": site["packages"]["../crates/symcrys-wasm"]["version"],
    }
    for package in tomllib.loads(read("Cargo.lock"))["package"]:
        # The members of the workspace have no source.
        if "source" not in package:
            found[f"Cargo.lock, {package['name']}"] = package["version"]
    return found


def repositories() -> dict[str, str]:
    """The URL of the repository by the manifest that names it."""
    npm = json.loads(read("crates/symcrys-wasm/package.json"))["repository"]["url"]
    python = tomllib.loads(read("crates/symcrys-py/pyproject.toml"))["project"]["urls"]
    return {
        "Cargo.toml": tomllib.loads(read("Cargo.toml"))["workspace"]["package"]["repository"],
        "crates/symcrys-wasm/package.json": npm.removeprefix("git+").removesuffix(".git"),
        "crates/symcrys-py/pyproject.toml": python["Repository"],
    }


def section(changelog: str, heading: str) -> str | None:
    """The text under `## [heading]…` of the changelog, up to the next heading or the links."""
    found = re.search(
        rf"^## \[{re.escape(heading)}\][^\n]*\n(.*?)(?=^## \[|^\[[^\]\n]+\]: |\Z)",
        changelog,
        re.M | re.S,
    )
    return found.group(1).strip() if found else None


def main() -> int:
    parser = argparse.ArgumentParser(description="Checks that the checkout is ready to be released.")
    parser.add_argument("--tag", help="the tag of the release, vX.Y.Z")
    parser.add_argument("--repository", help="the repository of the release, OWNER/NAME")
    parser.add_argument("--notes", type=Path, help="the file for the notes of the release")
    arguments = parser.parse_args()

    errors: list[str] = []
    found = versions()
    version = found["Cargo.toml"]
    for place, other in found.items():
        if other != version:
            errors.append(f"{place} has the version {other}, Cargo.toml {version}")
    if arguments.repository is not None:
        expected = f"https://github.com/{arguments.repository}"
        for place, url in repositories().items():
            if url != expected:
                errors.append(f"{place} names the repository {url}, not {expected}")
    changelog = read("CHANGELOG.md")
    heading = "Unreleased"
    if arguments.tag is not None:
        heading = version
        if not re.fullmatch(r"v\d+\.\d+\.\d+", arguments.tag):
            errors.append(f"the tag {arguments.tag} is not of the form vX.Y.Z")
        elif arguments.tag != f"v{version}":
            errors.append(f"the tag {arguments.tag} is not that of the version {version}")
        if not re.search(rf"^## \[{re.escape(version)}\] - \d{{4}}-\d\d-\d\d$", changelog, re.M):
            errors.append(f"CHANGELOG.md has no heading '## [{version}] - YYYY-MM-DD'")
        if not re.search(rf"^\[{re.escape(version)}\]: ", changelog, re.M):
            errors.append(f"CHANGELOG.md has no link of [{version}]")
    notes = section(changelog, heading)
    if not notes:
        errors.append(f"CHANGELOG.md has nothing under [{heading}]")
    for error in errors:
        print(f"::error::{error}")
    if errors:
        return 1
    if arguments.notes is not None:
        arguments.notes.write_text(f"{notes}\n", encoding="utf-8")
    print(f"symcrys {version}: the manifests, the lock files and the changelog agree")
    return 0


if __name__ == "__main__":
    sys.exit(main())
