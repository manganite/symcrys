"""The base of the keys of the families.

A key is an `enum.Enum` whose members are named as the variants of the crate and whose values are
the symbols that the crate writes; its members are written into the module of its family by
``scripts/members.py`` from ``crates/members.txt``, in the order of ``ALL`` of the crate. The class
makes a key from its symbol and from any other text that the crate reads as a key of its family,
``str()`` writes its symbol, and ``<``, ``<=``, ``>`` and ``>=`` are the crate's order of the keys.
A key crosses into the native module as its position in ``ALL``, the position of the member in its
class; the methods of a key are those of the crate, which the native module answers for the key at
that position.
"""

# The rule of the keys: `crates/MAPPING.md`, rule K and decision 23.

from __future__ import annotations

import enum
from typing import TYPE_CHECKING, TypeVar, cast

from symcrys import _native
from symcrys._methods import _OwnMethods

if TYPE_CHECKING:
    from symcrys._native import Setting
    from symcrys.lattices import AxialSystem, UniqueAxis

_K = TypeVar("_K", bound="_Key")
_S = TypeVar("_S", bound="_KeyWithSettings")
_P = TypeVar("_P", bound="_PlainPointGroupKey")
_A = TypeVar("_A", bound="_AffineGroupKey")
_Q = TypeVar("_Q", bound="_SymbolQueryKey")
_X = TypeVar("_X", bound="_AxesQueryKey")


class _Key(_OwnMethods, enum.Enum):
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

    def ordinal(self) -> int:
        """The 0-based position of the key in the order of its family, that of its class.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.MBar3M.ordinal()
        31
        """
        return _native.key_ordinal(type(self).__name__, self._position())

    def symbol(self) -> str:
        """The short Hermann–Mauguin symbol of the group, the text that ``str()`` writes.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.MBar3M.symbol()
        'm-3m'
        """
        return _native.key_symbol(type(self).__name__, self._position())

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


class _KeyWithSettings(_Key):
    """A key of a family with settings (the point groups of every family and the groups with
    translations): the methods that they have alike."""

    def _call(self, function: str) -> object:
        """The native function `function` of the key, as the crate answers it."""
        answer: object = getattr(_native, function)(type(self).__name__, self._position())
        return answer

    def settings(self: _S) -> list[Setting[_S]]:
        """The settings of the group, in their order, setting 1 the ITC standard setting.

        - Of a crystal class those ITA 2016 Table 3.2.3.2 prints, then those it does not print
          (``2mm``, ``m2m``, unique axis a), the printed ones in the bases ``cab`` and ``bca`` of
          Table 1.5.4.4 (pp. 97–98).
        - Of a white or a grey group those of its crystal class.
        - Of a black-and-white group: unique axis b, c and a for a monoclinic group; for an
          orthorhombic one the distinct images of the standard setting under the six orientations of
          ITA 2016 Table 1.5.4.4 (p. 98), in its column order (six for ``2'm'm``, whose class
          ``mm2`` has three); for a tetragonal one the standard setting and the standard setting
          turned by 45° about c, for a trigonal or hexagonal one by 30°, where the two differ; and
          for a trigonal one, last, the standard setting in rhombohedral axes; one for the others
          (``-1'`` and the cubic ones).
        - Of a plane point group one per symmorphic plane group with a primitive lattice whose
          linear parts are the group, then for ``m`` that of the frieze groups with the
          reflection x, −y: two for ``3m`` (``3m1``, the standard setting, and ``31m``, the two
          orientations ITA 2016 Chapter 3.2, p. 721, prints) and for ``m`` (``m``, the standard
          setting, and ``11m``, ITC Vol. E, 2nd ed. (2010), pp. 35–36), one for the others.
        - Of a point group of the line and of a line group one; of a plane group one, the
          setting ITA prints; of a frieze group one, the setting (ab) that ITC Vol. E prints.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> [str(s) for s in CrystalClass.Bar3M.settings()]
        ['-3 2/m 1', '-3 1 2/m', '-3 2/m']
        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> [str(s) for s in MagneticPointGroup("2'm'm").settings()]
        ["2' m' m", "m' 2' m", "m 2' m'", "m m' 2'", "m' m 2'", "2' m m'"]
        """
        return cast("list[Setting[_S]]", self._call("key_settings"))

    def standard_setting(self: _S) -> Setting[_S]:
        """The ITC standard setting, setting 1.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.Mm2.standard_setting().full_symbol()
        'm m 2'
        """
        return cast("Setting[_S]", self._call("key_standard_setting"))

    def setting(self: _S, number: int) -> Setting[_S]:
        """The setting numbered `number`, counted from 1.

        Raises `UnknownSettingError` for a number of no setting of the group, `ValueError` for a
        negative number and `TypeError` for a number that is no integer.

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> str(PlanePointGroup.ThreeM.setting(2))
        '3 1 m'
        """
        return cast(
            "Setting[_S]",
            _native.key_setting(type(self).__name__, self._position(), number),
        )


class _SymbolQueryKey(_KeyWithSettings):
    """A key of a family whose query of a setting has the symbol as its only criterion (the plane
    point groups, the point groups of the line and the groups with translations): its
    `setting_with`."""

    def setting_with(self: _Q, *, symbol: str | None = None) -> Setting[_Q]:
        """The setting that the symbol `symbol` names (the key, the short or the full symbol of a
        setting), the standard setting where several do or where it is not given.

        Raises `ParseError` for a symbol of no setting of the group and `TypeError` for a symbol
        that is no `str`.

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> PlanePointGroup.ThreeM.setting_with(symbol="31m").number()
        2
        >>> from symcrys.plane_groups import PlaneGroup
        >>> PlaneGroup.Pm.setting_with(symbol="p 1 m 1").is_standard()
        True
        """
        return cast(
            "Setting[_Q]",
            _native.key_setting_with(type(self).__name__, self._position(), symbol),
        )


