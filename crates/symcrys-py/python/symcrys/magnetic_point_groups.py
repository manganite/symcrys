"""The 122 magnetic point groups: the white groups, which are the crystal classes, the grey groups,
which hold time reversal itself, and the black-and-white groups, in which it is combined with half
of the operations.

``32`` is here the white group of the crystal class ``32``, one symmetry that a magnetically ordered
crystal can have; a crystal without magnetic order has the grey group ``321'``.

Notes
-----
Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#magnetic-groups>.

Examples
--------
The magnetic groups of one crystal class, here ``-3m``, that of Cr₂O₃:

>>> from symcrys.crystal_classes import CrystalClass
>>> from symcrys.magnetic_point_groups import MagneticPointGroup
>>> cr2o3 = CrystalClass("-3m")
>>> for group in MagneticPointGroup:
...     if group.crystal_class() is cr2o3:
...         print(group, group.kind)
-3m White
-3m1' Grey
-3m' BlackWhite
-3'm' BlackWhite
-3'm BlackWhite

Paramagnetic Cr₂O₃ has the grey group, antiferromagnetic Cr₂O₃ the group ``-3'm'``, which allows a
linear magnetoelectric effect:

>>> [str(p) for p in MagneticPointGroup("-3'm'").allowed_properties()]
['magnetoelectric']
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._keys import _AxesQueryKey, _Key, _PointGroupKey
from symcrys._methods import _own_methods

if TYPE_CHECKING:
    from symcrys._keys import _S
    from symcrys._native import Setting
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

    Parameters
    ----------
    value : str
        A symbol of the group, read as for a `MagneticPointGroup`. A member of the class is given
        back as it is.

    Raises
    ------
    ParseError
        For a text that is no symbol of a black-and-white point group, that of a white or a grey
        group among them.
    TypeError
        For a value of another type, also a `MagneticPointGroup`, whose
        `MagneticPointGroup.black_white_point_group` gives the key.

    See Also
    --------
    MagneticPointGroup : All 122 magnetic point groups.

    Notes
    -----
    A member is named after the symbol as those of `MagneticPointGroup` are (``FourPOverMmmP`` for
    ``4'/mmm'``). ``<`` orders the groups from triclinic to cubic.

    Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#the-magnetic-groups-of-a-crystal-class>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-and-symbols>.

    Examples
    --------
    A group from its symbol, and its magnetic point group, of which the operations are asked:

    >>> from symcrys.magnetic_point_groups import BlackWhitePointGroup
    >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    >>> group = BlackWhitePointGroup("2'/m")
    >>> group
    <BlackWhitePointGroup.TwoPOverM: "2'/m">
    >>> magnetic = MagneticPointGroup.black_white(group)
    >>> for op in magnetic.standard_setting().operations():
    ...     print(op, op.has_time_reversal())
    x,y,z [u,v,w] False
    -x,y,-z [u,-v,w] True
    -x,-y,-z [-u,-v,-w] True
    x,-y,z [-u,v,-w] False

    The black-and-white groups of the crystal class ``mm2``:

    >>> for group in BlackWhitePointGroup:
    ...     if str(group.crystal_class()) == "mm2":
    ...         print(group)
    m'm'2
    2'm'm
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

        Returns
        -------
        CrystalClass
            The class. Its symbol is that of the group without the primes, but for ``2'm'm``,
            ``-4'm2'`` and ``-6'2m'``, whose classes are written for another orientation: ``mm2``,
            ``-42m`` and ``-6m2``.

        Examples
        --------
        The class of the group ``-3'm'`` of antiferromagnetic Cr₂O₃:

        >>> from symcrys.magnetic_point_groups import BlackWhitePointGroup
        >>> BlackWhitePointGroup("-3'm'").crystal_class()
        <CrystalClass.Bar3M: '-3m'>

        In ``2'm'm`` the twofold axis lies along a, in the symbol ``mm2`` of its class along c:

        >>> BlackWhitePointGroup("2'm'm").crystal_class()
        <CrystalClass.Mm2: 'mm2'>
        """
        return cast(
            "CrystalClass", _native.key_crystal_class(type(self).__name__, self._position())
        )


