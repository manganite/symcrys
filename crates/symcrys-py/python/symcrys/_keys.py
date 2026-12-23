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

        Returns
        -------
        int
            The position, 0 for the first member of the class.

        Examples
        --------
        ``m-3m`` is the last of the 32 crystal classes:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass("m-3m").ordinal()
        31

        The list of a class, here that of the plane groups, has the group at this position:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> k = PlaneGroup("p4mm").ordinal()
        >>> list(PlaneGroup)[k]
        <PlaneGroup.P4mm: 'p4mm'>
        """
        return _native.key_ordinal(type(self).__name__, self._position())

    def symbol(self) -> str:
        """The short Hermann–Mauguin symbol, which ``str()`` writes as well, without a ``1`` that
        only fixes the orientation: ``-3m``, not ``-3m1``.

        Returns
        -------
        str
            The symbol, without spaces, an overbar written ``-`` before its digit.

        See Also
        --------
        symcrys.Setting.full_symbol : The symbol of a setting, which tells its orientation.

        Notes
        -----
        A group with translations keeps a ``1`` that tells it from another group: ``p3m1`` and
        ``p31m`` are two plane groups, ``p1m1`` and ``p11m`` two frieze groups. The frieze group
        ``p211`` is written with both its ``1``, as the International Tables write it.

        Examples
        --------
        The class of calcite is ``-3m``, however its symbol was written:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass("-3 2/m 1").symbol()
        '-3m'

        The symbol of a plane group in the notation of the International Tables, read from an older
        one:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> PlaneGroup("pmg").symbol()
        'p2mg'

        The symbol of a magnetic point group, with a prime for time reversal:

        >>> from symcrys.magnetic_point_groups import BlackWhitePointGroup
        >>> BlackWhitePointGroup.FourOverMmPMP.symbol()
        "4/mm'm'"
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
    translations): the methods that they have alike. `settings` is a method of each class, or of
    `_AffineGroupKey`, since its docstring says which settings the groups have."""

    def _call(self, function: str) -> object:
        """The native function `function` of the key, as the crate answers it."""
        answer: object = getattr(_native, function)(type(self).__name__, self._position())
        return answer

    def standard_setting(self: _S) -> Setting[_S]:
        """The standard setting, setting 1: with unique axis b for a monoclinic group, on hexagonal
        axes for a trigonal one.

        A plane, frieze or line group and a point group of the line have this setting only.

        Returns
        -------
        Setting
            The setting, of which the operations, the Wyckoff positions and all else that depends on
            the axes are asked.

        See Also
        --------
        symcrys.Setting : What a setting answers.

        Notes
        -----
        A key names the group, not the orientation in which its symbol was written: the standard
        setting of ``MagneticPointGroup("m'm'm")`` is ``mm'm'``.
        ``Setting(MagneticPointGroup, "m'm'm")`` is the setting of the symbol.

        Examples
        --------
        The class ``32`` of quartz, whose standard setting ``321`` has twofold axes along a:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> quartz = CrystalClass("32").standard_setting()
        >>> quartz.symbol(), str(quartz.axes())
        ('321', 'hexagonal axes')

        The operations of the magnetic point group ``2'/m'``, whose twofold axis lies along b. The
        rotation and the reflection are combined with time reversal, as the signs of the magnetic
        moment u, v, w tell:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> setting = MagneticPointGroup("2'/m'").standard_setting()
        >>> for op in setting.operations():
        ...     print(op)
        x,y,z [u,v,w]
        -x,y,-z [u,-v,w]
        -x,-y,-z [u,v,w]
        x,-y,z [u,-v,w]

        The Wyckoff positions of the plane group ``p4gm``, each with its site symmetry:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> p4gm = PlaneGroup("p4gm").standard_setting()
        >>> for p in p4gm.wyckoff_positions():
        ...     print(f"{p.multiplicity()}{p.letter()}", p.site_symmetry_symbol())
        8d 1
        4c ..m
        2b 2.mm
        2a 4..

        The operations of the frieze group ``p11g``, the identity and a glide reflection along a:

        >>> from symcrys.frieze_groups import FriezeGroup
        >>> p11g = FriezeGroup("p11g").standard_setting()
        >>> [str(op) for op in p11g.operations()]
        ['x,y', 'x+1/2,-y']
        """
        return cast("Setting[_S]", self._call("key_standard_setting"))

    def setting(self: _S, number: int) -> Setting[_S]:
        """The setting with the number `number`; the standard setting has number 1.

        Parameters
        ----------
        number : int
            The number of the setting, from 1 to the number of the settings of the group, in the
            order of `settings`. A plane, frieze or line group and a point group of the line have
            setting 1 only.

        Returns
        -------
        Setting
            The setting.

        Raises
        ------
        UnknownSettingError
            For a number that no setting of the group has, 0 among them.
        ValueError
            For a negative number.
        OverflowError
            For a number below −2⁶³ or of 2⁶³ or more.
        TypeError
            For a value that is no `int`.

        See Also
        --------
        symcrys.Setting.number : The number of a setting.

        Examples
        --------
        The third setting of the class ``-3m`` of calcite is the one on rhombohedral axes:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> setting = CrystalClass("-3m").setting(3)
        >>> setting.symbol(), str(setting.axes())
        ('-3m', 'rhombohedral axes')

        The second setting of the plane point group ``3m``, with mirror lines along a and b:

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> PlanePointGroup("3m").setting(2).symbol()
        '31m'

        A plane group has one setting:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> group = PlaneGroup("p2mg")
        >>> group.setting(1) == group.standard_setting()
        True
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

        Parameters
        ----------
        symbol : str, optional
            A Hermann–Mauguin symbol, in any spelling in which the class of the key reads it. Where
            it is not given, the setting is the standard one.

        Returns
        -------
        Setting
            The setting.

        Raises
        ------
        ParseError
            For a text that is the symbol of no setting of the group.
        TypeError
            For a value that is no `str`.

        See Also
        --------
        symcrys.Setting : The setting of a symbol without its key,
            ``Setting(PlanePointGroup, "31m")``.

        Notes
        -----
        A plane, frieze or line group and a point group of the line have one setting, which each
        symbol of the group gives. Of the plane point groups ``m`` and ``3m`` have two.

        Examples
        --------
        The two settings of the plane point group ``3m`` have mirror lines in different directions.
        The symbol of the group itself gives the standard setting ``3m1``:

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> group = PlanePointGroup("3m")
        >>> for symbol in ("3m1", "31m", "3m"):
        ...     setting = group.setting_with(symbol=symbol)
        ...     print(symbol, "is setting", setting.number())
        3m1 is setting 1
        31m is setting 2
        3m is setting 1

        The full symbol of the plane group ``pm``:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> PlaneGroup("pm").setting_with(symbol="p 1 m 1").is_standard()
        True

        The symbol ``p2``, in common use for the frieze group ``p211``:

        >>> from symcrys.frieze_groups import FriezeGroup
        >>> FriezeGroup("p211").setting_with(symbol="p2").full_symbol()
        'p 2 1 1'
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

        Where several settings meet them, it is the standard setting, as it is without criteria.

        Parameters
        ----------
        symbol : str, optional
            The symbol of the group or of one of its settings, short or full, without the axes that
            the text of a setting may add (``3 2, rhombohedral axes``): those are given as `axes`.
            Where it is not given, the other criteria decide.
        axes : AxialSystem, optional
            Hexagonal or rhombohedral axes, for a trigonal or hexagonal group only; a hexagonal
            group has hexagonal axes only. Where it is not given, a setting on either axes is taken.
        unique_axis : UniqueAxis, optional
            The unique axis a, b or c, for a monoclinic group only. Where it is not given, a setting
            with any unique axis is taken.

        Returns
        -------
        Setting
            The setting.

        Raises
        ------
        InvalidInputError
            For a criterion that does not apply to the group, such as axes of a cubic one, or that
            none of its settings meets.
        ParseError
            For a symbol of none of the settings of the group, or of none that meets the other
            criteria.
        TypeError
            For a criterion of another type.

        See Also
        --------
        symcrys.Setting : The setting of its whole text, the axes included.

        Examples
        --------
        The class ``-3m`` of calcite on rhombohedral axes:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> from symcrys.lattices import AxialSystem
        >>> calcite = CrystalClass("-3m")
        >>> calcite.setting_with(axes=AxialSystem.Rhombohedral).number()
        3

        Its symbol tells the second orientation on hexagonal axes:

        >>> calcite.setting_with(symbol="-31m").full_symbol()
        '-3 1 2/m'

        The class ``2/m`` with the twofold axis along c:

        >>> from symcrys.lattices import UniqueAxis
        >>> group = CrystalClass("2/m")
        >>> group.setting_with(unique_axis=UniqueAxis.C).full_symbol()
        '1 1 2/m'

        A magnetic point group: the setting of ``mm'm'`` in which the magnetic moment of a
        ferromagnet lies along c, normal to the one mirror plane without time reversal:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> group = MagneticPointGroup("mm'm'")
        >>> group.setting_with(symbol="m'm'm").full_symbol()
        "2'/m' 2'/m' 2/m"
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

    def settings(self: _A) -> list[Setting[_A]]:
        """The settings of the group, the standard setting first, in the order of their numbers.

        A plane, frieze or line group has one, that of a frieze group with the translations along a.

        Returns
        -------
        list of Setting
            One setting, the standard setting.

        Examples
        --------
        The setting of the plane group ``p2mg``, written as its full symbol:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> [str(setting) for setting in PlaneGroup("p2mg").settings()]
        ['p 2 m g']

        That of the frieze group ``p11m``, with a mirror line along a:

        >>> from symcrys.frieze_groups import FriezeGroup
        >>> [str(setting) for setting in FriezeGroup("p11m").settings()]
        ['p 1 1 m']

        That of the line group ``pm``:

        >>> from symcrys.line_groups import LineGroup
        >>> [str(setting) for setting in LineGroup("pm").settings()]
        ['p m']
        """
        return cast("list[Setting[_A]]", self._call("key_settings"))

    def number(self) -> int:
        """The number of the group in its family: 1 (``p1``) to 17 (``p6mm``) for a plane group, 1
        (``p1``) to 7 (``p2mg``) for a frieze group, 1 (``p1``) or 2 (``pm``) for a line group.

        Returns
        -------
        int
            The number, that of the International Tables for the plane and the frieze groups.

        Examples
        --------
        The plane group of a honeycomb, ``p6mm``, is the last of the 17:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> PlaneGroup("p6mm").number()
        17

        The frieze groups with their numbers:

        >>> from symcrys.frieze_groups import FriezeGroup
        >>> for group in FriezeGroup:
        ...     print(group.number(), group)
        1 p1
        2 p211
        3 p1m1
        4 p11m
        5 p11g
        6 p2mm
        7 p2mg

        The line group with reflections:

        >>> from symcrys.line_groups import LineGroup
        >>> LineGroup("pm").number()
        2
        """
        return _native.key_number(type(self).__name__, self._position())

    def patterson_symmetry(self: _A) -> _A:
        """The Patterson symmetry, that of the map of interatomic vectors of a structure with this
        group: the symmorphic group with the lattice of the group and with its Laue class as point
        group; ``p2mm`` for the plane group ``p2mg`` and ``c2mm`` for ``cm``; ``p211`` for the
        oblique frieze groups and ``p2mm`` for the rectangular ones; ``pm`` for both line groups.

        Returns
        -------
        PlaneGroup, FriezeGroup or LineGroup
            A group of the same family.

        Notes
        -----
        Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#the-patterson-symmetry>.

        Examples
        --------
        In the Patterson symmetry of the plane group ``p4gm`` mirror lines replace the glide lines
        normal to a and b. A centred lattice stays centred, and ``p3`` gains the twofold rotation,
        the inversion of the plane:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> for symbol in ("p4gm", "cm", "p3"):
        ...     print(symbol, "has", PlaneGroup(symbol).patterson_symmetry())
        p4gm has p4mm
        cm has c2mm
        p3 has p6

        A frieze group with glide reflections:

        >>> from symcrys.frieze_groups import FriezeGroup
        >>> FriezeGroup("p11g").patterson_symmetry()
        <FriezeGroup.P2mm: 'p2mm'>

        On the line the vector from one atom to another and its opposite make the map symmetric
        about the origin, whatever the group:

        >>> from symcrys.line_groups import LineGroup
        >>> LineGroup("p1").patterson_symmetry()
        <LineGroup.Pm: 'pm'>
        """
        return cast("_A", self._call("key_patterson_symmetry"))


