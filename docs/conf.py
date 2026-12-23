"""The documentation site (Sphinx): the guide in MyST Markdown with its examples in Rust, Python
and TypeScript (`_ext/examples.py`), the reference of the Python package by autodoc, and those of
the crate (rustdoc) and of the npm package (TypeDoc) beside them (`_ext/references.py`). How to
build it: `README.md`, "Development"; the tools: `requirements.txt` and `package.json`."""

import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent / "_ext"))

project = "symcrys"
# The one version of the crate and its packages (`[workspace.package]` of `Cargo.toml`).
release = tomllib.loads((Path(__file__).parents[1] / "Cargo.toml").read_text(encoding="utf-8"))[
    "workspace"
]["package"]["version"]
version = release

extensions = [
    "myst_parser",
    "sphinx_design",
    "sphinx.ext.autodoc",
    "sphinx.ext.intersphinx",
    "examples",
    "references",
    "exported_data",
    "combining_marks",
]

source_suffix = {".md": "markdown"}
root_doc = "index"
# `process/` holds the rules of the work in the repository, no page of the site.
exclude_patterns = [
    "_build",
    "process",
    "node_modules",
    "examples",
]

# An anchor for each heading of a page down to the third level, made from its text as GitHub makes
# it, so that a link names a section of a page (`conventions.md#settings`) in the site as on GitHub;
# a link to an anchor that no heading has is a warning.
myst_heading_anchors = 3

# Every cross-reference resolves; `-W` on the command line makes a warning an error. The names
# of typing below appear in the annotations that the Python reference shows, and no inventory
# documents them as the role of their reference asks.
nitpicky = True
nitpick_ignore = [
    # NumPy documents its scalar types of a fixed size as aliases, not as classes.
    ("py:class", "numpy.int64"),
    ("py:class", "numpy.float64"),
    # The type variable of the time reversal of `PointOp` and `AffineOp`, private to the package.
    ("py:obj", "symcrys._types._T"),
    # `fractions.Fraction` as the annotation of a field of a class that the package documents at
    # its root, where `Fraction` is not imported: autodoc shows it as written, without the
    # aliases below, which serve the signatures.
    ("py:class", "Fraction"),
]
nitpick_ignore_regex = [
    # The type variables for the class of the receiver (`self: _S`) in the methods that the keys and
    # the enumerations have alike, private to the package.
    ("py:class", r"(symcrys\._(keys|enumerations)\.)?_[A-Z]"),
]

# The reference of the Python package: every name of a module's `__all__`, in its order, the
# constants and type aliases included (`_ext/exported_data.py`).
autodoc_default_options = {"members": True, "undoc-members": True}
autodoc_member_order = "bysource"
autodoc_typehints = "signature"
# An annotation of a class that the package documents at its root, where `Fraction` is not
# imported, read as the class it names.
autodoc_type_aliases = {"Fraction": "fractions.Fraction"}

# The inventories of the references of Python and NumPy, which annotations name, kept in
# `_inventories/` so that the site is built offline and the same each time: each of the newest
# release when it was taken, Python 3.15 and NumPy 2.5. They are refreshed by downloading
# `objects.inv` from the base URL of each into its file (`README.md`, "Development").
intersphinx_mapping = {
    "python": ("https://docs.python.org/3.15", "_inventories/python.inv"),
    "numpy": ("https://numpy.org/doc/2.5", "_inventories/numpy.inv"),
}

html_theme = "furo"
html_static_path = ["_static"]
html_title = f"symcrys {release}"
