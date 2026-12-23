"""The sections of a docstring in the form of numpydoc (GUIDE.md §5, "Bindings"), read for the
tests of the package, whose environment does not hold numpydoc.
"""

from __future__ import annotations

import inspect
import re

#: The sections that a docstring of the package may have, in their order.
SECTIONS = ("Parameters", "Returns", "Raises", "See Also", "Notes", "Examples")

# A heading: a line of text over a line of dashes.
_HEADING = re.compile(r"^(\S.*)\n(-{3,})$", re.M)


def sections(item: object) -> list[tuple[str, str]]:
    """The sections of the docstring of `item`, each its name and its text, in the order in which
    they stand; the first, without a name, is the text before them."""
    doc = inspect.cleandoc(getattr(item, "__doc__", None) or "")
    found = [("", doc)]
    for heading in reversed(list(_HEADING.finditer(doc))):
        name, line = heading.groups()
        assert len(name) == len(line), f"the line under {name!r} is as long as the name"
        found.insert(1, (name, doc[heading.end() :].strip("\n")))
        doc = doc[: heading.start()].rstrip("\n")
        found[0] = ("", doc)
    return found


def entries(section: str) -> list[tuple[str, str]]:
    """The entries of a section that lists some (*Parameters*, *Returns*, *Raises*, *See Also*): the
    line that begins each and its description, the lines below it indented by four spaces."""
    found: list[tuple[str, str]] = []
    for line in section.splitlines():
        if line and not line.startswith(" "):
            found.append((line, ""))
        elif line:
            assert found, f"an entry begins at the margin: {line!r}"
            assert line.startswith("    "), f"a description is indented by four spaces: {line!r}"
            term, text = found[-1]
            found[-1] = (term, f"{text} {line.strip()}".strip())
    return found


def says_what_it_raises(item: object) -> bool:
    """Whether the docstring of `item` says what it raises, in its section or in a sentence."""
    return "Raises" in dict(sections(item)) or "Raises " in (item.__doc__ or "")
