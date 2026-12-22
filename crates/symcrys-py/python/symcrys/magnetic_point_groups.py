"""The 122 magnetic point groups (ITC Vol. D Table 1.2.6.12, p. 66): the white groups, which are
the crystal classes, the grey groups, which hold time reversal itself, and the black-and-white
groups, in which it is combined with half of the operations.

A key reads as the module of its family reads it: ``32`` is the white group of the crystal class
``32``, and a crystal without magnetic order has the grey group ``321'``.

The crate's module ``magnetic_point_groups``: <https://docs.rs/symcrys/latest/symcrys/magnetic_point_groups/index.html>.

>>> from symcrys.magnetic_point_groups import MagneticPointGroup
>>> MagneticPointGroup("32")
<MagneticPointGroup.Three2: '32'>
>>> MagneticPointGroup("321'")
<MagneticPointGroup.Three21P: "321'">
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._keys import _Key, _PointGroupKey

if TYPE_CHECKING:
    from symcrys._native import Setting
    from symcrys._vocabulary import MagneticTensorProperty
    from symcrys.crystal_classes import CrystalClass, CrystalSystem
    from symcrys.lattices import AxialSystem, LatticeSystem, UniqueAxis

__all__ = [
    "BlackWhitePointGroup",
    "BlackWhitePointGroupSymbol",
    "MagneticPointGroup",
    "MagneticPointGroupSymbol",
]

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


class BlackWhitePointGroup(_Key):
    """A black-and-white point group: one of the 58 magnetic point groups of type III, in which
    time reversal is combined with half of the operations. A member is named after the short
    Hermann–Mauguin symbol of the group, a prime written ``P``, and its value is that symbol; the
    class makes the member from any text that the crate reads as such a group, and ``str()``
    writes its symbol.

    The crate's ``BlackWhitePointGroup``: <https://docs.rs/symcrys/latest/symcrys/magnetic_point_groups/enum.BlackWhitePointGroup.html>.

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
        """The crystal class of the group, its operations without time reversal.

        >>> BlackWhitePointGroup("4'/mmm'").crystal_class()
        <CrystalClass.FourOverMmm: '4/mmm'>
        """
        return cast(
            "CrystalClass", _native.key_crystal_class(type(self).__name__, self._position())
        )


