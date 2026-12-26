"""The pages of the reference of the Python package, written from the package as installed.

The items are those of the ``__all__`` of each public module (`MODULES`), and `OverflowError`, which
it leaves out, so that no page lists them by hand. A module has a page with its docstring, its
classes by topic (`TOPICS`), and its constants and type aliases with their values; a class has a
page with its docstring, a table of its methods, its attributes, and the members of an enumeration
or the variants of one with data; a method has a page of its own. The pages are reStructuredText for
autodoc and autosummary, written into the source directory of the build before Sphinx reads it, and
are no part of the repository.

The build fails where `MODULES` are not the public modules of the package, where a class of a module
with topics belongs to none or to two, where a topic names a class that the module does not have,
and where an item, a method, an attribute, a member or a variant is missing in the reference as
built.
"""

from __future__ import annotations

import enum
import importlib
import inspect
import pkgutil
import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING, Any

from numpydoc.docscrape_sphinx import get_doc_object  # type: ignore[import-untyped]
from sphinx.errors import ExtensionError

if TYPE_CHECKING:
    from collections.abc import Iterable
    from types import ModuleType

    from sphinx.application import Sphinx
    from sphinx.environment import BuildEnvironment

PACKAGE = "symcrys"

#: The public modules in the order of the menu, each with the title of its page.
MODULES = {
    "symcrys": "The package",
    "symcrys.crystal_classes": "Crystal classes",
    "symcrys.magnetic_point_groups": "Magnetic point groups",
    "symcrys.plane_point_groups": "Plane point groups",
    "symcrys.plane_groups": "Plane groups",
    "symcrys.frieze_groups": "Frieze groups",
    "symcrys.line_point_groups": "Point groups of the line",
    "symcrys.line_groups": "Line groups",
    "symcrys.lattices": "Lattices",
    "symcrys.tolerances": "Tolerances",
}

#: The classes of the modules with many of them by topic, in the order of their page. The errors
#: and their defects make a topic of their own, the last (`ERRORS`).
TOPICS: dict[str, dict[str, tuple[str, ...]]] = {
    "symcrys": {
        "Settings and what they answer": (
            "Setting",
            "SiteSymmetry",
            "OrbitEntry",
            "WyckoffPosition",
            "MagneticWyckoffPosition",
            "WyckoffDistance",
            "CrystalForm",
            "SymmetryElement",
            "SymmetryElementKind",
            "AsymmetricUnit",
            "AsymmetricUnitCondition",
            "Inequality",
            "Facet",
            "SymbolPosition",
            "DirectionElements",
        ),
        "Operations and changes of coordinates": (
            "SymOp",
            "CartesianOp",
            "OperationDescription",
            "AffineOperationDescription",
            "CartesianOperationDescription",
            "OperationKind",
            "AffineOperationKind",
            "Sense",
            "CoordinateChange",
            "Coordinates",
        ),
        "Directions and faces": (
            "Uvw",
            "Hkl",
            "Uvtw",
            "Hkil",
            "SymbolicIndex",
            "SymbolicIndices",
            "SymbolicDirection",
        ),
        "Groups of your own": (
            "AffineGroup",
            "CartesianGroup",
            "PointGroupMap",
            "FamilyGroupMap",
            "Identified",
            "AffineIdentified",
            "CartesianIdentified",
        ),
        "Property tensors": (
            "TensorSpec",
            "MagneticTensorSpec",
            "TensorForm",
            "ComponentClass",
            "Tensor",
            "TensorProperty",
            "MagneticTensorProperty",
            "TensorRank",
            "TensorKind",
            "IntrinsicSymmetry",
            "TimeParity",
            "VoigtFactor",
            "OrthogonalMatrix",
        ),
    },
    "symcrys.lattices": {
        "Lattices and their classification": (
            "LatticeBasis",
            "BravaisLattice",
            "LatticeSystem",
            "PlaneBravaisLattice",
            "PlaneLatticeSystem",
            "AxialSystem",
        ),
        "Parameters of a cell": (
            "CellParameters",
            "PlaneCellParameters",
            "CellAngles",
            "CellRestrictions",
            "CellParameter",
            "CellAngle",
        ),
        "Cells of the Bravais lattices": (
            "LatticeCell",
            "MonoclinicCell",
            "CentredOrthorhombicCell",
            "PrimitiveTetragonalCell",
            "BodyCentredTetragonalCell",
            "RhombohedralCell",
            "HexagonalCell",
            "CentredCubicCell",
            "UniqueAxis",
            "CellChoice",
            "OrthorhombicSetting",
            "RhombohedralSetting",
            "TripleHexagonalCell",
        ),
    },
}
ERRORS = "Errors"

#: The names that a module has beside its ``__all__``: the one that would hide Python's own under
#: ``from symcrys import *``.
_BESIDE_ALL = {"symcrys": ("OverflowError",)}

#: The metadata of a page without the column "On this page", whose one entry would be the item of
#: its title.
NO_CONTENTS = ":html_theme.sidebar_secondary.remove: true\n"

