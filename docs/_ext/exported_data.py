"""The constants, the type aliases and the signatures of the Python package in its reference.

autodoc documents the classes and functions of a module, and its other values only where the
source of the module documents them with a comment. The constants of the package are read from its
native module and its type aliases are assigned in other modules or without such a comment, so
the directive ``autodata-exports <module>`` documents each other name of the module's ``__all__``
that is no class, routine or module, with its value or the type it stands for. Such a value has no
docstring of its own: the one of its type (that of ``int``, of ``numpy.ndarray``) is not shown as
its, and its text is that of its item in a list of the docstring of the module. An alias of one
class is a class to autodoc, which shows it as the alias of that class.

Three things of a signature are shown otherwise than autodoc reads them. An argument that need not
be given has ``...``, not the name ``Ellipsis`` of the value that the native module sees. A variant
nested in the class of an enumeration has its fields; that class makes no value itself and has no
signature. A class of ``enum`` takes the value of a member, not the ``*values`` with which `enum`
makes the members.
"""

from __future__ import annotations

import dataclasses
import enum
import importlib
import inspect
import re
import typing
from typing import TYPE_CHECKING, Any

from docutils import nodes
from docutils.statemachine import StringList
from sphinx.pycode import ModuleAnalyzer
from sphinx.util.docutils import SphinxDirective
from sphinx.util.inspect import signature as signature_of
from sphinx.util.inspect import stringify_signature

if TYPE_CHECKING:
    from sphinx.application import Sphinx


def _is_data(value: object) -> bool:
    return not (inspect.isclass(value) or inspect.isroutine(value) or inspect.ismodule(value))


class ExportedData(SphinxDirective):
    """``autodata-exports <module>``: the constants and type aliases of the module's ``__all__``
    that no comment of its source documents."""

    required_arguments = 1
    has_content = False

    def run(self) -> list[nodes.Node]:
        name = self.arguments[0]
        module = importlib.import_module(name)
        exported = getattr(module, "__all__", None)
        if exported is None:
            raise self.error(f"the module {name} has no __all__")
        commented = ModuleAnalyzer.for_module(name).find_attr_docs()
        lines = [
            f".. autodata:: {name}.{member}"
            for member in exported
            if _is_data(getattr(module, member)) and ("", member) not in commented
        ]
        container = nodes.container()
        self.state.nested_parse(
            StringList(lines, source=self.get_source_info()[0]),
            self.content_offset,
            container,
        )
        return container.children


def described(docstring: str, name: str) -> str | None:
    """The text on `name` in a list of `docstring`, that of the item ``- `name`: text``, its first
    letter in upper case; `None` where it has none."""
    item = re.search(rf"^- `{name}`: (.*(?:\n  .*)*)", inspect.cleandoc(docstring), re.MULTILINE)
    if item is None:
        return None
    text = " ".join(item[1].split())
    return text[0].upper() + text[1:]


def _docstring_of_data(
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
    if not any(lines):
        module, _, member = name.rpartition(".")
        text = described(importlib.import_module(module).__doc__ or "", member)
        lines.extend([text, ""] if text else [])


def _signature(
    app: Sphinx,
    what: str,
    name: str,
    obj: Any,
    options: Any,
    signature: str | None,
    return_annotation: str | None,
) -> tuple[str | None, str | None] | None:
    if signature is None:
        return None
    if what == "class" and signature == "(*args: object, **kwargs: object)":
        # The constructor that the classes of the enumerations with data share.
        if not dataclasses.is_dataclass(obj):
            return "", None
        fields = signature_of(vars(obj)["__init__"], bound_method=True)
        signature = stringify_signature(fields, show_return_annotation=False)
    elif what == "class" and issubclass(obj, enum.Enum):
        signature = "(value)"
    return signature.replace("=Ellipsis", "=..."), return_annotation


def setup(app: Sphinx) -> dict[str, object]:
    app.add_directive("autodata-exports", ExportedData)
    app.connect("autodoc-process-docstring", _docstring_of_data)
    app.connect("autodoc-process-signature", _signature)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
