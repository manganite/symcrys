"""The names in the docstrings of the Python package, linked in its reference.

A docstring writes a name of Python in single backticks and anything else in double ones (GUIDE.md
§5, "Bindings"), so that ``help()`` reads well. This extension reads each such name as the
docstring means it: an argument of the method is set in italics; an item of the package is a link,
by its full name or by the shortest that the class and the package make plain (``operations`` or
``SiteSymmetry.operations``, ``CrystalClass.settings``); a name of Python itself (``int``,
``Fraction``) is code. A class or a dotted name that is none of these is a warning, and so an error
of the build; a word alone in lower case may be an argument or an attribute of what the text speaks
of, and is code. The types in the sections of numpydoc link the classes of the package alike
(`TYPES`), and the lines ``Guide: <…>.`` and ``Conventions: <…>.`` link their places by the headings
there.
"""

from __future__ import annotations

import builtins
import importlib
import inspect
import re
from typing import TYPE_CHECKING

from sphinx.util import logging

from project_site import ADDRESS, DOCS
from python_pages import MODULES, names_of

if TYPE_CHECKING:
    from sphinx.application import Sphinx

_logger = logging.getLogger(__name__)

#: The full name of each item of a public module, by its name.
_EXPORTED = {item: f"{module}.{item}" for module in MODULES for item in names_of(module)}

#: The types that the sections *Parameters*, *Returns* and *Raises* link besides those that numpydoc
#: knows (`numpydoc_xref_aliases`).
TYPES = {
    **{
        name: f":exc:`python:{name}`"
        for name, value in vars(builtins).items()
        if isinstance(value, type) and issubclass(value, Exception)
    },
    **_EXPORTED,
    "Fraction": "fractions.Fraction",
}

_OF_PYTHON = {*vars(builtins), "Fraction", "fractions.Fraction"}

# What is passed over (a line of an example, a literal, a role with its text), or a name in single
# backticks.
_NAME = re.compile(
    r"^[^\S\n]*(?:>>>|\.\.\.) [^\n]*$|``.+?``|:[\w:]+:`[^`]*`|(?<!`)`([A-Za-z_][\w.]*)`(?![`_])",
    re.M | re.S,
)


# A line of a docstring that links the guide or the conventions.
_PLACE = re.compile(
    rf"^(Guide|Conventions): <({re.escape(ADDRESS)}(?:([\w-]+)\.html(?:#([\w-]+))?)?)>\.$", re.M
)


# Lines that link several sections of the conventions, one below the other.
_PLACES = re.compile(r"^Conventions: .+\.$(?:\nConventions: .+\.$)+", re.M)


def _in_one_line(found: re.Match[str]) -> str:
    places = [line.removeprefix("Conventions: ")[:-1] for line in found[0].split("\n")]
    return f"Conventions: {', '.join(places)}."


def _titled_link(found: re.Match[str]) -> str:
    """The link to a place, named by its page and its section, of the conventions by its section."""
    begins, address, page, section = found.groups()
    source = (DOCS / f"{page or 'index'}.md").read_text(encoding="utf-8")
    title, *headings = re.findall(r"^#{1,3} (.+)$", source, re.M)
    if section is not None:
        # The anchor that the site makes of a heading (`myst_heading_anchors` of `conf.py`).
        anchors = {re.sub(r"[^\w\- ]", "", h.lower()).replace(" ", "-"): h for h in headings}
        quoted = f'"{anchors[section]}"'
        title = quoted if begins == title else f"{title}, {quoted}"
    elif page is None or begins == title:
        # The guide or the conventions as a whole.
        return f"`{begins} <{address}>`__."
    return f"{begins}: `{title} <{address}>`__."


def _parameters(item: object) -> set[str]:
    try:
        return set(inspect.signature(item).parameters)  # type: ignore[arg-type]
    except (TypeError, ValueError):
        return set()


def _is_item(full: str) -> bool:
    """Whether `full` names a public module, an item that one exports, or a member of such a
    class."""
    if full in MODULES:
        return True
    for module in MODULES:
        item, _, member = full.removeprefix(f"{module}.").partition(".")
        if full.startswith(f"{module}.") and _EXPORTED.get(item) == f"{module}.{item}":
            value = getattr(importlib.import_module(module), item)
            return (
                not member
                or inspect.getattr_static(value, member, None) is not None
                # An attribute of an error.
                or member in getattr(value, "_fields", ())
            )
    return False


def _full_name(name: str, documented: str) -> str | None:
    """The full name of the item that `name` means in the docstring of `documented`."""
    head, dot, member = name.partition(".")
    scopes = []
    # A member of the class, in the docstring of the class or of one of its members.
    for scope in (documented, documented.rpartition(".")[0]):
        if scope not in MODULES:
            scopes.append(f"{scope}.{name}")
    if head in _EXPORTED:
        scopes.append(f"{_EXPORTED[head]}{dot}{member}")
    return next((full for full in (*scopes, name) if _is_item(full)), None)


def _link_names(
    app: Sphinx, what: str, name: str, item: object, options: object, lines: list[str]
) -> None:
    # Only the package makes an error: its text speaks of the attributes.
    arguments = _parameters(item) if what != "exception" else set()

    def marked(found: re.Match[str]) -> str:
        written = found[1]
        if written is None:
            return found[0]
        if written in arguments:
            return f"*{written}*"
        full = _full_name(written, name)
        if full == name:
            return f"``{written}``"
        if full is not None:
            return f":py:obj:`{written} <{full}>`"
        if not (written.islower() and "." not in written) and written not in _OF_PYTHON:
            _logger.warning("the docstring of %s names `%s`, which is no item", name, written)
        return f"``{written}``"

    text = _PLACE.sub(_titled_link, _NAME.sub(marked, "\n".join(lines)))
    lines[:] = _PLACES.sub(_in_one_line, text).split("\n")


def setup(app: Sphinx) -> dict[str, object]:
    # After numpydoc, which reads the sections in the same event.
    app.connect("autodoc-process-docstring", _link_names, priority=600)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