class MagneticPointGroup(_PointGroupKey):
    """A magnetic point group: one of the 122 groups of type I, II or III (ITC Vol. D Table
    1.2.6.12, p. 66), in the order white, grey, black-and-white, each in the order of its key. A
    member is named after the short symbol of the group, a prime written ``P``, and its value is
    that symbol; the class makes the member from any text that the crate reads as a magnetic
    point group, and ``str()`` writes its symbol.

    The crate's ``MagneticPointGroup``: <https://docs.rs/symcrys/latest/symcrys/magnetic_point_groups/enum.MagneticPointGroup.html>.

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
        """The variant of the group, which a ``match`` reads: ``"White"``, ``"Grey"`` or
        ``"BlackWhite"`` (types I, II and III, ITA 2016 § 3.6.2.1, p. 852).

        >>> MagneticPointGroup("4'").kind, MagneticPointGroup("41'").kind
        ('BlackWhite', 'Grey')
        """
        return _native.magnetic_point_group_kind(self._position())

    @staticmethod
    def white(crystal_class: CrystalClass) -> MagneticPointGroup:
        """The white group of the crystal class `crystal_class`: its operations, none with time
        reversal (type I).

        Raises `TypeError` for a value that is no member of `CrystalClass`.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> MagneticPointGroup.white(CrystalClass.Mmm)
        <MagneticPointGroup.Mmm: 'mmm'>
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_white(crystal_class))

    @staticmethod
    def grey(crystal_class: CrystalClass) -> MagneticPointGroup:
        """The grey group of the crystal class `crystal_class`: every operation of the class, with
        and without time reversal (type II), the symmetry of a crystal without magnetic order (ITC
        Vol. D eq. (1.5.2.1), p. 110).

        Raises `TypeError` for a value that is no member of `CrystalClass`.

        >>> from symcrys.crystal_classes import CrystalClass
        >>> MagneticPointGroup.grey(CrystalClass.Four22)
        <MagneticPointGroup.Four221P: "4221'">
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_grey(crystal_class))

    @staticmethod
    def black_white(group: BlackWhitePointGroup) -> MagneticPointGroup:
        """The magnetic point group of the black-and-white point group `group` (type III), the
        inverse of `black_white_point_group`.

        Raises `TypeError` for a value that is no member of `BlackWhitePointGroup`.

        >>> MagneticPointGroup.black_white(BlackWhitePointGroup.TwoP)
        <MagneticPointGroup.TwoP: "2'">
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_black_white(group))

    def crystal_class(self) -> CrystalClass:
        """The crystal class of the group, its operations without time reversal: the class of a
        white or a grey group, of a black-and-white group the class whose operations it combines
        with time reversal.

        >>> MagneticPointGroup("m'm'2").crystal_class()
        <CrystalClass.Mm2: 'mm2'>
        """
        return cast("CrystalClass", self._call("key_crystal_class"))

    def black_white_point_group(self) -> BlackWhitePointGroup | None:
        """The key of a black-and-white group, a member of `BlackWhitePointGroup`; `None` for a
        white or a grey group. The inverse of `black_white`.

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
        """The Schoenflies symbol, subscripts written inline, as ITC Vol. D writes it: that of the
        class for a white group (``S6`` for ``-3``); ``GR`` for a grey group (``D4R``, Table
        1.5.2.1, p. 110); ``G(H)`` for a black-and-white group, H the class of the operations
        without time reversal (Table 1.5.2.3, pp. 111–112). It names no orientation.

        >>> MagneticPointGroup("4'/mmm'").schoenflies_symbol()
        'D4h(D2h)'
        """
        return _native.key_schoenflies_symbol(type(self).__name__, self._position())

    def shubnikov_symbol(self) -> str:
        """The Shubnikov symbol of ITC Vol. D Table 1.5.2.3 (pp. 111–112), as print shows it: the
        overbar, a rotoreflection, as the combining overbar U+0305 and the underline, an element
        combined with time reversal, as the combining low line U+0332, each after its character,
        ``·`` for the centred dot; of a grey group its class, a centred dot and an underlined 1. It
        names no orientation.

        >>> MagneticPointGroup("2'").shubnikov_symbol()
        '2̲'
        """
        return _native.key_shubnikov_symbol(type(self).__name__, self._position())

    def allows_property(self, property: MagneticTensorProperty) -> bool:
        """Whether the group allows the tensor property `property`, a member of
        `MagneticTensorProperty`: a non-zero tensor of its specification, a time-odd one changing
        sign under an operation with time reversal. It does not depend on the setting.

        Raises `TypeError` for a property that is no member of `MagneticTensorProperty`.

        >>> from symcrys import MagneticTensorProperty
        >>> MagneticPointGroup("4/mm'm'").allows_property(MagneticTensorProperty.Ferromagnetic)
        True
        """
        return _native.key_allows_property(type(self).__name__, self._position(), property)

    def allowed_properties(self) -> list[MagneticTensorProperty]:
        """The tensor properties the group allows, in the order of the members of
        `MagneticTensorProperty`.

        >>> [str(p) for p in MagneticPointGroup("m'm'm").allowed_properties()]
        ['ferromagnetic', 'piezomagnetic']
        """
        return cast(
            "list[MagneticTensorProperty]",
            _native.key_allowed_properties(type(self).__name__, self._position()),
        )

    def setting_with(
        self,
        *,
        symbol: str | None = None,
        axes: AxialSystem | None = None,
        unique_axis: UniqueAxis | None = None,
    ) -> Setting[MagneticPointGroup]:
        """The setting that the criteria given select, each optional: the settings `symbol` names
        (the key, the short or the full symbol of a setting, without a qualifier), and the `axes`
        of a trigonal setting or the `unique_axis` of a monoclinic one; of the settings that meet
        them the only one, or the standard setting where several do. Without criteria, the standard
        setting.

        Raises `InvalidInputError` for a criterion that does not apply to the group or that no
        setting meets, `ParseError` for a symbol of no setting of the group, `AmbiguousError` for
        one of several settings none of which is the standard setting, and `TypeError` for a
        criterion of another type.

        >>> from symcrys.lattices import AxialSystem, UniqueAxis
        >>> MagneticPointGroup("32'").setting_with(axes=AxialSystem.Rhombohedral).axes()
        <AxialSystem.Rhombohedral: 'rhombohedral axes'>
        >>> MagneticPointGroup("2'/m").setting_with(unique_axis=UniqueAxis.C).full_symbol()
        "1 1 2'/m"
        """
        return cast(
            "Setting[MagneticPointGroup]",
            _native.key_setting_with(
                type(self).__name__, self._position(), symbol, axes, unique_axis
            ),
        )

    def crystal_system(self) -> CrystalSystem:
        """The crystal system, that of its crystal class.

        >>> MagneticPointGroup("-3'm").crystal_system()
        <CrystalSystem.Trigonal: 'Trigonal'>
        """
        return cast("CrystalSystem", self._call("key_crystal_system"))

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the group acts, those of its crystal class.

        >>> MagneticPointGroup("-3'm").lattice_systems()
        [<LatticeSystem.Hexagonal: 'Hexagonal'>, <LatticeSystem.Rhombohedral: 'Rhombohedral'>]
        """
        return cast("list[LatticeSystem]", self._call("key_lattice_systems"))

    def laue_class(self) -> CrystalClass:
        """The Laue class of its crystal class, a crystal class (ITA 2016 § 3.2.1.1, p. 720).

        >>> MagneticPointGroup("-3'm").laue_class()
        <CrystalClass.Bar3M: '-3m'>
        """
        return cast("CrystalClass", self._call("key_laue_class"))