class _AxesQueryKey(_KeyWithSettings):
    """A key of a family whose query of a setting has the symbol, the axes and the unique axis as
    its criteria (the crystal classes and the magnetic point groups): its `setting_with`."""

    def setting_with(
        self: _X,
        *,
        symbol: str | None = None,
        axes: AxialSystem | None = None,
        unique_axis: UniqueAxis | None = None,
    ) -> Setting[_X]:
        """The setting that the criteria given select, each optional: the settings `symbol` names
        (the key, the short or the full symbol of a setting, without a qualifier), and the `axes`
        of a trigonal or hexagonal group or the `unique_axis` of a monoclinic one (ITA 2016 Table
        3.2.3.2, pp. 745–769); of the settings that meet them the only one, or the standard setting
        where several do. Without criteria, the standard setting.

        Raises `InvalidInputError` for a criterion that does not apply to the group or that no
        setting meets, `ParseError` for a symbol of no setting of the group, or of none that meets
        the other criteria, and `TypeError` for a criterion of another type.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> from symcrys.lattices import AxialSystem, UniqueAxis
        >>> str(CrystalClass.Bar3M.setting_with(axes=AxialSystem.Rhombohedral))
        '-3 2/m'
        >>> CrystalClass.TwoOverM.setting_with(unique_axis=UniqueAxis.C).full_symbol()
        '1 1 2/m'
        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> MagneticPointGroup("6m'm'").setting_with(axes=AxialSystem.Hexagonal).is_standard()
        True
        """
        return cast(
            "Setting[_X]",
            _native.key_setting_with(
                type(self).__name__, self._position(), symbol, axes, unique_axis
            ),
        )


class _AffineGroupKey(_SymbolQueryKey):
    """A key of a family of groups with translations (the plane, frieze and line groups): the
    methods that the three have alike."""

    def number(self) -> int:
        """The number of the group in the tables of its family: of a plane group in ITA (1 to
        17), of a frieze group in ITC Vol. E (1 to 7), of a line group that of its family in
        D. B. Litvin, *Magnetic Space Groups* (2007), Table 3-1D (1 or 2).

        >>> from symcrys.plane_groups import PlaneGroup
        >>> PlaneGroup.P6mm.number()
        17
        """
        return _native.key_number(type(self).__name__, self._position())

    def patterson_symmetry(self: _A) -> _A:
        """The Patterson symmetry: the symmorphic group of the family whose point group is the
        Laue class of the group, with its lattice: of a plane group and of a line group as ITA
        2016 § 2.1.3.5 (p. 152) defines it (``p2mm`` for ``p2mg``, ``c2mm`` for ``cm``, ``pm``
        for both line groups); of a frieze group as ITC Vol. E § 1.2.5 and Table 1.2.5.1(c)
        (p. 8) give it, ``p211`` for the oblique groups and ``p2mm`` for the rectangular ones.

        >>> from symcrys.plane_groups import PlaneGroup
        >>> PlaneGroup.P4gm.patterson_symmetry()
        <PlaneGroup.P4mm: 'p4mm'>
        """
        return cast("_A", self._call("key_patterson_symmetry"))


class _PointGroupKey(_KeyWithSettings):
    """A key of a family of point groups (the crystal classes, the magnetic point groups, the plane
    point groups and the point groups of the line): the methods that the four have alike."""

    def order(self) -> int:
        """The order of the group, the number of its operations.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.MBar3M.order()
        48
        """
        return _native.key_order(type(self).__name__, self._position())

    def is_centrosymmetric(self) -> bool:
        """Whether the group contains −I, the symmetry centre of its space, without time
        reversal: the inversion in space, the twofold rotation in the plane, the reflection
        through the origin on the line.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.TwoOverM.is_centrosymmetric()
        True
        """
        return _native.key_is_centrosymmetric(type(self).__name__, self._position())

    def is_polar(self) -> bool:
        """Whether a direction is fixed by every operation, which allows a property vector: in
        space the 10 polar classes (ITA 2016 Table 3.2.2.1, p. 738).

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.FourMm.is_polar()
        True
        """
        return _native.key_is_polar(type(self).__name__, self._position())

    def is_enantiomorphic(self) -> bool:
        """Whether every operation is a rotation (on the line, keeps its sense), so that its
        patterns occur in two forms related by a reflection: in space the 11 enantiomorphic
        classes (ITA 2016 Table 3.2.2.1, p. 738).

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.Four32.is_enantiomorphic()
        True
        """
        return _native.key_is_enantiomorphic(type(self).__name__, self._position())


class _PlainPointGroupKey(_PointGroupKey):
    """A key of a family of point groups without time reversal (the crystal classes, the plane
    point groups and the point groups of the line): the methods that the three have alike."""

    def laue_class(self: _P) -> _P:
        """The Laue class: the group, a key of the same family, one of whose settings has the
        operations of the standard setting together with their products with −I (ITA 2016
        § 3.2.1.1, p. 720).

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.Bar43M.laue_class()
        <CrystalClass.MBar3M: 'm-3m'>
        """
        return cast("_P", self._call("key_laue_class"))
