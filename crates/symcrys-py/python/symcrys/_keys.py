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

if TYPE_CHECKING:
    from symcrys._native import Setting
    from symcrys.lattices import AxialSystem, UniqueAxis

_K = TypeVar("_K", bound="_Key")
_S = TypeVar("_S", bound="_KeyWithSettings")
_P = TypeVar("_P", bound="_PlainPointGroupKey")
_A = TypeVar("_A", bound="_AffineGroupKey")
_Q = TypeVar("_Q", bound="_SymbolQueryKey")
_X = TypeVar("_X", bound="_AxesQueryKey")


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

    def ordinal(self) -> int:
        """The position of the group in its family, in which its class lists it, counted from 0.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.MBar3M.ordinal()
        31
        """
        return _native.key_ordinal(type(self).__name__, self._position())

    def symbol(self) -> str:
        """The short Hermann–Mauguin symbol, which ``str()`` writes as well, without a ``1`` that
        only fixes the orientation: ``-3m``, not ``-3m1``.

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
        """The settings of the group, the standard setting first, in the order of their numbers.

        A plane, frieze or line group and a point group of the line have one, that of a frieze group
        with the translations along a. The others:

        - Of a crystal class: a monoclinic class has one for each unique axis, b, c and a; ``mm2``
          one for each direction of the twofold axis, c, a and b; ``-42m`` and ``-6m2`` a second
          orientation, ``-4m2`` and ``-62m``. A trigonal class has one on rhombohedral axes, the
          last, after those on hexagonal axes: two for ``32``, ``3m`` and ``-3m`` (``321``,
          ``312``), one for ``3`` and ``-3``. Every other class has one.
        - Of a magnetic point group: a white or a grey group has those of its crystal class. A
          black-and-white group has, if monoclinic, one for each unique axis, b, c and a; if
          orthorhombic, one for each different orientation to the axes a, b, c (six for ``2'm'm``,
          one for ``m'm'm'``, three for the others); if tetragonal, a second one in the axes
          a′ = a − b, b′ = a + b, and if trigonal or hexagonal in a′ = a − b, b′ = a + 2b, where it
          differs from the first; if trigonal, a last one on rhombohedral axes; if triclinic or
          cubic, one.
        - Of a plane point group: ``3m`` has two, ``3m1``, whose mirror lines are normal to a, b and
          a + b, and ``31m``, whose mirror lines lie along them. ``m`` has two, ``m``, whose mirror
          line lies along b, and ``11m``, whose mirror line lies along a, the orientation of the
          frieze groups ``p11m`` and ``p11g``. Every other group has one.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> [str(s) for s in CrystalClass.Bar3M.settings()]
        ['-3 2/m 1', '-3 1 2/m', '-3 2/m']
        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> [str(s) for s in MagneticPointGroup("2'm'm").settings()]
        ["2' m' m", "m' 2' m", "m 2' m'", "m m' 2'", "m' m 2'", "2' m m'"]
        """
        return cast("list[Setting[_S]]", self._call("key_settings"))

    def standard_setting(self: _S) -> Setting[_S]:
        """The standard setting, setting 1: with unique axis b for a monoclinic group, on hexagonal
        axes for a trigonal one.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.Mm2.standard_setting().full_symbol()
        'm m 2'
        """
        return cast("Setting[_S]", self._call("key_standard_setting"))

    def setting(self: _S, number: int) -> Setting[_S]:
        """The setting with the number `number`; the standard setting has number 1.

        Raises `UnknownSettingError` for a number that no setting of the group has, `ValueError` for
        a negative number, `OverflowError` for one beyond 64 bits (−2⁶³ to 2⁶³ − 1) and `TypeError`
        for a value that is no `int`.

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
        """The setting of the symbol `symbol`, that of the group or of one of its settings, short or
        full; the standard setting where several have the symbol, or without one.

        Raises `ParseError` for a symbol of no setting of the group and `TypeError` for a value that
        is no `str`.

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
        """The setting that meets the given criteria, each optional: the symbol `symbol`, the axes
        `axes` of a trigonal or hexagonal group, an `AxialSystem`, the unique axis `unique_axis` of
        a monoclinic one, a `UniqueAxis`.

        Where several settings meet them, it is the standard setting, as it is without criteria. The
        symbol is that of the group or of one of its settings, short or full, without the axes that
        the text of a setting may add (``3 2, rhombohedral axes``): give those as `axes`. The whole
        text is read by `Setting`.

        Raises `InvalidInputError` for a criterion that does not apply to the group, such as axes of
        a cubic one, or that none of its settings meets, `ParseError` for a symbol of none of its
        settings, or of none that meets the other criteria, and `TypeError` for a criterion of
        another type.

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
        """The number of the group in its family: 1 (``p1``) to 17 (``p6mm``) for a plane group, 1
        (``p1``) to 7 (``p2mg``) for a frieze group, 1 (``p1``) or 2 (``pm``) for a line group.

        >>> from symcrys.plane_groups import PlaneGroup
        >>> PlaneGroup.P6mm.number()
        17
        """
        return _native.key_number(type(self).__name__, self._position())

    def patterson_symmetry(self: _A) -> _A:
        """The Patterson symmetry, that of the map of interatomic vectors of a structure with this
        group: the symmorphic group with the lattice of the group and with its Laue class as point
        group; ``p2mm`` for the plane group ``p2mg`` and ``c2mm`` for ``cm``; ``p211`` for the
        oblique frieze groups and ``p2mm`` for the rectangular ones; ``pm`` for both line groups.

        Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#the-patterson-symmetry>.

        >>> from symcrys.plane_groups import PlaneGroup
        >>> PlaneGroup.P4gm.patterson_symmetry()
        <PlaneGroup.P4mm: 'p4mm'>
        """
        return cast("_A", self._call("key_patterson_symmetry"))


class _PointGroupKey(_KeyWithSettings):
    """A key of a family of point groups (the crystal classes, the magnetic point groups, the plane
    point groups and the point groups of the line): the methods that the four have alike."""

    def order(self) -> int:
        """The number of operations of the group, of a magnetic one with and without time reversal.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.MBar3M.order()
        48
        """
        return _native.key_order(type(self).__name__, self._position())

    def is_centrosymmetric(self) -> bool:
        """Whether the group contains the inversion without time reversal; the inversion of the
        plane is the twofold rotation, that of the line the reflection.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.TwoOverM.is_centrosymmetric()
        True
        """
        return _native.key_is_centrosymmetric(type(self).__name__, self._position())

    def is_polar(self) -> bool:
        """Whether the group is polar: whether there is a direction that every operation leaves
        unchanged, along which a crystal can have a spontaneous electric polarization.

        The 10 polar classes are ``1``, ``2``, ``m``, ``mm2``, ``4``, ``4mm``, ``3``, ``3m``, ``6``
        and ``6mm``; a magnetic point group is polar where its crystal class is. In the plane ``1``
        and ``m`` are polar, on the line ``1``.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.FourMm.is_polar()
        True
        """
        return _native.key_is_polar(type(self).__name__, self._position())

    def is_enantiomorphic(self) -> bool:
        """Whether the group contains rotations only, so that its crystals can occur in a right- and
        a left-handed form.

        The 11 enantiomorphic classes are ``1``, ``2``, ``222``, ``4``, ``422``, ``3``, ``32``,
        ``6``, ``622``, ``23`` and ``432``; a magnetic point group is enantiomorphic where its
        crystal class is. In the plane ``1``, ``2``, ``4``, ``3`` and ``6`` are, on the line ``1``.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.Four32.is_enantiomorphic()
        True
        """
        return _native.key_is_enantiomorphic(type(self).__name__, self._position())


class _PlainPointGroupKey(_PointGroupKey):
    """A key of a family of point groups without time reversal (the crystal classes, the plane
    point groups and the point groups of the line): the methods that the three have alike."""

    def laue_class(self: _P) -> _P:
        """The Laue class, the group with the inversion added: ``m-3m`` for ``-43m``. The inversion
        of the plane is the twofold rotation (``6mm`` for ``3m``), that of the line the reflection.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass.Bar43M.laue_class()
        <CrystalClass.MBar3M: 'm-3m'>
        """
        return cast("_P", self._call("key_laue_class"))
