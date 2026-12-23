"""The 2 point groups of the line, ``1`` and ``m``, with their types of crystal form, the pedion and
the pinacoid. The line has one crystal system, one crystal family and one Bravais lattice, which
have no name.

Guide: <https://manganite.github.io/symcrys/point-groups.html>.

>>> from symcrys.line_point_groups import LinePointGroup
>>> LinePointGroup("-1")
<LinePointGroup.M: 'm'>
"""

from __future__ import annotations

from typing import Literal, TypeAlias, cast

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written
from symcrys._keys import _PlainPointGroupKey, _SymbolQueryKey
from symcrys._methods import _own_methods

__all__ = ["LineCrystalFormType", "LinePointGroup", "LinePointGroupSymbol"]

#: The symbols of the members of `LinePointGroup`, for the annotations of a caller.
LinePointGroupSymbol: TypeAlias = Literal["1"] | Literal["m"]


@_own_methods
class LinePointGroup(_PlainPointGroupKey, _SymbolQueryKey):
    """One of the 2 point groups of the line: ``1``, or ``m``, the reflection through the origin,
    which on a line is the inversion ``-1`` as well.

    Operations, positions and crystal forms are asked of its one setting (`standard_setting`).

    Made from its symbol, ``LinePointGroup("m")``; ``-1`` is read as ``m``. A member is named after
    the symbol, the digit as a word (``One``, ``M``); ``<`` orders ``1`` before ``m``.

    Raises `ParseError` for a text that is no symbol of a point group of the line and `TypeError`
    for a value that is no `str`.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.

    >>> LinePointGroup("1") is LinePointGroup.One
    True
    >>> str(LinePointGroup.M)
    'm'
    """

    _value_: LinePointGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    M = "m"


class LineCrystalFormType(_Written, _Read, _Ordered):
    """One of the 2 types of crystal form of the line: the pedion, one point, or the pinacoid, two.

    The faces of a crystal of the line are points. The types are named after those of space with one
    face and with two parallel ones, since they have no names of their own. Made from its name,
    ``LineCrystalFormType("pinacoid")``, in any case and with white space around it. ``<`` orders
    the pedion before the pinacoid.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/point-groups.html#edge-forms-and-the-forms-of-the-line>.

    >>> LineCrystalFormType("pinacoid")
    <LineCrystalFormType.Pinacoid: 'pinacoid'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Pedion = "pedion"
    Pinacoid = "pinacoid"

    def names(self) -> list[str]:
        """The names of the type, in lower case: one, ``pedion`` or ``pinacoid``.

        >>> LineCrystalFormType.Pedion.names()
        ['pedion']
        """
        return _native.line_crystal_form_type_names(self.name)

    def faces(self) -> int:
        """The number of faces, points of the line: 1 for the pedion, 2 for the pinacoid.

        >>> LineCrystalFormType.Pinacoid.faces()
        2
        """
        return _native.line_crystal_form_type_faces(self.name)

    def eigensymmetry(self) -> LinePointGroup:
        """The symmetry of a form of the type as a figure of its own: ``1`` for the pedion, ``m``
        for the pinacoid.

        >>> LineCrystalFormType.Pinacoid.eigensymmetry()
        <LinePointGroup.M: 'm'>
        """
        return cast("LinePointGroup", _native.line_crystal_form_type_eigensymmetry(self.name))
