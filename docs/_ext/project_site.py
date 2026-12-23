"""What the page of the project (``conf.py``) and the reference of the Python package
(``python/conf.py``) share: the address of the published site, the version, and the inventories of
the references of Python and NumPy.
"""

from __future__ import annotations

import tomllib
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1]

#: The address of the published site. A source that a tool takes only an absolute address from (an
#: entry of a ``toctree``, the options of TypeDoc, the bar above rustdoc, a doc comment) names a
#: page of the site by it; the build makes each such link relative (``references.py``).
ADDRESS = "https://manganite.github.io/symcrys/"

#: The one version of the crate and its packages (`[workspace.package]` of `Cargo.toml`).
VERSION: str = tomllib.loads((DOCS.parent / "Cargo.toml").read_text(encoding="utf-8"))[
    "workspace"
]["package"]["version"]

#: The inventories of the references of Python and NumPy, which annotations and pages name, kept in
#: `_inventories/` so that the site is built offline and the same each time: each of the newest
#: release when it was taken, Python 3.15 and NumPy 2.5. They are refreshed by downloading
#: `objects.inv` from the base URL of each into its file (`README.md`, "Development").
INVENTORIES = {
    "python": ("https://docs.python.org/3.15", str(DOCS / "_inventories" / "python.inv")),
    "numpy": ("https://numpy.org/doc/2.5", str(DOCS / "_inventories" / "numpy.inv")),
}
