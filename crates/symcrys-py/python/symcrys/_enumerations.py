"""The bases of the enumerations of the crate without data that are no keys.

Each is an `enum.Enum` whose members are named as the variants of the crate and whose values are
the texts the crate writes (``Display``) where it has a text form, else the names; its members are
written into the module of its class by ``scripts/members.py`` from ``crates/members.txt``. A
member crosses into the native module as its name. A class has, by its bases here, the protocols of
the traits its type has: ``str()`` of a text form (`_Written`), the class made from any text the
crate reads (`_Read`), the crate's order (`_Ordered`) and the crate's default member (`_Default`);
the others it has not.
"""

# The rules of these classes: `crates/MAPPING.md`, rules E and T.

from __future__ import annotations

import enum
from typing import TypeVar

from symcrys import _native

_D = TypeVar("_D", bound="_Default")


class _Written(enum.Enum):
    """An enumeration with a text form: ``str()`` writes the crate's text, the value of the
    member."""

    def __str__(self) -> str:
        return str(self.value)


class _Read(enum.Enum):
    """An enumeration with a text form that the crate reads: the class makes the member from any
    text the crate reads as one, as well as from its value."""

    @classmethod
    def _missing_(cls, value: object) -> _Read:
        # A text other than the one the crate writes: the member that the crate reads in it.
        member = cls[_native.read_member(cls.__name__, value)]
        assert isinstance(member, _Read)
        return member


class _Ordered(enum.Enum):
    """An enumeration with an order: ``<``, ``<=``, ``>`` and ``>=`` are the crate's order of the
    members of one class."""

    def _compare(self, other: object) -> int | None:
        """The crate's order of the member and `other`, -1, 0 or 1; `None` for a value of another
        class, which it does not order."""
        if type(other) is not type(self):
            return None
        assert isinstance(other, _Ordered)
        return _native.member_compare(type(self).__name__, self.name, other.name)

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


class _Default(enum.Enum):
    """An enumeration with a default member: `default` gives the one the crate takes where none is
    given."""

    @classmethod
    def default(cls: type[_D]) -> _D:
        """The standard member, the one taken where none is given.

        Returns
        -------
        UniqueAxis, CellChoice or the enumeration asked
            The member: unique axis b, cell choice 1, the setting ``abc``, the obverse setting, the
            cell R₁, or the conventional cell of the classes of cells.

        Examples
        --------
        The standard unique axis of a monoclinic cell and the standard cell of a cubic lattice:

        >>> from symcrys.lattices import CentredCubicCell, UniqueAxis
        >>> UniqueAxis.default()
        <UniqueAxis.B: 'b'>
        >>> CentredCubicCell.default()
        <CentredCubicCell.Conventional: 'conventional'>
        """
        return cls[_native.member_default(cls.__name__)]