@_own_methods
class MagneticPointGroup(_PointGroupKey, _AxesQueryKey):
    """One of the 122 magnetic point groups: a white, a grey or a black-and-white group.

    - **A white group** is a crystal class, none of its operations combined with time reversal.
    - **A grey group** holds every operation of a class with and without time reversal, the symmetry
      of a crystal without magnetic order.
    - **In a black-and-white group** half of the operations of a class are combined with time
      reversal.

    Thus ``32`` is the white group, and a crystal of the class ``32`` without magnetic order has the
    grey group ``321'``. A group is also made from its kind (`white`, `grey`, `black_white`).

    Parameters
    ----------
    value : str
        A symbol of the group: the short or the full Hermann–Mauguin symbol, that of any of its
        settings, a spelling such as ``m'3m``, ``21'/m`` or ``1'``, or the Schoenflies symbol, such
        as ``D4h(D2h)`` or ``D4R``. A prime is also written ``’`` or ``′``, an overbar ``-`` before
        its digit, also over it or in LaTeX; white space may stand anywhere, and letters are in
        their own case. A member of the class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is no symbol of a magnetic point group, and for ``6̅`` alone, which is the
        class ``-3`` in Shubnikov's notation: write ``-6`` or ``-3``.
    TypeError
        For a value of another type, also a `CrystalClass`, of which `white` and `grey` make a
        group.

    See Also
    --------
    symcrys.crystal_classes.CrystalClass : The groups without time reversal.
    symcrys.Setting : A group in the orientation of its symbol,
        ``Setting(MagneticPointGroup, "m'm'm")``.

    Notes
    -----
    The key names the group, not the orientation in which its symbol was written: ``m'm'm`` is read
    as ``mm'm'``.

    A member is named after the symbol, with ``P`` for a prime, ``Bar`` for an overbar, ``Over`` for
    ``/`` and a first digit as a word (``FourPOverMmmP``). ``<`` orders the groups white, grey,
    black-and-white, each from triclinic to cubic.

    Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#the-magnetic-groups-of-a-crystal-class>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-and-symbols>.

    Examples
    --------
    A group from its symbol, here that of iron magnetized along the cube edge c. It allows a
    spontaneous magnetization:

    >>> from symcrys import MagneticTensorProperty
    >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    >>> iron = MagneticPointGroup("4/mm'm'")
    >>> iron.kind, iron.allows_property(MagneticTensorProperty.Ferromagnetic)
    ('BlackWhite', True)

    The grey group ``m-3m1'`` of the same iron above its Curie temperature does not:

    >>> paramagnetic = MagneticPointGroup("m-3m1'")
    >>> paramagnetic.allows_property(MagneticTensorProperty.Ferromagnetic)
    False

    Two orientations of one group, and its Schoenflies symbol:

    >>> MagneticPointGroup("m'm'm")
    <MagneticPointGroup.MmPMP: "mm'm'">
    >>> MagneticPointGroup("D2h(C2h)")
    <MagneticPointGroup.MmPMP: "mm'm'">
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

        Returns
        -------
        str
            One of these three.

        Examples
        --------
        The three kinds of the crystal class ``4``:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> [MagneticPointGroup(s).kind for s in ("4", "41'", "4'")]
        ['White', 'Grey', 'BlackWhite']
        """
        return _native.magnetic_point_group_kind(self._position())

    def settings(self: _S) -> list[Setting[_S]]:
        """The settings of the group, the standard setting first, in the order of their numbers.

        A **white** or a **grey** group has those of its crystal class (`CrystalClass.settings`).
        A **black-and-white** group has

        - if monoclinic, one for each unique axis, b, c and a;
        - if orthorhombic, one for each different orientation to the axes a, b, c: six for
          ``2'm'm``, one for ``m'm'm'``, three for the others;
        - if tetragonal, a second one in the axes a′ = a − b, b′ = a + b where it differs from the
          first;
        - if trigonal or hexagonal, a second one in the axes a′ = a − b, b′ = a + 2b where it
          differs from the first, and if trigonal, a last one on rhombohedral axes;
        - if triclinic or cubic, one.

        Returns
        -------
        list of Setting
            The settings, setting 1 first.

        See Also
        --------
        MagneticPointGroup.setting_with : The setting of a symbol or on given axes.

        Examples
        --------
        The group ``mm'm'`` of an orthorhombic ferromagnet. Its magnetic moment is normal to the one
        mirror plane without time reversal, thus along a, b or c:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> [s.symbol() for s in MagneticPointGroup("mm'm'").settings()]
        ["mm'm'", "m'mm'", "m'm'm"]

        The group ``4'/mmm'`` of antiferromagnetic MnF₂. The mirror planes with time reversal are
        normal to a + b and a − b in the first setting, to a and b in the second:

        >>> [s.symbol() for s in MagneticPointGroup("4'/mmm'").settings()]
        ["4'/mmm'", "4'/mm'm"]

        The grey group ``-3m1'`` has the three settings of its crystal class:

        >>> for setting in MagneticPointGroup("-3m1'").settings():
        ...     print(setting.symbol(), "on", setting.axes())
        -3m1' on hexagonal axes
        -31m1' on hexagonal axes
        -3m1' on rhombohedral axes
        """
        return cast("list[Setting[_S]]", self._call("key_settings"))

    @staticmethod
    def white(crystal_class: CrystalClass) -> MagneticPointGroup:
        """The white group of the crystal class `crystal_class`: its operations, none combined with
        time reversal.

        Parameters
        ----------
        crystal_class : CrystalClass
            The class.

        Returns
        -------
        MagneticPointGroup
            The group, whose symbol is that of the class.

        Raises
        ------
        TypeError
            For a value that is no `CrystalClass`.

        See Also
        --------
        MagneticPointGroup.grey : The group of a crystal without magnetic order.

        Examples
        --------
        The white group of the class ``mmm``:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> MagneticPointGroup.white(CrystalClass("mmm"))
        <MagneticPointGroup.Mmm: 'mmm'>
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_white(crystal_class))

    @staticmethod
    def grey(crystal_class: CrystalClass) -> MagneticPointGroup:
        """The grey group of the crystal class `crystal_class`: every operation of the class with
        and without time reversal, the symmetry of a crystal without magnetic order.

        Parameters
        ----------
        crystal_class : CrystalClass
            The class.

        Returns
        -------
        MagneticPointGroup
            The group, whose symbol is that of the class followed by ``1'``.

        Raises
        ------
        TypeError
            For a value that is no `CrystalClass`.

        See Also
        --------
        MagneticPointGroup.white : The group of the operations without time reversal.

        Examples
        --------
        Quartz, class ``32``, has no magnetic order. As a magnetic point group its symmetry is
        ``321'``, in which each of the six operations stands without and with time reversal:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> quartz = MagneticPointGroup.grey(CrystalClass("32"))
        >>> quartz, quartz.order()
        (<MagneticPointGroup.Three21P: "321'">, 12)
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_grey(crystal_class))

    @staticmethod
    def black_white(group: BlackWhitePointGroup) -> MagneticPointGroup:
        """The magnetic point group of the black-and-white point group `group`.

        Parameters
        ----------
        group : BlackWhitePointGroup
            The key of the group among the black-and-white ones.

        Returns
        -------
        MagneticPointGroup
            The same group, with the same symbol.

        Raises
        ------
        TypeError
            For a value that is no `BlackWhitePointGroup`.

        See Also
        --------
        MagneticPointGroup.black_white_point_group : The way back.

        Examples
        --------
        The magnetic point groups of the class ``222`` that are black-and-white:

        >>> from symcrys.magnetic_point_groups import BlackWhitePointGroup
        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> for group in BlackWhitePointGroup:
        ...     if str(group.crystal_class()) == "222":
        ...         print(repr(MagneticPointGroup.black_white(group)))
        <MagneticPointGroup.TwoP2P2: "2'2'2">
        """
        return cast("MagneticPointGroup", _native.magnetic_point_group_black_white(group))

    def crystal_class(self) -> CrystalClass:
        """The crystal class: the group with time reversal dropped from its operations, ``4/mmm``
        for ``4'/mmm'``.

        Returns
        -------
        CrystalClass
            The class.

        See Also
        --------
        symcrys.Setting.family_group_map : The class in the setting on the same axes, and its
            operations.
        symcrys.Setting.unitary_subgroup : The operations without time reversal.

        Examples
        --------
        A white, a grey and a black-and-white group of the class ``mm2``:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> for symbol in ("mm2", "mm21'", "m'm'2"):
        ...     group = MagneticPointGroup(symbol)
        ...     print(symbol, "belongs to", group.crystal_class())
        mm2 belongs to mm2
        mm21' belongs to mm2
        m'm'2 belongs to mm2
        """
        return cast("CrystalClass", self._call("key_crystal_class"))

    def black_white_point_group(self) -> BlackWhitePointGroup | None:
        """The key of a black-and-white group as a `BlackWhitePointGroup`; `None` for a white or a
        grey group.

        Returns
        -------
        BlackWhitePointGroup or None
            The key, or `None`.

        See Also
        --------
        MagneticPointGroup.black_white : The way back.

        Examples
        --------
        A black-and-white group and the grey group of the same class:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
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

        The class ``-3`` is written ``S6`` here, where `CrystalClass.schoenflies_symbol` writes
        ``C3i``.

        - **A white group** has that of its crystal class.
        - **A grey group** has the same with ``R`` added, ``D4R``.
        - **A black-and-white group** has that of its crystal class and, in brackets, that of the
          class of its operations without time reversal, ``D4h(D2h)``.

        Returns
        -------
        str
            The symbol, which `MagneticPointGroup` reads.

        Examples
        --------
        A white, a grey and a black-and-white group of the class ``-3m``. The operations of the last
        without time reversal form the class ``D3``, which is ``32``:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> for symbol in ("-3m", "-3m1'", "-3'm'"):
        ...     group = MagneticPointGroup(symbol)
        ...     print(symbol, "is", group.schoenflies_symbol())
        -3m is D3d
        -3m1' is D3dR
        -3'm' is D3d(D3)
        """
        return _native.key_schoenflies_symbol(type(self).__name__, self._position())

    def shubnikov_symbol(self) -> str:
        """The Shubnikov symbol, such as ``m·4̲:m`` for ``4'/mmm'``; the same in every setting.

        An underlined element is combined with time reversal; a grey group is its crystal class
        followed by ``·1̲``. An overbar marks a rotoreflection, not a rotoinversion as in a
        Hermann–Mauguin symbol: ``6̅`` is the class ``-3``. Underline and overbar are the combining
        characters U+0332 and U+0305 after their character.

        Returns
        -------
        str
            The symbol. A group is made from its Hermann–Mauguin or its Schoenflies symbol, not from
            this one.

        Examples
        --------
        A twofold rotation without time reversal, with it, and in the grey group:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> for symbol in ("2", "2'", "21'"):
        ...     print(symbol, "is", MagneticPointGroup(symbol).shubnikov_symbol())
        2 is 2
        2' is 2̲
        21' is 2·1̲
        """
        return _native.key_shubnikov_symbol(type(self).__name__, self._position())

    def allows_property(self, property: MagneticTensorProperty) -> bool:
        """Whether a crystal of the group can have the property `property`, time-even or time-odd,
        such as ferromagnetism: whether its symmetry leaves a component of the tensor of the
        property different from zero. It is the same in every setting.

        Parameters
        ----------
        property : MagneticTensorProperty
            The property. A `TensorProperty` is refused; ``MagneticTensorProperty(property)`` is its
            counterpart.

        Returns
        -------
        bool
            `True` where the symmetry allows it. How large it is, and whether a crystal shows it
            measurably, the symmetry does not say.

        Raises
        ------
        TypeError
            For a value that is no `MagneticTensorProperty`.

        See Also
        --------
        MagneticPointGroup.allowed_properties : All properties that the group allows.
        symcrys.Setting.tensor_form : The components of the tensor.

        Examples
        --------
        Antiferromagnetic Cr₂O₃, group ``-3'm'``, has a linear magnetoelectric effect, but its
        symmetry allows no magnetization:

        >>> from symcrys import MagneticTensorProperty
        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> cr2o3 = MagneticPointGroup("-3'm'")
        >>> cr2o3.allows_property(MagneticTensorProperty.Magnetoelectric)
        True
        >>> cr2o3.allows_property(MagneticTensorProperty.Ferromagnetic)
        False
        """
        return _native.key_allows_property(type(self).__name__, self._position(), property)

    def allowed_properties(self) -> list[MagneticTensorProperty]:
        """The tensor properties that a crystal of the group can have, in the order of
        `MagneticTensorProperty`.

        Returns
        -------
        list of MagneticTensorProperty
            The properties; the list may be empty. A grey group has none that is time-odd.

        See Also
        --------
        MagneticPointGroup.allows_property : Whether the group allows one of them.

        Examples
        --------
        The group ``4/mm'm'`` of iron magnetized along the cube edge c, the group ``4'/mmm'`` of
        antiferromagnetic MnF₂ and the grey group ``321'`` of quartz:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> for symbol in ("4/mm'm'", "4'/mmm'", "321'"):
        ...     properties = MagneticPointGroup(symbol).allowed_properties()
        ...     print(symbol, [str(p) for p in properties])
        4/mm'm' ['ferromagnetic', 'piezomagnetic']
        4'/mmm' ['piezomagnetic']
        321' ['gyrotropic', 'piezoelectric']
        """
        return cast(
            "list[MagneticTensorProperty]",
            _native.key_allowed_properties(type(self).__name__, self._position()),
        )

    def crystal_system(self) -> CrystalSystem:
        """The crystal system, that of its crystal class.

        Returns
        -------
        CrystalSystem
            The crystal system, the same in every setting.

        See Also
        --------
        symcrys.crystal_classes.CrystalClass.crystal_system : How the crystal system is found.

        Examples
        --------
        Iron is cubic without magnetic order. Magnetized along a cube edge it has the symmetry
        ``4/mm'm'``, which is tetragonal:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> for symbol in ("m-3m1'", "4/mm'm'"):
        ...     print(symbol, "is", MagneticPointGroup(symbol).crystal_system())
        m-3m1' is cubic
        4/mm'm' is tetragonal
        """
        return cast("CrystalSystem", self._call("key_crystal_system"))

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the group acts, those of its crystal class.

        Returns
        -------
        list of LatticeSystem
            Two for a trigonal group, one for every other.

        Examples
        --------
        The group ``-3'm'`` of Cr₂O₃, whose lattice is rhombohedral, acts on hexagonal lattices too:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> [str(s) for s in MagneticPointGroup("-3'm'").lattice_systems()]
        ['hexagonal', 'rhombohedral']
        """
        return cast("list[LatticeSystem]", self._call("key_lattice_systems"))

    def laue_class(self) -> CrystalClass:
        """The Laue class of its crystal class, the class with the inversion added.

        Returns
        -------
        CrystalClass
            A crystal class, not a magnetic point group.

        Examples
        --------
        The group ``4m'm'``, of the class ``4mm``:

        >>> from symcrys.magnetic_point_groups import MagneticPointGroup
        >>> MagneticPointGroup("4m'm'").laue_class()
        <CrystalClass.FourOverMmm: '4/mmm'>
        """
        return cast("CrystalClass", self._call("key_laue_class"))
