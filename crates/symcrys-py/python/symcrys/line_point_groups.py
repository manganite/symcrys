"""The 2 point groups of one dimension, ``1`` and ``m`` ≡ ``-1`` (ITA 2016 § 2.1.3.16, p. 172).

The crate's module ``line_point_groups``: <https://docs.rs/symcrys/latest/symcrys/line_point_groups/index.html>.

>>> from symcrys.line_point_groups import LinePointGroup
>>> LinePointGroup("-1")
<LinePointGroup.M: 'm'>
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written
from symcrys._keys import _PlainPointGroupKey

if TYPE_CHECKING:
    from symcrys._native import Setting

__all__ = ["LineCrystalFormType", "LinePointGroup", "LinePointGroupSymbol"]

LinePointGroupSymbol: TypeAlias = Literal["1"] | Literal["m"]


class LinePointGroup(_PlainPointGroupKey):
    """A one-dimensional point group: ``1`` or ``m`` ≡ ``-1`` (ITA 2016 § 2.1.3.16, p. 172), in
    that order. A member is named after the symbol of the group, and its value is that symbol;
    the class makes the member from any text that the crate reads as such a group, and ``str()``
    writes its symbol.

    The crate's ``LinePointGroup``: <https://docs.rs/symcrys/latest/symcrys/line_point_groups/enum.LinePointGroup.html>.

    >>> LinePointGroup("1") is LinePointGroup.One
    True
    >>> str(LinePointGroup.M)
    'm'
    """

    _value_: LinePointGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    M = "m"

    def setting_with(self, *, symbol: str | None = None) -> Setting[LinePointGroup]:
        """The setting that the symbol `symbol` names (the key, the short or the full symbol of a
        setting), the default setting where it is not given.

        Raises `ParseError` for a symbol of no setting of the group and `TypeError` for a symbol
        that is no `str`.

        >>> LinePointGroup.M.setting_with(symbol="-1").is_default()
        True
        """
        return cast(
            "Setting[LinePointGroup]",
            _native.key_setting_with(type(self).__name__, self._position(), symbol),
        )


class LineCrystalFormType(_Written, _Read, _Ordered):
    """A type of crystal form of the line: one face or two, as ITA defines the pedion
    (monohedron) and the pinacoid (parallelohedron) by the number of their faces and their
    parallelism (ITA 2016 Table 3.2.1.3, pp. 724–726). Its value is its name.

    The crate's ``LineCrystalFormType``: <https://docs.rs/symcrys/latest/symcrys/line_point_groups/enum.LineCrystalFormType.html>.

    >>> LineCrystalFormType("pinacoid")
    <LineCrystalFormType.Pinacoid: 'pinacoid'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Pedion = "pedion"
    Pinacoid = "pinacoid"

    def names(self) -> list[str]:
        """The names, in lower case.

        >>> LineCrystalFormType.Pedion.names()
        ['pedion']
        """
        return _native.line_crystal_form_type_names(self.name)

    def faces(self) -> int:
        """The number of faces.

        >>> LineCrystalFormType.Pinacoid.faces()
        2
        """
        return _native.line_crystal_form_type_faces(self.name)

    def eigensymmetry(self) -> LinePointGroup:
        """The eigensymmetry, the point group of the form as a figure of its own, which with the
        number of faces defines the type.

        >>> LineCrystalFormType.Pinacoid.eigensymmetry()
        <LinePointGroup.M: 'm'>
        """
        return cast("LinePointGroup", _native.line_crystal_form_type_eigensymmetry(self.name))
