"""The constants and type aliases of the Python package in its reference.

autodoc documents the classes and functions of a module, and its other values only where the
source of the module documents them with a comment. The constants of the package are read from its
native module and its type aliases are assigned in other modules or without such a comment, so
the directive ``autodata-exports <module>`` documents each name of the module's ``__all__`` that is
no class, routine or module, with its value or the type it stands for. Such a value has no
docstring of its own: the one of its type (that of ``int``, of ``numpy.ndarray``) is not shown as
its.
"""

from __future__ import annotations

import importlib
import inspect
import typing
from typing import TYPE_CHECKING, Any

from docutils import nodes
from docutils.statemachine import StringList
from sphinx.util.docutils import SphinxDirective

if TYPE_CHECKING:
    from sphinx.application import Sphinx


def _is_data(value: object) -> bool:
    return not (inspect.isclass(value) or inspect.isroutine(value) or inspect.ismodule(value))


class ExportedData(SphinxDirective):
    """``autodata-exports <module>``: the constants and type aliases of the module's ``__all__``."""

    required_arguments = 1
    has_content = False

    def run(self) -> list[nodes.Node]:
        name = self.arguments[0]
        module = importlib.import_module(name)
        exported = getattr(module, "__all__", None)
        if exported is None:
            raise self.error(f"the module {name} has no __all__")
        lines = [
            f".. autodata:: {name}.{member}"
            for member in exported
            if _is_data(getattr(module, member))
        ]
        container = nodes.container()
        self.state.nested_parse(
            StringList(lines, source=self.get_source_info()[0]),
            self.content_offset,
            container,
        )
        return container.children


def _without_borrowed_docstring(
    app: Sphinx, what: str, name: str, obj: Any, options: Any, lines: list[str]
) -> None:
    if what != "data":
        return
    borrowed = {
        inspect.cleandoc(doc)
        for source in (type(obj), typing.get_origin(obj))
        if (doc := getattr(source, "__doc__", None))
    }
    if "\n".join(lines).strip() in borrowed:
        lines.clear()


def setup(app: Sphinx) -> dict[str, object]:
    app.add_directive("autodata-exports", ExportedData)
    app.connect("autodoc-process-docstring", _without_borrowed_docstring)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
