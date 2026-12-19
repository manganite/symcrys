"""The base of the keys of the families (`crates/MAPPING.md`, rule K).

A key is an `enum.Enum` whose members are named as the variants of the crate and whose values are
the symbols that the crate writes; its members are written into the module of its family by
``scripts/members.py`` from ``crates/members.txt``. The class makes a key from its symbol and from
any other text that the crate reads as a key of its family, and ``str()`` writes its symbol.
"""

from __future__ import annotations

import enum

from symcrys import _native


class _Key(enum.Enum):
    """A key of a family: a member of the class of the family, made from its symbol."""

    @classmethod
    def _missing_(cls, value: object) -> _Key | None:
        # A text other than the symbol that the crate writes: the member whose value is the
        # symbol that the crate writes of the key it reads in the text. A symbol of the crate
        # that is no member's value (members older than the crate) names none.
        symbol = _native.read_key(cls.__name__, value)
        return None if symbol == value else cls(symbol)

    def __str__(self) -> str:
        return str(self.value)