class _PointGroupKey(_KeyWithSettings):
    """A key of a family of point groups (the crystal classes, the magnetic point groups, the plane
    point groups and the point groups of the line): the methods that the four have alike."""

    def order(self) -> int:
        """The number of operations of the group, of a magnetic one with and without time reversal.

        Returns
        -------
        int
            The order, the length of the list `Setting.operations` of each of its settings.

        Examples
        --------
        The class ``m-3m``, the symmetry of a cube, has 48 operations:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass("m-3m").order()
        48

        Its grey group holds each of them without and with time reversal:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> MagneticPointGroup("m-3m1'").order()
        96

        The plane point group ``4mm``, the symmetry of a square, has four rotations and four
        reflections, the point group ``m`` of the line the identity and the reflection:

        >>> from symcrys.line_point_groups import LinePointGroup
        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> PlanePointGroup("4mm").order(), LinePointGroup("m").order()
        (8, 2)
        """
        return _native.key_order(type(self).__name__, self._position())

    def is_centrosymmetric(self) -> bool:
        """Whether the group contains the inversion without time reversal; the inversion of the
        plane is the twofold rotation, that of the line the reflection.

        Returns
        -------
        bool
            `True` where the group contains it. Of the 32 crystal classes 11 do.

        Examples
        --------
        The class ``m-3m`` of rock salt is centrosymmetric, the class ``-43m`` of zinc blende is
        not:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> for symbol in ("m-3m", "-43m"):
        ...     print(symbol, CrystalClass(symbol).is_centrosymmetric())
        m-3m True
        -43m False

        Paramagnetic Cr₂O₃ with the grey group ``-3m1'`` is centrosymmetric. In its
        antiferromagnetic state, group ``-3'm'``, the inversion is an operation only together with
        time reversal:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> for symbol in ("-3m1'", "-3'm'"):
        ...     print(symbol, MagneticPointGroup(symbol).is_centrosymmetric())
        -3m1' True
        -3'm' False

        A point group of the plane with a twofold rotation, here that of the square, and the point
        group ``m`` of the line are centrosymmetric:

        >>> from symcrys.line_point_groups import LinePointGroup
        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> PlanePointGroup("4mm").is_centrosymmetric()
        True
        >>> LinePointGroup("m").is_centrosymmetric()
        True
        """
        return _native.key_is_centrosymmetric(type(self).__name__, self._position())

    def is_polar(self) -> bool:
        """Whether the group is polar: whether there is a direction that every operation leaves
        unchanged, along which a crystal can have a spontaneous electric polarization.

        - **A crystal class:** the 10 polar classes are ``1``, ``2``, ``m``, ``mm2``, ``4``,
          ``4mm``, ``3``, ``3m``, ``6`` and ``6mm``.
        - **A magnetic point group** is polar where its crystal class is, since time reversal leaves
          an electric polarization unchanged.
        - **A point group of the plane or of the line:** in the plane ``1`` and ``m`` are polar, on
          the line ``1``.

        Returns
        -------
        bool
            `True` for a polar group.

        Examples
        --------
        Tetragonal BaTiO₃, class ``4mm``, is polar along its fourfold axis; its cubic form, class
        ``m-3m``, is not polar:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> for symbol in ("4mm", "m-3m"):
        ...     print(symbol, CrystalClass(symbol).is_polar())
        4mm True
        m-3m False

        The magnetic point group ``4m'm'`` is polar as its crystal class ``4mm`` is:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> MagneticPointGroup("4m'm'").is_polar()
        True

        In the plane the group ``m`` leaves the direction along its mirror line unchanged; ``2mm``,
        with the twofold rotation, leaves none:

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> [str(g) for g in PlanePointGroup if g.is_polar()]
        ['1', 'm']

        On the line a reflection reverses the one direction there is:

        >>> from symcrys.line_point_groups import LinePointGroup
        >>> [str(g) for g in LinePointGroup if g.is_polar()]
        ['1']
        """
        return _native.key_is_polar(type(self).__name__, self._position())

    def is_enantiomorphic(self) -> bool:
        """Whether the group contains rotations only, so that its crystals can occur in a right- and
        a left-handed form.

        - **A crystal class:** the 11 enantiomorphic classes are ``1``, ``2``, ``222``, ``4``,
          ``422``, ``3``, ``32``, ``6``, ``622``, ``23`` and ``432``.
        - **A magnetic point group** is enantiomorphic where its crystal class is; a rotation may be
          combined with time reversal.
        - **A point group of the plane or of the line:** in the plane ``1``, ``2``, ``4``, ``3`` and
          ``6`` are enantiomorphic, on the line ``1``.

        Returns
        -------
        bool
            `True` for a group of rotations.

        Examples
        --------
        Quartz, class ``32``, occurs as right-handed and left-handed crystals; the class ``-3m`` of
        calcite contains reflections:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> for symbol in ("32", "-3m"):
        ...     print(symbol, CrystalClass(symbol).is_enantiomorphic())
        32 True
        -3m False

        A black-and-white group of the class ``32``:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> MagneticPointGroup("32'").is_enantiomorphic()
        True

        The groups of the plane and of the line without a reflection:

        >>> from symcrys.line_point_groups import LinePointGroup
        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> [str(g) for g in PlanePointGroup if g.is_enantiomorphic()]
        ['1', '2', '4', '3', '6']
        >>> [str(g) for g in LinePointGroup if g.is_enantiomorphic()]
        ['1']
        """
        return _native.key_is_enantiomorphic(type(self).__name__, self._position())


