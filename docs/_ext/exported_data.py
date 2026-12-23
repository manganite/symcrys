"""The constants, the type aliases and the signatures of the Python package in its reference.

The constants of the package are read from its native module and its type aliases are assigned in
other modules, most without a comment that autodoc would read: such a value has no docstring of its
own. The one of its type (that of ``int``, of ``numpy.ndarray``) is not shown as its, and its text
is that of its item in a list of the docstring of the module. An alias of one class is a class to
autodoc, which shows it as the alias of that class.

Four things of a signature are shown otherwise than autodoc reads them. An argument that need not
be given has ``...``, not the name ``Ellipsis`` of the value that the native module sees, and a
tolerance the value of its default. A variant nested in the class of an enumeration has its fields;
that class makes no value itself and has no signature. A class of ``enum`` takes the value of a
member, not the ``*values`` with which `enum` makes the members.
"""

from __future__ import annotations

import dataclasses
import enum
import importlib
import inspect
import re
import typing
from typing import TYPE_CHECKING, Any

import symcrys
from sphinx.util.inspect import signature as signature_of
from sphinx.util.inspect import stringify_signature

if TYPE_CHECKING:
    from sphinx.application import Sphinx


# The keyword `tolerance` left at its default, `symcrys.EPSILON`, with or without its annotation.
_DEFAULT_TOLERANCE = re.compile(r"(\btolerance(?:: [^=]*)?= ?)(?:Ellipsis\b|\.\.\.)")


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
) -> tuple[str | None, str | None]:
    if signature is None:
        # No signature, and no other handler makes one of the docstring: numpydoc reads for an alias
        # of `numpy.ndarray` that of the array.
        return None, None
    if what == "class" and signature == "(*args: object, **kwargs: object)":
        # The constructor that the classes of the enumerations with data share.
        if not dataclasses.is_dataclass(obj):
            return "", None
        fields = signature_of(vars(obj)["__init__"], bound_method=True)
        signature = stringify_signature(fields, show_return_annotation=False)
    elif what == "class" and issubclass(obj, enum.Enum):
        signature = "(value)"
    # The default is written `=Ellipsis`, with an annotation `= Ellipsis`.
    signature = _DEFAULT_TOLERANCE.sub(rf"\g<1>{symcrys.EPSILON!r}", signature)
    return re.sub(r"(= ?)Ellipsis\b", r"\1...", signature), return_annotation


def setup(app: Sphinx) -> dict[str, object]:
    # Before the handlers of numpydoc, which write a docstring anew in its form, and because the first
    # signature given counts.
    app.connect("autodoc-process-docstring", _docstring_of_data, priority=400)
    app.connect("autodoc-process-signature", _signature, priority=400)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