INDEX = """\
API reference
=============

The reference of the Python package by module and topic. What the notions mean and how they fit
together says the `guide <{address}>`_, with every example in Python too.

.. autosummary::

{summary}

.. toctree::
   :hidden:

{pages}
"""


@dataclass
class _Class:
    """The public names of a class that the package defines, those of its bases in the package
    included, each kind sorted but for the members and variants, which keep their order."""

    methods: list[str] = field(default_factory=list)
    attributes: list[str] = field(default_factory=list)
    properties: list[str] = field(default_factory=list)
    #: The members of an enumeration with their values.
    members: dict[str, object] = field(default_factory=dict)
    variants: list[str] = field(default_factory=list)

    @classmethod
    def of(cls, item: type) -> _Class:
        found = cls()
        if issubclass(item, enum.Enum):
            found.members.update({n: m.value for n, m in item.__members__.items()})
        names = {
            name: None
            for base in reversed(item.__mro__)
            if base.__module__.partition(".")[0] == PACKAGE
            for name in (*inspect.get_annotations(base), *vars(base))
            if not name.startswith("_") and name not in found.members
        }
        for name in names:
            # `None` for an attribute that only an annotation names.
            value = inspect.getattr_static(item, name, None)
            if isinstance(value, type) and issubclass(value, item):
                found.variants.append(name)
            elif isinstance(value, property):
                found.properties.append(name)
            elif inspect.isroutine(getattr(item, name, None)):
                found.methods.append(name)
            else:
                found.attributes.append(name)
        for sorted_names in (found.methods, found.attributes, found.properties):
            sorted_names.sort()
        return found

    def names(self) -> Iterable[str]:
        return (
            *self.methods,
            *self.attributes,
            *self.properties,
            *self.members,
            *self.variants,
        )


def names_of(module: str) -> list[str]:
    """The names of the items of a public module."""
    return [*importlib.import_module(module).__all__, *_BESIDE_ALL.get(module, ())]


def _is_own_class(module: str, name: str, value: object) -> bool:
    """Whether the item is a class under its own name, not a constant or a type alias, that of one
    class included."""
    return isinstance(value, type) and (value.__module__, value.__qualname__) == (module, name)


def _exported(module: ModuleType) -> tuple[dict[str, type], list[str]]:
    """The classes of a module, and its constants and type aliases."""
    classes: dict[str, type] = {}
    data = []
    for name in names_of(module.__name__):
        value = getattr(module, name)
        if _is_own_class(module.__name__, name, value):
            classes[name] = value
        elif inspect.isroutine(value) or inspect.ismodule(value):
            raise ExtensionError(
                f"{module.__name__}.{name}: the reference has no page for a function or a module "
                "in `__all__` (`python_pages.py`)"
            )
        else:
            data.append(name)
    return classes, data


def _by_topic(module: str, classes: dict[str, type]) -> dict[str, list[str]]:
    """The classes of a module by topic; one topic without a title where the module has none."""
    errors = [
        name
        for name, item in classes.items()
        if issubclass(item, Exception) or name.endswith("Defect")
    ]
    if module not in TOPICS:
        return {"": list(classes)}
    topics = {title: list(names) for title, names in TOPICS[module].items()}
    if errors:
        # Their base first, then in the order of the alphabet.
        topics[ERRORS] = sorted(errors, key=lambda name: (name != "SymcrysError", name))
    placed = [name for names in topics.values() for name in names]
    wrong = {name for name in placed if placed.count(name) > 1} | set(placed) ^ set(classes)
    if wrong:
        raise ExtensionError(
            f"{module}: each class belongs to one topic (`TOPICS` in `python_pages.py`): "
            + ", ".join(sorted(wrong))
        )
    return topics


def _title(text: str, line: str = "=") -> str:
    return f"{text}\n{line * len(text)}\n"


def _table(names: Iterable[str], *, signatures: bool) -> str:
    """The table of autosummary of items of the current module, each name linked to its item."""
    options = "" if signatures else "   :nosignatures:\n"
    rows = "".join(f"   ~{name}\n" for name in names)
    return f".. autosummary::\n{options}\n{rows}"


def _menu(pages: Iterable[str]) -> str:
    """The entries of pages in the menu, not shown on the page itself."""
    return ".. toctree::\n   :hidden:\n\n" + "".join(f"   {page}\n" for page in pages)


def _module_page(name: str, module: ModuleType) -> str:
    classes, data = _exported(module)
    parts = [_title(MODULES[name]), f"Module ``{name}``\n", f".. automodule:: {name}\n"]
    for topic, names in _by_topic(name, classes).items():
        if names:
            parts.append(_title(topic or "Classes", "-"))
            parts.append(_table(names, signatures=False))
            parts.append(_menu(f"api/{name}.{n}" for n in names))
    if data:
        parts.append(_title("Constants and type aliases" if classes else "Constants", "-"))
        for member in data:
            # An alias of one class has no value to show: its text names the class.
            value = "   :no-value:\n" if isinstance(getattr(module, member), type) else ""
            parts.append(f".. autodata:: {name}.{member}\n{value}")
    return "\n".join(parts)


