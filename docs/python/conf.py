"""The reference of the Python package (Sphinx), the part ``python/`` of the documentation site.

Its pages are written from the package as installed when it is built (``_ext/python_pages.py``), and
the texts are the docstrings of the package, read by autodoc and numpydoc. The build of the page of
the project (``docs/conf.py``) builds it first and links its items (``_ext/references.py``)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1] / "_ext"))

from docstring_names import TYPES
from project_site import ADDRESS, INVENTORIES, VERSION

project = "symcrys"
version = release = VERSION

extensions = [
    "sphinx.ext.autodoc",
    "sphinx.ext.autosummary",
    "sphinx.ext.intersphinx",
    "numpydoc",
    "python_pages",
    "docstring_names",
    "exported_data",
    "combining_marks",
]

# Every cross-reference resolves; a warning is an error (`_ext/references.py`). The names of typing
# below appear in the annotations that the reference shows, and no inventory documents them as the
# role of their reference asks.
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

autodoc_typehints = "signature"
# An annotation of a class that the package documents at its root, where `Fraction` is not
# imported, read as the class it names.
autodoc_type_aliases = {"Fraction": "fractions.Fraction"}
# The pages name each item and its methods themselves.
autosummary_generate = False
numpydoc_show_class_members = False
# The types in the sections of a docstring link the classes they name, words between them do not.
numpydoc_xref_param_type = True
numpydoc_xref_aliases = TYPES
numpydoc_xref_ignore = "all"
# An item is shown under the name by which it is used, `Setting.orbit`; its module is on the page
# above it.
add_module_names = False
toc_object_entries_show_parents = "hide"
python_maximum_signature_line_length = 88

intersphinx_mapping = INVENTORIES
guide_address = ADDRESS

templates_path = [str(Path(__file__).parent / "_templates")]
html_theme = "pydata_sphinx_theme"
html_title = f"symcrys for Python {release}"
html_static_path = ["_static", "../_static"]
html_css_files = ["python.css"]
html_context = {"project_address": ADDRESS}
html_copy_source = False
html_sidebars = {"**": ["sidebar-tree"]}
html_theme_options = {
    "logo": {"text": "symcrys for Python"},
    # The way back is in the header, and on a narrow screen, where the header has no room for it,
    # above the text (`_static/python.css`).
    "article_header_start": ["project-links", "breadcrumbs"],
    "navbar_align": "content",
    "navbar_center": ["project-links"],
    "navbar_end": ["theme-switcher"],
    # A link shows its address in full: that of a file on GitHub names the file.
    "shorten_urls": False,
    "secondary_sidebar_items": ["page-toc"],
    "show_prev_next": False,
    "show_toc_level": 2,
}
