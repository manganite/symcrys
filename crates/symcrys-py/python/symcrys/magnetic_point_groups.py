"""The 122 magnetic point groups: the white groups, which are the crystal classes, the grey groups,
which hold time reversal itself, and the black-and-white groups, in which it is combined with half
of the operations.

``32`` is here the white group of the crystal class ``32``, one symmetry that a magnetically ordered
crystal can have; a crystal without magnetic order has the grey group ``321'``.

Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html>.

>>> from symcrys.magnetic_point_groups import MagneticPointGroup
>>> MagneticPointGroup("32")
<MagneticPointGroup.Three2: '32'>
>>> MagneticPointGroup("321'")
<MagneticPointGroup.Three21P: "321'">
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._keys import _AxesQueryKey, _Key, _PointGroupKey
from symcrys._methods import _own_methods

if TYPE_CHECKING:
    from symcrys._vocabulary import MagneticTensorProperty
    from symcrys.crystal_classes import CrystalClass, CrystalSystem
    from symcrys.lattices import LatticeSystem

__all__ = [
    "BlackWhitePointGroup",
    "BlackWhitePointGroupSymbol",
    "MagneticPointGroup",
    "MagneticPointGroupSymbol",
]

#: The symbols of the members of `BlackWhitePointGroup`, for the annotations of a caller.
BlackWhitePointGroupSymbol: TypeAlias = (
    Literal["-1'"] | Literal["2'"] | Literal["m'"] | Literal["2'/m'"] | Literal["2/m'"]
    | Literal["2'/m"] | Literal["2'2'2"] | Literal["m'm'2"] | Literal["2'm'm"] | Literal["mm'm'"]
    | Literal["m'm'm'"] | Literal["mmm'"] | Literal["4'"] | Literal["-4'"] | Literal["4'/m"]
    | Literal["4/m'"] | Literal["4'/m'"] | Literal["4'22'"] | Literal["42'2'"] | Literal["4'mm'"]
    | Literal["4m'm'"] | Literal["-4'2m'"] | Literal["-4'm2'"] | Literal["-42'm'"]
    | Literal["4'/mmm'"] | Literal["4/mm'm'"] | Literal["4/m'm'm'"] | Literal["4/m'mm"]
    | Literal["4'/m'm'm"] | Literal["-3'"] | Literal["32'"] | Literal["3m'"] | Literal["-3m'"]
    | Literal["-3'm'"] | Literal["-3'm"] | Literal["6'"] | Literal["-6'"] | Literal["6'/m'"]
    | Literal["6/m'"] | Literal["6'/m"] | Literal["6'22'"] | Literal["62'2'"] | Literal["6'mm'"]
    | Literal["6m'm'"] | Literal["-6'2m'"] | Literal["-6'm2'"] | Literal["-6m'2'"]
    | Literal["6'/m'mm'"] | Literal["6/mm'm'"] | Literal["6/m'm'm'"] | Literal["6/m'mm"]
    | Literal["6'/mmm'"] | Literal["m'-3'"] | Literal["4'32'"] | Literal["-4'3m'"]
    | Literal["m-3m'"] | Literal["m'-3'm'"] | Literal["m'-3'm"]
)

#: The symbols of the members of `MagneticPointGroup`, for the annotations of a caller.
MagneticPointGroupSymbol: TypeAlias = (
    Literal["1"] | Literal["-1"] | Literal["2"] | Literal["m"] | Literal["2/m"] | Literal["222"]
    | Literal["mm2"] | Literal["mmm"] | Literal["4"] | Literal["-4"] | Literal["4/m"]
    | Literal["422"] | Literal["4mm"] | Literal["-42m"] | Literal["4/mmm"] | Literal["3"]
    | Literal["-3"] | Literal["32"] | Literal["3m"] | Literal["-3m"] | Literal["6"] | Literal["-6"]
    | Literal["6/m"] | Literal["622"] | Literal["6mm"] | Literal["-6m2"] | Literal["6/mmm"]
    | Literal["23"] | Literal["m-3"] | Literal["432"] | Literal["-43m"] | Literal["m-3m"]
    | Literal["11'"] | Literal["-11'"] | Literal["21'"] | Literal["m1'"] | Literal["2/m1'"]
    | Literal["2221'"] | Literal["mm21'"] | Literal["mmm1'"] | Literal["41'"] | Literal["-41'"]
    | Literal["4/m1'"] | Literal["4221'"] | Literal["4mm1'"] | Literal["-42m1'"]
    | Literal["4/mmm1'"] | Literal["31'"] | Literal["-31'"] | Literal["321'"] | Literal["3m1'"]
    | Literal["-3m1'"] | Literal["61'"] | Literal["-61'"] | Literal["6/m1'"] | Literal["6221'"]
    | Literal["6mm1'"] | Literal["-6m21'"] | Literal["6/mmm1'"] | Literal["231'"] | Literal["m-31'"]
    | Literal["4321'"] | Literal["-43m1'"] | Literal["m-3m1'"] | Literal["-1'"] | Literal["2'"]
    | Literal["m'"] | Literal["2'/m'"] | Literal["2/m'"] | Literal["2'/m"] | Literal["2'2'2"]
    | Literal["m'm'2"] | Literal["2'm'm"] | Literal["mm'm'"] | Literal["m'm'm'"] | Literal["mmm'"]
    | Literal["4'"] | Literal["-4'"] | Literal["4'/m"] | Literal["4/m'"] | Literal["4'/m'"]
    | Literal["4'22'"] | Literal["42'2'"] | Literal["4'mm'"] | Literal["4m'm'"] | Literal["-4'2m'"]
    | Literal["-4'm2'"] | Literal["-42'm'"] | Literal["4'/mmm'"] | Literal["4/mm'm'"]
    | Literal["4/m'm'm'"] | Literal["4/m'mm"] | Literal["4'/m'm'm"] | Literal["-3'"]
    | Literal["32'"] | Literal["3m'"] | Literal["-3m'"] | Literal["-3'm'"] | Literal["-3'm"]
    | Literal["6'"] | Literal["-6'"] | Literal["6'/m'"] | Literal["6/m'"] | Literal["6'/m"]
    | Literal["6'22'"] | Literal["62'2'"] | Literal["6'mm'"] | Literal["6m'm'"] | Literal["-6'2m'"]
    | Literal["-6'm2'"] | Literal["-6m'2'"] | Literal["6'/m'mm'"] | Literal["6/mm'm'"]
    | Literal["6/m'm'm'"] | Literal["6/m'mm"] | Literal["6'/mmm'"] | Literal["m'-3'"]
    | Literal["4'32'"] | Literal["-4'3m'"] | Literal["m-3m'"] | Literal["m'-3'm'"]
    | Literal["m'-3'm"]
)


@_own_methods
class BlackWhitePointGroup(_Key):
    """One of the 58 black-and-white point groups, the magnetic point groups in which half of the
    operations are combined with time reversal.

    It names the group only; settings, operations and tensors are asked of its magnetic point group
    (`MagneticPointGroup.black_white`).

    Made from its symbol, ``BlackWhitePointGroup("4'/mmm'")``, which is read as for a
    `MagneticPointGroup`, and named after it alike (``FourPOverMmmP``). ``<`` orders the groups from
    triclinic to cubic.

    Raises `ParseError` for a text that is no symbol of a black-and-white point group and
    `TypeError` for a value that is no `str`.

    Printed source: ITC Vol. D, 2nd ed. (2013), Table 1.5.2.3 (pp. 111–112), with the Schoenflies
    and the Shubnikov symbol of each group.

    Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#the-magnetic-groups-of-a-crystal-class>.

    >>> BlackWhitePointGroup("2'/m")
    <BlackWhitePointGroup.TwoPOverM: "2'/m">
    >>> str(BlackWhitePointGroup.MP)
    "m'"
    """

    _value_: BlackWhitePointGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    Bar1P = "-1'"
    TwoP = "2'"
    MP = "m'"
    TwoPOverMP = "2'/m'"
    TwoOverMP = "2/m'"
    TwoPOverM = "2'/m"
    TwoP2P2 = "2'2'2"
    MPMP2 = "m'm'2"
    TwoPMPM = "2'm'm"
    MmPMP = "mm'm'"
    MPMPMP = "m'm'm'"
    MmmP = "mmm'"
    FourP = "4'"
    Bar4P = "-4'"
    FourPOverM = "4'/m"
    FourOverMP = "4/m'"
    FourPOverMP = "4'/m'"
    FourP22P = "4'22'"
    Four2P2P = "42'2'"
    FourPMmP = "4'mm'"
    FourMPMP = "4m'm'"
    Bar4P2MP = "-4'2m'"
    Bar4PM2P = "-4'm2'"
    Bar42PMP = "-42'm'"
    FourPOverMmmP = "4'/mmm'"
    FourOverMmPMP = "4/mm'm'"
    FourOverMPMPMP = "4/m'm'm'"
    FourOverMPMm = "4/m'mm"
    FourPOverMPMPM = "4'/m'm'm"
    Bar3P = "-3'"
    Three2P = "32'"
    ThreeMP = "3m'"
    Bar3MP = "-3m'"
    Bar3PMP = "-3'm'"
    Bar3PM = "-3'm"
    SixP = "6'"
    Bar6P = "-6'"
    SixPOverMP = "6'/m'"
    SixOverMP = "6/m'"
    SixPOverM = "6'/m"
    SixP22P = "6'22'"
    Six2P2P = "62'2'"
    SixPMmP = "6'mm'"
    SixMPMP = "6m'm'"
    Bar6P2MP = "-6'2m'"
    Bar6PM2P = "-6'm2'"
    Bar6MP2P = "-6m'2'"
    SixPOverMPMmP = "6'/m'mm'"
    SixOverMmPMP = "6/mm'm'"
    SixOverMPMPMP = "6/m'm'm'"
    SixOverMPMm = "6/m'mm"
    SixPOverMmmP = "6'/mmm'"
    MPBar3P = "m'-3'"
    FourP32P = "4'32'"
    Bar4P3MP = "-4'3m'"
    MBar3MP = "m-3m'"
    MPBar3PMP = "m'-3'm'"
    MPBar3PM = "m'-3'm"

    def crystal_class(self) -> CrystalClass:
        """The crystal class: the group with time reversal dropped from its operations, ``4/mmm``
        for ``4'/mmm'``.

        >>> BlackWhitePointGroup("4'/mmm'").crystal_class()
        <CrystalClass.FourOverMmm: '4/mmm'>
        """
        return cast(
            "CrystalClass", _native.key_crystal_class(type(self).__name__, self._position())
        )


@_own_methods
class MagneticPointGroup(_PointGroupKey, _AxesQueryKey):
    """One of the 122 magnetic point groups: a white, a grey or a black-and-white group.

    A white group is a crystal class, none of its operations combined with time reversal; a grey
    group holds every operation of a class with and without time reversal, the symmetry of a crystal
    without magnetic order; in a black-and-white group, half of the operations of a class are
    combined with time reversal. Thus ``32`` is the white group, and a crystal of the class ``32``
    without magnetic order has the grey group ``321'``.

    Made from its symbol, ``MagneticPointGroup("4'/mmm'")``, or from its kind (`white`, `grey`,
    `black_white`). Read as well are the full symbol, the symbol of any setting, the Schoenflies
    symbol, such as ``D4h(D2h)`` or ``D4R``, and spellings such as ``m'3m``, ``21'/m`` and ``1'``; a
    prime also as ``’`` or ``′``, an overbar also over its digit or in LaTeX, white space anywhere;
    letters in their own case. ``6̅`` alone is refused, since in Shubnikov's notation it is the
    class ``-3``: write ``-6`` or ``-3``. A member is named after the symbol, with ``P`` for a
    prime, ``Bar`` for an overbar, ``Over`` for ``/`` and a first digit as a word
    (``FourPOverMmmP``). ``<`` orders the groups white, grey, black-and-white, each from triclinic
    to cubic.

    Raises `ParseError` for a text that is no symbol of a magnetic point group and `TypeError` for a
    value that is no `str`.

    Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#the-magnetic-groups-of-a-crystal-class>.

    >>> MagneticPointGroup("m-3m1'")
    <MagneticPointGroup.MBar3M1P: "m-3m1'">
    >>> str(MagneticPointGroup.TwoP)
    "2'"
    """

    _value_: MagneticPointGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    Bar1 = "-1"
    Two = "2"
    M = "m"
    TwoOverM = "2/m"
    Two22 = "222"
    Mm2 = "mm2"
    Mmm = "mmm"
    Four = "4"
    Bar4 = "-4"
    FourOverM = "4/m"
    Four22 = "422"
    FourMm = "4mm"
    Bar42M = "-42m"
    FourOverMmm = "4/mmm"
    Three = "3"
    Bar3 = "-3"
    Three2 = "32"
    ThreeM = "3m"
    Bar3M = "-3m"
    Six = "6"
    Bar6 = "-6"
    SixOverM = "6/m"
    Six22 = "622"
    SixMm = "6mm"
    Bar6M2 = "-6m2"
    SixOverMmm = "6/mmm"
    Two3 = "23"
    MBar3 = "m-3"
    Four32 = "432"
    Bar43M = "-43m"
    MBar3M = "m-3m"
    One1P = "11'"
    Bar11P = "-11'"
    Two1P = "21'"
    M1P = "m1'"
    TwoOverM1P = "2/m1'"
    Two221P = "2221'"
    Mm21P = "mm21'"
    Mmm1P = "mmm1'"
    Four1P = "41'"
    Bar41P = "-41'"
    FourOverM1P = "4/m1'"
    Four221P = "4221'"
    FourMm1P = "4mm1'"
    Bar42M1P = "-42m1'"
    FourOverMmm1P = "4/mmm1'"
    Three1P = "31'"
    Bar31P = "-31'"
    Three21P = "321'"
    ThreeM1P = "3m1'"
    Bar3M1P = "-3m1'"
    Six1P = "61'"
    Bar61P = "-61'"
    SixOverM1P = "6/m1'"
    Six221P = "6221'"
    SixMm1P = "6mm1'"
    Bar6M21P = "-6m21'"
    SixOverMmm1P = "6/mmm1'"
    Two31P = "231'"
    MBar31P = "m-31'"
    Four321P = "4321'"
    Bar43M1P = "-43m1'"
    MBar3M1P = "m-3m1'"
    Bar1P = "-1'"
    TwoP = "2'"
    MP = "m'"
    TwoPOverMP = "2'/m'"
    TwoOverMP = "2/m'"
    TwoPOverM = "2'/m"
    TwoP2P2 = "2'2'2"
    MPMP2 = "m'm'2"
    TwoPMPM = "2'm'm"
    MmPMP = "mm'm'"
    MPMPMP = "m'm'm'"
    MmmP = "mmm'"
    FourP = "4'"
    Bar4P = "-4'"
    FourPOverM = "4'/m"
    FourOverMP = "4/m'"
    FourPOverMP = "4'/m'"
    FourP22P = "4'22'"
    Four2P2P = "42'2'"
    FourPMmP = "4'mm'"
    FourMPMP = "4m'm'"
    Bar4P2MP = "-4'2m'"
    Bar4PM2P = "-4'm2'"
    Bar42PMP = "-42'm'"
    FourPOverMmmP = "4'/mmm'"
    FourOverMmPMP = "4/mm'm'"
    FourOverMPMPMP = "4/m'm'm'"
    FourOverMPMm = "4/m'mm"
    FourPOverMPMPM = "4'/m'm'm"
    Bar3P = "-3'"
    Three2P = "32'"
    ThreeMP = "3m'"
    Bar3MP = "-3m'"
    Bar3PMP = "-3'm'"
    Bar3PM = "-3'm"
    SixP = "6'"
    Bar6P = "-6'"
    SixPOverMP = "6'/m'"
    SixOverMP = "6/m'"
    SixPOverM = "6'/m"
    SixP22P = "6'22'"
    Six2P2P = "62'2'"
    SixPMmP = "6'mm'"
    SixMPMP = "6m'm'"
    Bar6P2MP = "-6'2m'"
    Bar6PM2P = "-6'm2'"
    Bar6MP2P = "-6m'2'"
    SixPOverMPMmP = "6'/m'mm'"
    SixOverMmPMP = "6/mm'm'"
    SixOverMPMPMP = "6/m'm'm'"
    SixOverMPMm = "6/m'mm"
    SixPOverMmmP = "6'/mmm'"
    MPBar3P = "m'-3'"
    FourP32P = "4'32'"
    Bar4P3MP = "-4'3m'"
    MBar3MP = "m-3m'"
    MPBar3PMP = "m'-3'm'"
    MPBar3PM = "m'-3'm"

    @property
    def kind(self) -> str:
        """Whether the group is white, grey or black-and-white (types I, II and III): ``"White"``,
        ``"Grey"`` or ``"BlackWhite"``.

        >>> MagneticPointGroup("4'").kind, MagneticPointGroup("41'").kind
        ('BlackWhite', 'Grey')
        """
        return _native.magnetic_point_group_kind(self._position())

    @staticmethod
    def white(crystal_class: CrystalClass) -> MagneticPointGroup:
        """The white group of the crystal class `crystal_class`: its operations, none combined with
        time reversal.

        Raises `TypeError` for a value that is no `CrystalClass`.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> MagneticPointGroup.white(CrystalClass.Mmm)
        <MagneticPointGroup.Mmm: 'mmm'>
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_white(crystal_class))

    @staticmethod
    def grey(crystal_class: CrystalClass) -> MagneticPointGroup:
        """The grey group of the crystal class `crystal_class`: every operation of the class with
        and without time reversal, the symmetry of a crystal without magnetic order.

        Raises `TypeError` for a value that is no `CrystalClass`.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> MagneticPointGroup.grey(CrystalClass.Four22)
        <MagneticPointGroup.Four221P: "4221'">
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_grey(crystal_class))

    @staticmethod
    def black_white(group: BlackWhitePointGroup) -> MagneticPointGroup:
        """The magnetic point group of the black-and-white point group `group`.

        Raises `TypeError` for a value that is no `BlackWhitePointGroup`.

        >>> MagneticPointGroup.black_white(BlackWhitePointGroup.TwoP)
        <MagneticPointGroup.TwoP: "2'">
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_black_white(group))

    def crystal_class(self) -> CrystalClass:
        """The crystal class: the group with time reversal dropped from its operations, ``4/mmm``
        for ``4'/mmm'``.

        >>> MagneticPointGroup("m'm'2").crystal_class()
        <CrystalClass.Mm2: 'mm2'>
        """
        return cast("CrystalClass", self._call("key_crystal_class"))

    def black_white_point_group(self) -> BlackWhitePointGroup | None:
        """The key of a black-and-white group as a `BlackWhitePointGroup`; `None` for a white or a
        grey group.

        >>> MagneticPointGroup("4'/mmm'").black_white_point_group()
        <BlackWhitePointGroup.FourPOverMmmP: "4'/mmm'">
        >>> MagneticPointGroup("4/mmm1'").black_white_point_group() is None
        True
        """
        return cast(
            "BlackWhitePointGroup | None",
            _native.magnetic_point_group_black_white_point_group(self._position()),
        )

    def schoenflies_symbol(self) -> str:
        """The Schoenflies symbol, its subscripts written on the line; the same in every setting.

        A white group has that of its crystal class (``S6`` for ``-3``), a grey group the same with
        ``R`` added (``D4R``), a black-and-white group that of its crystal class and, in brackets,
        that of the class of its operations without time reversal (``D4h(D2h)``).

        >>> MagneticPointGroup("4'/mmm'").schoenflies_symbol()
        'D4h(D2h)'
        """
        return _native.key_schoenflies_symbol(type(self).__name__, self._position())

    def shubnikov_symbol(self) -> str:
        """The Shubnikov symbol, such as ``m·4̲:m`` for ``4'/mmm'``; the same in every setting.

        An underlined element is combined with time reversal; a grey group is its crystal class
        followed by ``·1̲``. An overbar marks a rotoreflection, not a rotoinversion as in a
        Hermann–Mauguin symbol: ``6̅`` is the class ``-3``. Underline and overbar are the combining
        characters U+0332 and U+0305 after their character.

        >>> MagneticPointGroup("2'").shubnikov_symbol()
        '2̲'
        """
        return _native.key_shubnikov_symbol(type(self).__name__, self._position())

    def allows_property(self, property: MagneticTensorProperty) -> bool:
        """Whether a crystal of the group can have the property `property`, time-even or time-odd,
        such as ferromagnetism: whether its symmetry leaves a component of the tensor of the
        property different from zero. It is the same in every setting.

        Raises `TypeError` for a value that is no `MagneticTensorProperty`.

        >>> from symcrys import MagneticTensorProperty
        >>> MagneticPointGroup("4/mm'm'").allows_property(MagneticTensorProperty.Ferromagnetic)
        True
        """
        return _native.key_allows_property(type(self).__name__, self._position(), property)

    def allowed_properties(self) -> list[MagneticTensorProperty]:
        """The tensor properties that a crystal of the group can have, in the order of
        `MagneticTensorProperty`.

        >>> [str(p) for p in MagneticPointGroup("m'm'm").allowed_properties()]
        ['ferromagnetic', 'piezomagnetic']
        """
        return cast(
            "list[MagneticTensorProperty]",
            _native.key_allowed_properties(type(self).__name__, self._position()),
        )

    def crystal_system(self) -> CrystalSystem:
        """The crystal system, that of its crystal class.

        >>> MagneticPointGroup("-3'm").crystal_system()
        <CrystalSystem.Trigonal: 'trigonal'>
        """
        return cast("CrystalSystem", self._call("key_crystal_system"))

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the group acts, those of its crystal class.

        >>> MagneticPointGroup("-3'm").lattice_systems()
        [<LatticeSystem.Hexagonal: 'hexagonal'>, <LatticeSystem.Rhombohedral: 'rhombohedral'>]
        """
        return cast("list[LatticeSystem]", self._call("key_lattice_systems"))

    def laue_class(self) -> CrystalClass:
        """The Laue class of its crystal class, the class with the inversion added.

        >>> MagneticPointGroup("-3'm").laue_class()
        <CrystalClass.Bar3M: '-3m'>
        """
        return cast("CrystalClass", self._call("key_laue_class"))