def _class_page(full: str, item: type) -> str:
    own = _Class.of(item)
    # The column lists the attributes and the variants.
    contents = own.attributes or own.properties or own.variants
    parts = [
        *([] if contents else [NO_CONTENTS]),
        _title(item.__name__),
        f".. currentmodule:: {item.__module__}\n",
        f".. {'autoexception' if issubclass(item, Exception) else 'autoclass'}:: {full}\n",
    ]
    if own.methods:
        parts.append(".. rubric:: Methods\n")
        parts.append(_table((f"{item.__name__}.{n}" for n in own.methods), signatures=True))
        # A method stands below its class, by its name alone.
        parts.append(_menu(f"{n} <{full}.{n}>" for n in own.methods))
    # Those of an error stand in its docstring (`exported_data.py`).
    if (own.attributes or own.properties) and not issubclass(item, Exception):
        parts.append(".. rubric:: Attributes\n")
        for name in sorted((*own.attributes, *own.properties)):
            kind = "autoproperty" if name in own.properties else "autoattribute"
            parts.append(f".. {kind}:: {full}.{name}\n")
    if own.members:
        parts.append(".. rubric:: Members\n")
        parts.append(".. container:: members\n")
        # The contents of the page do not list them; an enumeration has up to 122.
        parts += [
            f"   .. py:attribute:: {item.__name__}.{name}\n"
            f"      :value: {value!r}\n      :no-contents-entry:\n"
            for name, value in own.members.items()
        ]
    if own.variants:
        parts.append(".. rubric:: Variants\n")
        for name in own.variants:
            parts.append(f".. autoclass:: {full}.{name}\n   :members:\n   :undoc-members:\n")
    return "\n".join(parts)


def _method_page(full: str, item: type, name: str) -> str:
    title = _title(f"{item.__name__}.{name}")
    return f"{NO_CONTENTS}\n{title}\n.. automethod:: {full}.{name}\n"


def _check_modules() -> None:
    """`MODULES` are the package and its modules without a leading underscore."""
    package = importlib.import_module(PACKAGE)
    public = {PACKAGE} | {
        module.name
        for module in pkgutil.walk_packages(package.__path__, f"{PACKAGE}.")
        if not any(part.startswith("_") for part in module.name.split("."))
    }
    wrong = public ^ set(MODULES)
    if wrong:
        raise ExtensionError(
            "each public module of the package has its page (`MODULES` in `python_pages.py`): "
            + ", ".join(sorted(wrong))
        )


def write_pages(directory: Path, address: str) -> None:
    """Writes the pages of the reference into `directory`; `address` is that of the guide."""
    _check_modules()
    pages = {
        "index": INDEX.format(
            address=address,
            summary="".join(f"   {name}\n" for name in MODULES),
            pages="".join(f"   {name}\n" for name in MODULES),
        )
    }
    for name in MODULES:
        module = importlib.import_module(name)
        pages[name] = _module_page(name, module)
        for member, item in _exported(module)[0].items():
            full = f"{name}.{member}"
            pages[f"api/{full}"] = _class_page(full, item)
            for method in _Class.of(item).methods:
                pages[f"api/{full}.{method}"] = _method_page(full, item, method)
    (directory / "api").mkdir(parents=True, exist_ok=True)
    for page, text in pages.items():
        (directory / f"{page}.rst").write_text(text, encoding="utf-8")


def _documented(app: Sphinx, env: BuildEnvironment) -> None:
    """Every public item of the package, down to the names of its classes, is in the reference."""
    public: list[str] = []
    for name in MODULES:
        module = importlib.import_module(name)
        public += [name, *(f"{name}.{member}" for member in names_of(name))]
        for member, item in _exported(module)[0].items():
            public += [f"{name}.{member}.{n}" for n in _Class.of(item).names()]
    domain = env.domains.python_domain
    missing = sorted(set(public) - set(domain.objects) - set(domain.modules))
    if missing:
        raise ExtensionError("items missing in the reference:\n" + "\n".join(missing))


def _module_sections(
    app: Sphinx, what: str, name: str, obj: object, options: object, lines: list[str]
) -> None:
    """Shows the sections in the docstring of a module as numpydoc shows those of a class: left to
    itself it would make headings of them, beside the topics of the page."""
    if what == "module":
        read = get_doc_object(obj, "object", "\n".join(lines), builder=app.builder)
        lines[:] = str(read).split("\n")


def _title_breaks(
    app: Sphinx, page: str, template: str, context: dict[str, Any], doctree: object
) -> None:
    """Lets a long title ``Class.method`` break after the class."""
    if "body" in context:
        context["body"] = re.sub(r"(<h1>\w+\.)(?=\w)", r"\1<wbr>", context["body"], count=1)


def _write(app: Sphinx) -> None:
    write_pages(Path(app.srcdir), app.config.guide_address)


def setup(app: Sphinx) -> dict[str, object]:
    app.add_config_value("guide_address", "", "env", types=frozenset({str}))
    app.connect("builder-inited", _write)
    # Before numpydoc and what reads the names in its sections (`docstring_names.py`).
    app.connect("autodoc-process-docstring", _module_sections, priority=450)
    app.connect("html-page-context", _title_breaks)
    app.connect("env-check-consistency", _documented)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
