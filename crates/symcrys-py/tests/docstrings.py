"""The sections of a docstring in the form of numpydoc (GUIDE.md §5, "Bindings"), read for the
tests of the package, whose environment does not hold numpydoc.
"""

from __future__ import annotations

import inspect
import re

#: The sections that a docstring of the package may have, in their order.
SECTIONS = ("Parameters", "Attributes", "Returns", "Raises", "See Also", "Notes", "Examples")

# A heading: a line of text over a line of dashes.
_HEADING = re.compile(r"^(\S.*)\n(-{3,})$", re.M)


def sections(item: object, name: str) -> list[tuple[str, str]]:
    """The sections of the docstring of `item`, called `name`, each its heading and its text, in the
    order in which they stand; the first, without a heading, is the text before them."""
    doc = inspect.cleandoc(getattr(item, "__doc__", None) or "")
    found = [("", doc)]
    for heading in reversed(list(_HEADING.finditer(doc))):
        title, line = heading.groups()
        assert len(title) == len(line), f"{name}: the line under {title!r} is as long as it"
        # numpydoc reads a heading after an empty line only.
        assert doc[: heading.start()].endswith("\n\n"), f"{name}: an empty line before {title!r}"
        found.insert(1, (title, doc[heading.end() :].strip("\n")))
        doc = doc[: heading.start()].rstrip("\n")
        found[0] = ("", doc)
    return found


def entries(section: str, name: str) -> list[tuple[str, str]]:
    """The entries of a section of the docstring of `name` that lists some (*Parameters*,
    *Attributes*, *Returns*, *Raises*, *See Also*): the line that begins each and its description,
    the lines below it indented by four spaces."""
    found: list[tuple[str, str]] = []
    for line in section.splitlines():
        if line and not line.startswith(" "):
            found.append((line, ""))
        elif line:
            assert found and line.startswith("    "), (
                f"{name}: an entry begins at the margin, its description after four spaces: {line!r}"
            )
            term, text = found[-1]
            found[-1] = (term, f"{text} {line.strip()}".strip())
    return found


def says_what_it_raises(item: object, name: str) -> bool:
    """Whether the docstring of `item` says what it raises, in its section or in a sentence."""
    return "Raises" in dict(sections(item, name)) or "Raises " in (item.__doc__ or "")
