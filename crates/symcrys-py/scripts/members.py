"""Writes the members of the keys and enumerations of the crate into the modules of the package.

From ``crates/members.txt``, which the crate's test ``tests/api_mapping_audit.rs`` writes from the
crate and holds equal to it (``crates/MAPPING.md``, rules K and E; ``GUIDE.md`` §5, "Bindings",
"Keys"), it writes, in each module of ``python/symcrys`` that declares them:

- the members of a class ``X`` of a key or an enumeration ``X``: the lines after the line
  ``# The members, written by scripts/members.py from crates/members.txt.`` in the body of the
  class, up to the first blank line, one ``Name = "value"`` per member in the order of the crate;
- the union of the symbols of a key ``X``, ``XSymbol: TypeAlias = Literal["a"] | Literal["b"]``.

A member is named as its variant, except that a variant that begins with ``_`` because its symbol
begins with a digit writes that digit as an English word and keeps the rest of its name
(``python_name``). ``python scripts/members.py`` writes the modules; ``--check`` writes nothing
and fails where a module differs from what it would write. The coverage test of the package holds
the members and the unions to ``members.txt`` as well.
"""

from __future__ import annotations

import re
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
MEMBERS = HERE.parents[1] / "members.txt"
PACKAGE = HERE.parent / "python" / "symcrys"
# The width of a line of the sources.
WIDTH = 100
# The line in the body of a class after which its members are written.
MARKER = "    # The members, written by scripts/members.py from crates/members.txt.\n"
# The lines of the members after the marker, as the script writes them.
MEMBER_LINES = re.compile(r'(?:    \w+ = "(?:[^"\\\n]|\\.)*"\n)*')
# The digits, as the first word of the name of a member whose variant begins with one.
DIGITS = ("Zero", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine")


def python_name(variant: str) -> str:
    """The name in Python of the member whose variant in the crate is `variant`: the variant's
    own, but where it begins with ``_`` and a digit, the digit written as an English word in
    its place (``_321P`` is ``Three21P``), as Python reads a name that begins with ``_`` as
    private."""
    if not variant.startswith("_"):
        return variant
    if len(variant) < 2 or not variant[1].isdigit():
        raise ValueError(f"a variant that begins with _ but not with a digit after it: {variant}")
    return DIGITS[int(variant[1])] + variant[2:]


def read_members() -> dict[str, list[tuple[str, str]]]:
    """The names in Python and the values of the members of each type of ``members.txt``, by the
    last segment of its path, in the order of the file."""
    types: dict[str, list[tuple[str, str]]] = defaultdict(list)
    for line in MEMBERS.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        path, variant, value = line.split("\t")
        types[path.rsplit("::", 1)[-1]].append((python_name(variant), value))
    for name, members in types.items():
        names = [n for n, _ in members]
        if len(set(names)) != len(names):
            raise ValueError(f"two members of {name} have one name in Python: {names}")
    return dict(types)


def literal(value: str) -> str:
    """A string as a literal of Python in double quotes."""
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def union(alias: str, values: list[str]) -> str:
    """The declaration of the union of the symbols `values`,
    ``alias: TypeAlias = Literal["a"] | Literal["b"]``: a union of one `Literal` per symbol,
    which is a union at run time as well, as ``stubtest`` asks of a union of the stubs. One line
    where it fits, else as many literals on each line as fit, in parentheses."""
    head = f"{alias}: TypeAlias = "
    items = [f"Literal[{literal(v)}]" for v in values]
    one_line = head + " | ".join(items) + "\n"
    if len(one_line) <= WIDTH + 1:
        return one_line
    lines: list[str] = []
    for i, item in enumerate(items):
        item = item if i == 0 else "| " + item
        if lines and len(lines[-1]) + 1 + len(item) <= WIDTH:
            lines[-1] += " " + item
        else:
            lines.append("    " + item)
    return head + "(\n" + "\n".join(lines) + "\n)\n"


def written(source: str, types: dict[str, list[tuple[str, str]]]) -> str:
    """The module `source` with the members and unions of `types` written where it declares
    them."""
    # The members of each class of a type, after the marker.
    for name, members in types.items():
        head = re.search(rf"^class {name}\(.*\):\n", source, re.M)
        if head is None:
            continue
        start = source.find(MARKER, head.end())
        if start < 0 or re.search(r"^class ", source[head.end() : start], re.M):
            raise ValueError(f"the class {name} has no line {MARKER.strip()!r}")
        start += len(MARKER)
        lines = MEMBER_LINES.match(source, start)
        assert lines is not None, "a repetition matches the empty string"
        end = lines.end()
        block = "".join(f"    {n} = {literal(v)}\n" for n, v in members)
        source = source[:start] + block + source[end:]
    # The unions of the symbols of the keys.
    for name, members in types.items():
        alias = f"{name}Symbol"
        # The declaration, up to the blank line that follows it.
        found = re.search(rf"^{alias}: TypeAlias = ", source, re.M)
        if found is not None:
            end = source.find("\n\n", found.end())
            if end < 0:
                raise ValueError(f"the declaration of {alias} is followed by no blank line")
            declaration = union(alias, [v for _, v in members])
            source = source[: found.start()] + declaration + source[end + 1 :]
    return source


def main() -> int:
    check = "--check" in sys.argv[1:]
    types = read_members()
    stale = []
    for module in sorted(PACKAGE.glob("*.py")):
        source = module.read_text(encoding="utf-8")
        new = written(source, types)
        if new != source:
            stale.append(module.name)
            if not check:
                module.write_text(new, encoding="utf-8")
    if check and stale:
        print(
            f"the members of these modules are not those of crates/members.txt: {stale}; "
            "write them with `python scripts/members.py`",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