class _PlainPointGroupKey(_PointGroupKey):
    """A key of a family of point groups without time reversal (the crystal classes, the plane
    point groups and the point groups of the line): the methods that the three have alike."""

    def laue_class(self: _P) -> _P:
        """The Laue class, the group with the inversion added: ``m-3m`` for ``-43m``. The inversion
        of the plane is the twofold rotation (``6mm`` for ``3m``), that of the line the reflection.

        Returns
        -------
        CrystalClass, PlanePointGroup or LinePointGroup
            A group of the same family. A centrosymmetric group is its own Laue class.

        Examples
        --------
        The class ``32`` of quartz and the class ``-3m`` of calcite have the same Laue class:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> for symbol in ("32", "-3m"):
        ...     print(symbol, "has", CrystalClass(symbol).laue_class())
        32 has -3m
        -3m has -3m

        In the plane, the twofold rotation makes ``6mm`` of ``3m``:

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> PlanePointGroup("3m").laue_class()
        <PlanePointGroup.SixMm: '6mm'>

        On the line it is ``m`` for both groups:

        >>> from symcrys.line_point_groups import LinePointGroup
        >>> [str(g.laue_class()) for g in LinePointGroup]
        ['m', 'm']
        """
        return cast("_P", self._call("key_laue_class"))
