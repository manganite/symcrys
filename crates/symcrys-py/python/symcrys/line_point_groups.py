"""The 2 point groups of the line, ``1`` and ``m``, with their types of crystal form, the pedion and
the pinacoid. The line has one crystal system, one crystal family and one Bravais lattice, which
have no name.

Notes
-----
Guide: <https://manganite.github.io/symcrys/point-groups.html>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-of-one-dimension>.

Examples
--------
The operations of the two groups. The second has the reflection x to −x:

>>> from symcrys.line_point_groups import LinePointGroup
>>> for group in LinePointGroup:
...     operations = group.standard_setting().operations()
...     print(group, [str(op) for op in operations])
1 ['x']
m ['x', '-x']
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written
from symcrys._keys import _PlainPointGroupKey, _SymbolQueryKey
from symcrys._methods import _own_methods

if TYPE_CHECKING:
    from symcrys._keys import _S
    from symcrys._native import Setting

__all__ = ["LineCrystalFormType", "LinePointGroup", "LinePointGroupSymbol"]

#: The symbols of the members of `LinePointGroup`, for the annotations of a caller.
LinePointGroupSymbol: TypeAlias = Literal["1"] | Literal["m"]


@_own_methods
class LinePointGroup(_PlainPointGroupKey, _SymbolQueryKey):
    """One of the 2 point groups of the line: ``1``, or ``m``, the reflection through the origin,
    which on a line is the inversion ``-1`` as well.

    Operations, positions and crystal forms are asked of its one setting (`standard_setting`).

    Parameters
    ----------
    value : str
        The symbol of the group, ``1`` or ``m``; ``-1`` is read as ``m``. A member of the class is
        given back as it is.

    Raises
    ------
    ParseError
        For a text that is no symbol of a point group of the line.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.line_groups.LineGroup : The groups of the line with translations.

    Notes
    -----
    A member is named after the symbol, the digit as a word (``One``, ``M``). ``<`` orders ``1``
    before ``m``.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-of-one-dimension>.

    Examples
    --------
    The group with the reflection, from its symbol and from that of the inversion:

    >>> from symcrys.line_point_groups import LinePointGroup
    >>> LinePointGroup("m")
    <LinePointGroup.M: 'm'>
    >>> LinePointGroup("-1")
    <LinePointGroup.M: 'm'>
    """

    _value_: LinePointGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    M = "m"

    def settings(self: _S) -> list[Setting[_S]]:
        """The settings of the group, the standard setting first, in the order of their numbers.

        A point group of the line has one.

        Returns
        -------
        list of Setting
            One setting, the standard setting.

        Examples
        --------
        The setting of the group ``m``:

        >>> from symcrys.line_point_groups import LinePointGroup
        >>> [str(setting) for setting in LinePointGroup("m").settings()]
        ['m']
        """
        return cast("list[Setting[_S]]", self._call("key_settings"))


class LineCrystalFormType(_Written, _Read, _Ordered):
    """One of the 2 types of crystal form of the line: the pedion, one point, or the pinacoid, two.

    The faces of a crystal of the line are points. The types are named after those of space with one
    face and with two parallel ones, since they have no names of their own.

    Parameters
    ----------
    value : str
        The name of the type, ``pedion`` or ``pinacoid``, in any case and with white space around
        it. A member of the class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is none of its names.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.crystal_classes.CrystalFormType : The types of crystal form of space.

    Notes
    -----
    ``<`` orders the pedion before the pinacoid.

    Guide: <https://manganite.github.io/symcrys/point-groups.html#edge-forms-and-the-forms-of-the-line>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-of-one-dimension>.

    Examples
    --------
    The type of the form of each point group of the line. The reflection of ``m`` makes two points
    from one:

    >>> from symcrys.line_point_groups import LinePointGroup
    >>> for group in LinePointGroup:
    ...     form = group.standard_setting().crystal_forms()[0]
    ...     print(group, repr(form.form_type()))
    1 <LineCrystalFormType.Pedion: 'pedion'>
    m <LineCrystalFormType.Pinacoid: 'pinacoid'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Pedion = "pedion"
    Pinacoid = "pinacoid"

    def names(self) -> list[str]:
        """The names of the type, in lower case: one, ``pedion`` or ``pinacoid``.

        Returns
        -------
        list of str
            One name, that which ``str()`` writes.

        Examples
        --------
        The name of the type with one point:

        >>> from symcrys.line_point_groups import LineCrystalFormType
        >>> LineCrystalFormType.Pedion.names()
        ['pedion']
        """
        return _native.line_crystal_form_type_names(self.name)

    def faces(self) -> int:
        """The number of faces, points of the line: 1 for the pedion, 2 for the pinacoid.

        Returns
        -------
        int
            The number.

        Examples
        --------
        The pinacoid is a point h and its opposite −h:

        >>> from symcrys.line_point_groups import LineCrystalFormType
        >>> LineCrystalFormType.Pinacoid.faces()
        2
        """
        return _native.line_crystal_form_type_faces(self.name)

    def eigensymmetry(self) -> LinePointGroup:
        """The symmetry of a form of the type as a figure of its own: ``1`` for the pedion, ``m``
        for the pinacoid.

        Returns
        -------
        LinePointGroup
            The point group of the figure.

        Examples
        --------
        Two points have a reflection, one point h beside the origin has none:

        >>> from symcrys.line_point_groups import LineCrystalFormType
        >>> for form_type in LineCrystalFormType:
        ...     print(form_type, form_type.eigensymmetry())
        pedion 1
        pinacoid m
        """
        return cast("LinePointGroup", _native.line_crystal_form_type_eigensymmetry(self.name))
