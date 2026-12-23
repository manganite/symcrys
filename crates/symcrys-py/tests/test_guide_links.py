"""The links of the docstrings to the guide of the documentation site (GUIDE.md §5,
"Documentation"): every class and module of the package but the kinds of errors has one, a line
``Guide: <…>.`` in the section *Notes*, or before the examples in a docstring without sections, to a
page and a section that `docs/` of the checkout has; the npm package links the same place for the
same item. A class or module may link the conventions, or sections of them, each in a line
``Conventions: <…>.`` of its *Notes*, and the npm package links the same ones.
"""

from __future__ import annotations

import inspect
import re
from pathlib import Path

import symcrys
from docstrings import sections
from test_package import documented

ROOT = Path(__file__).resolve().parents[3]
# The sources of the npm package, in the checkout.
TYPESCRIPT = ROOT / "crates" / "symcrys-wasm" / "ts"

SITE = "https://manganite.github.io/symcrys/"
LINK = re.compile(rf"^Guide: <{re.escape(SITE)}(\S*)>\.$", re.M)
CONVENTIONS = re.compile(rf"^Conventions: <{re.escape(SITE)}(conventions\.html(?:#\S+)?)>\.$", re.M)

# A line of links in a doc comment of TypeScript, by its label, and the item it documents.
TYPESCRIPT_LINE = re.compile(
    r"\* (Guide|Conventions): (\{@link [^\n]+\})\.\n"
    r"(?=(?:(?!\*/).)*\*/\s*(?:export (?:class|type|interface|const) )?(export \*|\w+))",
    re.S,
)
TYPESCRIPT_LINK = re.compile(rf"\{{@link {re.escape(SITE)}(\S*) \| [^}}\n]+\}}")

# The items of one package only: the modules of the families and of the lattices, which npm has not,
# and the fractions, which are those of Python here.
MODULES = {
    "crystal_classes",
    "frieze_groups",
    "lattices",
    "line_groups",
    "line_point_groups",
    "magnetic_point_groups",
    "plane_groups",
    "plane_point_groups",
}
ONLY_TYPESCRIPT = {"Rational"}


def linked() -> dict[str, set[str]]:
    """The places that the docstrings of each item link, as they stand after `SITE`, by the last
    part of the name of the item."""
    found: dict[str, set[str]] = {}
    for name, item, _ in documented():
        doc = inspect.cleandoc(item.__doc__ or "")
        places = LINK.findall(doc)
        rest = CONVENTIONS.sub("", doc)
        assert len(places) == rest.count(SITE) <= 1, f"{name}: one link, in the form of a line"
        if places:
            found_in = dict(sections(item, name))
            notes = found_in["Notes"] if "Examples" in found_in else doc.split("\n>>> ")[0]
            assert LINK.search(notes), f"{name}: the link in the notes, before the examples"
            found.setdefault(name.rsplit(".", 1)[-1], set()).update(places)
    return found


def has(place: str) -> bool:
    """Whether the guide has the place: a page, or a section of a page, named by the anchor that the
    site makes of its heading (`docs/conf.py`, `myst_heading_anchors`)."""
    page, _, section = place.partition("#")
    # The pages of the site lie beside each other, `docs/process/` and the sources not on it.
    if not re.fullmatch(r"(?:[\w-]+\.html)?", page):
        return False
    source = ROOT / "docs" / (page or "index.html").replace(".html", ".md")
    if not source.is_file():
        return False
    headings = re.findall(r"^#{1,3} (.+)$", source.read_text(encoding="utf-8"), re.M)
    return not section or section in {
        re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-") for heading in headings
    }


def test_every_link_to_the_guide_names_a_place_that_it_has() -> None:
    missing = [f"{n}: {p}" for n, places in linked().items() for p in places if not has(p)]
    assert not missing, "\n".join(missing)


def test_a_link_to_the_conventions_stands_in_the_notes_of_a_class_or_module() -> None:
    checked = 0
    for name, item, _ in documented():
        places = CONVENTIONS.findall(inspect.cleandoc(item.__doc__ or ""))
        if not places:
            continue
        assert inspect.ismodule(item) or isinstance(item, type), name
        assert CONVENTIONS.findall(dict(sections(item, name)).get("Notes", "")) == places, name
        assert len(set(places)) == len(places) and all(map(has, places)), f"{name}: {places}"
        checked += 1
    assert checked


def test_every_class_and_module_but_the_kinds_of_errors_links_the_guide() -> None:
    links = linked()
    missing = [
        name
        for name, item, _ in documented()
        if (inspect.ismodule(item) or isinstance(item, type))
        # The kinds of errors, but not their base.
        and not (
            isinstance(item, type)
            and issubclass(item, symcrys.SymcrysError)
            and item is not symcrys.SymcrysError
        )
        # Why a value was refused, a part of an error.
        and not name.endswith("Defect")
        and name.rsplit(".", 1)[-1] not in links
    ]
    assert not missing, "\n".join(missing)


def test_both_packages_link_the_same_place_for_the_same_item() -> None:
    typescript: dict[str, dict[str, set[str]]] = {"Guide": {}, "Conventions": {}}
    for source in sorted(TYPESCRIPT.glob("*.ts")):
        text = source.read_text(encoding="utf-8")
        read = 0
        for label, line, item in TYPESCRIPT_LINE.findall(text):
            places = TYPESCRIPT_LINK.findall(line)
            read += len(places)
            # The comment of the package stands before the export of all its items.
            name = "symcrys" if item == "export *" else item
            typescript[label].setdefault(name, set()).update(places)
        assert read == text.count(SITE), f"{source.name}: every link is read with its item"
    # A method in the spelling of TypeScript.
    python = {
        re.sub(r"_([a-z])", lambda m: m.group(1).upper(), name): places
        for name, places in linked().items()
        if name not in MODULES
    }
    assert python == {n: p for n, p in typescript["Guide"].items() if n not in ONLY_TYPESCRIPT}
    stated = {
        name.rsplit(".", 1)[-1]: set(places)
        for name, item, _ in documented()
        if (places := CONVENTIONS.findall(inspect.cleandoc(item.__doc__ or "")))
    }
    assert typescript["Conventions"] == {n: p for n, p in stated.items() if n not in MODULES}
