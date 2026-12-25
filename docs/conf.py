"""The page of the project (Sphinx): the start page, the guide in MyST Markdown with its examples in
Rust, Python and TypeScript (`_ext/examples.py`), and the conventions. The references of the three
languages lie beside it, each made by the tool of its language: rustdoc, a Sphinx project of its own
for Python (`python/conf.py`), and TypeDoc; the build of this page builds them (`_ext/references.py`).
How to build the site: `CONTRIBUTING.md`; the tools: `requirements.txt` and
`package.json`."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent / "_ext"))

from project_site import INVENTORIES, VERSION

project = "symcrys"
version = release = VERSION

extensions = [
    "myst_parser",
    "sphinx_design",
    "sphinx.ext.intersphinx",
    "examples",
    "references",
    "combining_marks",
    "icons",
]

source_suffix = {".md": "markdown"}
root_doc = "index"
# `process/` holds the rules of the work in the repository and the complete conventions, no pages of
# the site; `python/` is a project of its own.
exclude_patterns = [
    "_build",
    "process",
    "python",
    "node_modules",
    "examples",
]

# An anchor for each heading of a page down to the third level, made from its text as GitHub makes
# it, so that a link names a section of a page (`conventions.md#settings`) in the site as on GitHub;
# a link to an anchor that no heading has is a warning.
myst_heading_anchors = 3

# Every cross-reference resolves; `-W` on the command line makes a warning an error. An item of
# Python is found in the inventory of the reference of the package (`_ext/references.py`) or of
# Python itself.
nitpicky = True
intersphinx_mapping = {"python": INVENTORIES["python"]}

html_theme = "furo"
html_static_path = ["_static", "logo"]
html_logo = "logo/favicon.svg"
html_favicon = "logo/favicon.ico"
html_css_files = ["site.css"]
html_title = f"symcrys {release}"
