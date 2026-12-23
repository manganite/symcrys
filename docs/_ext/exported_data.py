"""The constants, the type aliases, the attributes of the errors and the signatures of the Python
package in its reference.

A constant, a type alias and an attribute of an error have no docstring of their own. Their texts
are the entries of the section *Attributes* in the docstring of their module or class, of the type
aliases at the root of the package in that of the module that defines them (`_DESCRIBED_IN`); the
union of the symbols of a family has a comment ``#:`` instead, which autodoc reads. Each text is
shown at its item, and the section not a second time above them.

An error has no signature, since only the package makes one. In a method that several classes have
alike the type of the result is the class of the page, not the type variable of the package. Three
more things of a signature are shown otherwise than autodoc reads them. An argument that need not
be given has ``...``, as in the stubs, not the name ``Ellipsis`` of the value that the native module
sees; it stands for no value: a tolerance that is not given is `symcrys.EPSILON` where the call
compares numbers in floating point, and none where it does not, and there one that is given is
refused. A variant nested in the class of an enumeration has its fields; that class makes no value
itself and has no signature. A class of ``enum`` takes the value of a member, not the ``*values``
with which `enum` makes the members.
"""

from __future__ import annotations

import dataclasses
import enum
import importlib
import inspect
import re
import typing
from typing import TYPE_CHECKING, Any

from sphinx.errors import ExtensionError
from sphinx.util.inspect import signature as signature_of
from sphinx.util.inspect import stringify_signature

if TYPE_CHECKING:
    from sphinx.application import Sphinx


#: The module that describes the constants and type aliases of a public module, where it is not the
#: module itself.
_DESCRIBED_IN = {"symcrys": ("symcrys", "symcrys._types", "symcrys._arrays")}

# The section *Attributes* of a docstring, up to the next section, and an entry of it: the name with
# its type and the text below it.
_SECTION = re.compile(r"^Attributes\n-+\n(.*?)(?:\n\n(?=\S.*\n---)|\Z)", re.M | re.S)
_ENTRY = re.compile(r"^(\w+) : .+\n((?:(?:    .*)?(?:\n|\Z))+)", re.M)


def attributes(docstring: str | None) -> dict[str, list[str]]:
    """The names that the section *Attributes* of `docstring` describes, each with the lines of its
    text."""
    section = _SECTION.search(inspect.cleandoc(docstring or ""))
    if section is None:
        return {}
    return {
        entry[1]: inspect.cleandoc(entry[2]).split("\n") for entry in _ENTRY.finditer(section[1])
    }


def _describe(
    app: Sphinx, what: str, name: str, obj: Any, options: Any, lines: list[str]
) -> None:
    if what in ("module", "exception"):
        # What the section describes has its text on the same page, below.
        lines[:] = _SECTION.sub("", "\n".join(lines)).split("\n")
        return
    if what != "data":
        return
    parent, _, member = name.rpartition(".")
    sources = [importlib.import_module(m) for m in _DESCRIBED_IN.get(parent, (parent,))]
    texts = [described[member] for s in sources if member in (described := attributes(s.__doc__))]
    if texts:
        lines[:] = [*texts[0], ""]
    elif "\n".join(lines).strip() in ("", inspect.cleandoc(obj.__doc__ or "")):
        # No comment, or the docstring of its type.
        raise ExtensionError(f"{name} has no text, in a section *Attributes* or a comment `#:`")


def _attributes_of_an_error(
    app: Sphinx, what: str, name: str, obj: Any, options: Any, lines: list[str]
) -> None:
    """Shows the attributes of an error below its text, as autodoc shows those of another class."""
    if what != "exception":
        return
    types = inspect.get_annotations(obj)
    lines += ["", ".. rubric:: Attributes", ""]
    for attribute, text in attributes(obj.__doc__).items():
        kind = types[attribute].replace("Fraction", "fractions.Fraction")
        lines += [f".. py:attribute:: {obj.__name__}.{attribute}", f"   :type: {kind}", ""]
        lines += [*(f"   {line}" for line in text), ""]


# A type variable of a method that the keys or the enumerations have alike (`self: _S`), private to
# the package.
_RECEIVER = re.compile(r"\b(?:symcrys\._(?:keys|enumerations)\.)?_[A-Z]\b")


def _signature(
    app: Sphinx,
    what: str,
    name: str,
    obj: Any,
    options: Any,
    signature: str | None,
    return_annotation: str | None,
) -> tuple[str | None, str | None]:
    if what == "exception":
        # Raised by the package, not made by a caller.
        return "", None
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
    if what == "method" and return_annotation is not None:
        # The type variable of the receiver: the class whose method it is.
        return_annotation = _RECEIVER.sub(f"~{name.rpartition('.')[0]}", return_annotation)
    # Written `=Ellipsis`, with an annotation `= Ellipsis`.
    return re.sub(r"(= ?)Ellipsis\b", r"\1...", signature), return_annotation


def setup(app: Sphinx) -> dict[str, object]:
    # Before the handlers of numpydoc, which write a docstring anew in its form, and because the first
    # signature given counts.
    app.connect("autodoc-process-docstring", _describe, priority=400)
    # After numpydoc and before the names are linked (`docstring_names.py`).
    app.connect("autodoc-process-docstring", _attributes_of_an_error, priority=550)
    app.connect("autodoc-process-signature", _signature, priority=400)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
