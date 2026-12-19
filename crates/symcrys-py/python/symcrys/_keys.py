"""The base of the keys of the families (`crates/MAPPING.md`, rule K).

A key is an `enum.Enum` whose members are named as the variants of the crate and whose values are
the symbols that the crate writes; its members are written into the module of its family by
``scripts/members.py`` from ``crates/members.txt``, in the order of ``ALL`` of the crate. The class
makes a key from its symbol and from any other text that the crate reads as a key of its family,
``str()`` writes its symbol, and ``<``, ``<=``, ``>`` and ``>=`` are the crate's order of the keys.
A key crosses into the native module as its position in ``ALL``, the position of the member in
its class (decision 23).
"""

from __future__ import annotations

import enum
from typing import TypeVar

from symcrys import _native

_K = TypeVar("_K", bound="_Key")


class _Key(enum.Enum):
    """A key of a family: a member of the class of the family, made from its symbol."""

    @classmethod
    def _missing_(cls, value: object) -> _Key:
        # A text other than the symbol that the crate writes: the member at the position of the
        # key that the crate reads in the text.
        return cls._at(_native.read_key(cls.__name__, value))

    @classmethod
    def _at(cls: type[_K], position: int) -> _K:
        """The member at the position `position` of ``ALL``, which the native module gives."""
        return cls.__members__[cls._member_names_[position]]

    def _position(self) -> int:
        """The position of the member in ``ALL``, as the native module takes it."""
        return type(self)._member_names_.index(self._name_)

    def _compare(self, other: object) -> int | None:
        """The crate's order of the key and `other`, -1, 0 or 1; `None` for a value of another
        class, which it does not order."""
        if type(other) is not type(self):
            return None
        assert isinstance(other, _Key)
        return _native.key_compare(type(self).__name__, self._position(), other._position())

    def __str__(self) -> str:
        return str(self.value)

    def __lt__(self, other: object) -> bool:
        order = self._compare(other)
        return NotImplemented if order is None else order < 0

    def __le__(self, other: object) -> bool:
        order = self._compare(other)
        return NotImplemented if order is None else order <= 0

    def __gt__(self, other: object) -> bool:
        order = self._compare(other)
        return NotImplemented if order is None else order > 0

    def __ge__(self, other: object) -> bool:
        order = self._compare(other)
        return NotImplemented if order is None else order >= 0
