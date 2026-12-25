"""The 32 crystal classes, the crystallographic point groups of space, with what classifies them:
the crystal systems, the crystal families and the types of crystal form.

Notes
-----
Guide: <https://manganite.github.io/symcrys/point-groups.html>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

Examples
--------
The crystal class of quartz from its symbol, with its crystal system:

>>> from symcrys.crystal_classes import CrystalClass
>>> quartz = CrystalClass("32")
>>> quartz.crystal_system()
<CrystalSystem.Trigonal: 'trigonal'>

The types of its crystal forms, each with the indices of a face. The common faces of a quartz
crystal are those of the hexagonal prism and of rhombohedra:

>>> for form in quartz.standard_setting().crystal_forms():
...     print(form.miller_indices(), form.form_type())
h,k,i,l trigonal trapezohedron
h,k,i,0 ditrigonal prism
h,h,-2h,l trigonal dipyramid
h,0,-h,l rhombohedron
1,0,-1,0 hexagonal prism
1,1,-2,0 trigonal prism
0,0,0,1 pinacoid
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING, Literal, TypeAlias, cast, final

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written
from symcrys._keys import _AxesQueryKey, _PlainPointGroupKey
from symcrys._methods import _own_methods
from symcrys._variants import _nest, _Variant

if TYPE_CHECKING:
    from symcrys._keys import _S
    from symcrys._native import Setting
    from symcrys._vocabulary import TensorProperty
    from symcrys.lattices import LatticeSystem

__all__ = [
    "CrystalClass",
    "CrystalClassSymbol",
    "CrystalFamily",
    "CrystalFormType",
    "CrystalSystem",
    "Eigensymmetry",
    "HhlCondition",
]

#: The symbols of the members of `CrystalClass`, for the annotations of a caller.
CrystalClassSymbol: TypeAlias = (
    Literal["1"] | Literal["-1"] | Literal["2"] | Literal["m"] | Literal["2/m"] | Literal["222"]
    | Literal["mm2"] | Literal["mmm"] | Literal["4"] | Literal["-4"] | Literal["4/m"]
    | Literal["422"] | Literal["4mm"] | Literal["-42m"] | Literal["4/mmm"] | Literal["3"]
    | Literal["-3"] | Literal["32"] | Literal["3m"] | Literal["-3m"] | Literal["6"] | Literal["-6"]
    | Literal["6/m"] | Literal["622"] | Literal["6mm"] | Literal["-6m2"] | Literal["6/mmm"]
    | Literal["23"] | Literal["m-3"] | Literal["432"] | Literal["-43m"] | Literal["m-3m"]
)


@_own_methods
class CrystalClass(_PlainPointGroupKey, _AxesQueryKey):
    """One of the 32 crystal classes, the crystallographic point groups of space.

    It names the class, not its orientation: ``-6m2`` and ``-62m`` are one class. Operations,
    positions, crystal forms and tensors are asked of one of its settings (`standard_setting`,
    `settings`).

    Parameters
    ----------
    value : str
        A symbol of the class: the short or the full Hermann–Mauguin symbol (``4/mmm``,
        ``4/m 2/m 2/m``), that of any of its settings (``-62m``), a spelling such as ``m3m`` for
        ``m-3m``, or the Schoenflies symbol, such as ``D4h`` (``S6`` and ``C3i`` are both ``-3``).
        An overbar is written ``-`` before its digit, also over it (``3̅``) or in LaTeX; white space
        may stand anywhere, and letters are in their own case. A member of the class is given back
        as it is.

    Raises
    ------
    ParseError
        For a text that is no symbol of a crystal class, and for ``6̅`` alone, which is the class
        ``-3`` in Shubnikov's notation: write ``-6`` or ``-3``.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.magnetic_point_groups.MagneticPointGroup : The groups of a crystal with magnetic order.

    Notes
    -----
    A member is named after the symbol, with ``Bar`` for an overbar, ``Over`` for ``/`` and a first
    digit as a word (``Bar42M``, ``FourOverMmm``). ``<`` orders the classes from triclinic to cubic.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-and-symbols>.

    Examples
    --------
    A class from its short symbol, and the same class from its full and its Schoenflies symbol:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> CrystalClass("4/mmm")
    <CrystalClass.FourOverMmm: '4/mmm'>
    >>> CrystalClass("4/m 2/m 2/m") is CrystalClass("D4h")
    True

    The older spelling ``m3m`` of the class of the cube, which is written ``m-3m``:

    >>> str(CrystalClass("m3m"))
    'm-3m'

    The symbols ``321`` and ``312`` tell two orientations of one class:

    >>> CrystalClass("321") is CrystalClass("312")
    True

    The class lists its members, here those that are polar:

    >>> [str(c) for c in CrystalClass if c.is_polar()]
    ['1', '2', 'm', 'mm2', '4', '4mm', '3', '3m', '6', '6mm']
    """

    _value_: CrystalClassSymbol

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

    def settings(self: _S) -> list[Setting[_S]]:
        """The settings of the group, the standard setting first, in the order of their numbers.

        - **A monoclinic class** has one for each unique axis, b, c and a.
        - ``mm2`` has one for each direction of the twofold axis, c, a and b.
        - ``-42m`` and ``-6m2`` have a second orientation, ``-4m2`` and ``-62m``.
        - **A trigonal class** has one on rhombohedral axes, the last, after those on hexagonal
          axes: two for ``32``, ``3m`` and ``-3m`` (``321``, ``312``), one for ``3`` and ``-3``.
        - **Every other class** has one.

        Returns
        -------
        list of Setting
            The settings, setting 1 first.

        See Also
        --------
        CrystalClass.setting_with : The setting of a symbol or on given axes.

        Examples
        --------
        The three settings of ``-3m``, two orientations on hexagonal axes and one setting on
        rhombohedral axes:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> for setting in CrystalClass("-3m").settings():
        ...     print(setting.full_symbol(), "on", setting.axes())
        -3 2/m 1 on hexagonal axes
        -3 1 2/m on hexagonal axes
        -3 2/m on rhombohedral axes

        The class ``mm2`` with its twofold axis along c, a and b:

        >>> [setting.symbol() for setting in CrystalClass("mm2").settings()]
        ['mm2', '2mm', 'm2m']

        A cubic class has one setting:

        >>> [str(setting) for setting in CrystalClass("m-3m").settings()]
        ['4/m -3 2/m']
        """
        return cast("list[Setting[_S]]", self._call("key_settings"))

    def schoenflies_symbol(self) -> str:
        """The Schoenflies symbol, such as ``D2d``, its subscripts written on the line; the same in
        every setting. That of ``-3`` is ``C3i``, which is also written ``S6``.

        Returns
        -------
        str
            The symbol, which `CrystalClass` reads.

        Examples
        --------
        The class ``-43m`` of the zinc blende structure, the symmetry of a tetrahedron:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass("-43m").schoenflies_symbol()
        'Td'

        ``S6`` is read, and written ``C3i``:

        >>> CrystalClass("S6").schoenflies_symbol()
        'C3i'
        """
        return _native.key_schoenflies_symbol(type(self).__name__, self._position())

    def shubnikov_symbol(self) -> str:
        """The Shubnikov symbol, such as ``m·2:m`` for ``mmm``; the same in every setting.

        An overbar marks a rotoreflection, not a rotoinversion as in a Hermann–Mauguin symbol:
        ``6̅`` is the class ``-3``. It is the combining character U+0305 after its digit.

        Returns
        -------
        str
            The symbol. A class is made from its Hermann–Mauguin or its Schoenflies symbol, not from
            this one.

        Examples
        --------
        The class ``mmm``, with mirror planes normal to each other:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> CrystalClass("mmm").shubnikov_symbol()
        'm·2:m'

        The class ``-3`` as a sixfold rotoreflection axis:

        >>> CrystalClass("-3").shubnikov_symbol()
        '6̅'
        """
        return _native.key_shubnikov_symbol(type(self).__name__, self._position())

    def allows_property(self, property: TensorProperty) -> bool:
        """Whether a crystal of the class can have the property `property`, such as
        piezoelectricity: whether its symmetry leaves a component of the tensor of the property
        different from zero. It is the same in every setting.

        Parameters
        ----------
        property : TensorProperty
            The property.

        Returns
        -------
        bool
            `True` where the symmetry allows it. How large it is, and whether a crystal shows it
            measurably, the symmetry does not say.

        Raises
        ------
        TypeError
            For a value that is no `TensorProperty`.

        See Also
        --------
        CrystalClass.allowed_properties : All properties that the class allows.
        symcrys.Setting.tensor_form : The components of the tensor.

        Examples
        --------
        Quartz, class ``32``, is piezoelectric, but cannot be pyroelectric:

        >>> from symcrys import TensorProperty
        >>> from symcrys.crystal_classes import CrystalClass
        >>> quartz = CrystalClass("32")
        >>> quartz.allows_property(TensorProperty.Piezoelectric)
        True
        >>> quartz.allows_property(TensorProperty.Pyroelectric)
        False
        """
        return _native.key_allows_property(type(self).__name__, self._position(), property)

    def allowed_properties(self) -> list[TensorProperty]:
        """The tensor properties that a crystal of the class can have, in the order of
        `TensorProperty`.

        Returns
        -------
        list of TensorProperty
            The properties; the list may be empty.

        See Also
        --------
        CrystalClass.allows_property : Whether the class allows one of them.

        Examples
        --------
        Tetragonal BaTiO₃, class ``4mm``, can be pyroelectric and piezoelectric, quartz, class
        ``32``, gyrotropic (optically active) and piezoelectric:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> for symbol in ("4mm", "32"):
        ...     properties = CrystalClass(symbol).allowed_properties()
        ...     print(symbol, [str(p) for p in properties])
        4mm ['pyroelectric', 'piezoelectric']
        32 ['gyrotropic', 'piezoelectric']

        The class ``m-3m`` of rock salt allows none of them:

        >>> CrystalClass("m-3m").allowed_properties()
        []
        """
        return cast(
            "list[TensorProperty]",
            _native.key_allowed_properties(type(self).__name__, self._position()),
        )

    def crystal_system(self) -> CrystalSystem:
        """The crystal system: cubic with more than one threefold axis, hexagonal with a sixfold
        one, trigonal with one threefold axis, tetragonal with a fourfold one, orthorhombic with
        three twofold axes, monoclinic with one, triclinic otherwise.

        An axis of rotoinversion counts as one of rotation, and the normal of a mirror plane as a
        twofold axis.

        Returns
        -------
        CrystalSystem
            The crystal system, the same in every setting.

        See Also
        --------
        CrystalClass.lattice_systems : The lattices on which the class acts.

        Examples
        --------
        Quartz, class ``32``, and calcite, class ``-3m``, are trigonal, though quartz has a
        hexagonal lattice and calcite a rhombohedral one:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> for symbol in ("32", "-3m"):
        ...     print(symbol, "is", CrystalClass(symbol).crystal_system())
        32 is trigonal
        -3m is trigonal

        ``-6`` counts as a sixfold axis, and the two mirror planes of ``mm2`` with its twofold axis
        as three twofold axes:

        >>> for symbol in ("-6", "mm2"):
        ...     print(symbol, "is", CrystalClass(symbol).crystal_system())
        -6 is hexagonal
        mm2 is orthorhombic
        """
        return cast(
            "CrystalSystem", _native.key_crystal_system(type(self).__name__, self._position())
        )

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the class acts, the same in every setting: the
        hexagonal and the rhombohedral one for a trigonal class, that of its crystal system for
        every other.

        Returns
        -------
        list of LatticeSystem
            One or two lattice systems.

        See Also
        --------
        CrystalClass.crystal_system : The crystal system of the class.

        Examples
        --------
        A trigonal crystal can have a hexagonal lattice, as quartz has, or a rhombohedral one, as
        calcite has:

        >>> from symcrys.crystal_classes import CrystalClass
        >>> [str(s) for s in CrystalClass("-3m").lattice_systems()]
        ['hexagonal', 'rhombohedral']

        A crystal of a class with a sixfold axis has a hexagonal lattice:

        >>> [str(s) for s in CrystalClass("6/mmm").lattice_systems()]
        ['hexagonal']
        """
        return cast(
            "list[LatticeSystem]",
            _native.key_lattice_systems(type(self).__name__, self._position()),
        )


class CrystalSystem(_Written, _Read, _Ordered):
    """A crystal system of space: the crystal classes that act on the same kinds of lattices.

    It belongs to a class, not to the axes or to the lattice of a crystal: ``-3m`` is trigonal on
    hexagonal axes and on a hexagonal lattice too. `CrystalClass.crystal_system` gives the crystal
    system of a class.

    Parameters
    ----------
    value : str
        The name of the crystal system, in any case and with white space around it; ``anorthic`` is
        read as triclinic. A member of the class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is none of its names, such as ``rhombohedral``, the name of a lattice
        system.
    TypeError
        For a value of another type.

    See Also
    --------
    CrystalFamily : The crystal systems whose classes share a lattice system.
    symcrys.lattices.LatticeSystem : The classification of the lattices.

    Notes
    -----
    ``str()`` writes the name in lower case. ``<`` orders the crystal systems from triclinic to
    cubic.

    Guide: <https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    A crystal system from its name:

    >>> from symcrys.crystal_classes import CrystalClass, CrystalSystem
    >>> CrystalSystem("Cubic")
    <CrystalSystem.Cubic: 'cubic'>

    The classes of the trigonal crystal system:

    >>> trigonal = CrystalSystem("trigonal")
    >>> [str(c) for c in CrystalClass if c.crystal_system() is trigonal]
    ['3', '-3', '32', '3m', '-3m']
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Triclinic = "triclinic"
    Monoclinic = "monoclinic"
    Orthorhombic = "orthorhombic"
    Tetragonal = "tetragonal"
    Trigonal = "trigonal"
    Hexagonal = "hexagonal"
    Cubic = "cubic"

    def crystal_family(self) -> CrystalFamily:
        """The crystal family: the hexagonal one for the trigonal and the hexagonal crystal system,
        the one of the same name for every other.

        Returns
        -------
        CrystalFamily
            The crystal family.

        Examples
        --------
        Seven crystal systems, but six crystal families:

        >>> from symcrys.crystal_classes import CrystalSystem
        >>> for system in CrystalSystem:
        ...     print(system, "belongs to", system.crystal_family())
        triclinic belongs to triclinic
        monoclinic belongs to monoclinic
        orthorhombic belongs to orthorhombic
        tetragonal belongs to tetragonal
        trigonal belongs to hexagonal
        hexagonal belongs to hexagonal
        cubic belongs to cubic
        """
        return cast("CrystalFamily", _native.crystal_system_crystal_family(self.name))

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the classes of the system act: the hexagonal and
        the rhombohedral one for the trigonal crystal system, the one of the same name for every
        other.

        Returns
        -------
        list of LatticeSystem
            One or two lattice systems.

        Examples
        --------
        The trigonal crystal system is the only one with two:

        >>> from symcrys.crystal_classes import CrystalSystem
        >>> [str(s) for s in CrystalSystem.Trigonal.lattice_systems()]
        ['hexagonal', 'rhombohedral']
        >>> [str(s) for s in CrystalSystem.Cubic.lattice_systems()]
        ['cubic']
        """
        return cast("list[LatticeSystem]", _native.crystal_system_lattice_systems(self.name))


class CrystalFamily(_Written, _Read, _Ordered):
    """A crystal family of space: the crystal systems whose classes share a lattice system.

    The trigonal and the hexagonal crystal system form the hexagonal crystal family, since trigonal
    and hexagonal crystals can both have a hexagonal lattice; every other crystal family is one
    crystal system.

    Parameters
    ----------
    value : str
        The name of the crystal family, in any case and with white space around it; ``anorthic`` is
        read as triclinic. A member of the class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is none of its names, such as ``trigonal``, the name of a crystal system.
    TypeError
        For a value of another type.

    See Also
    --------
    CrystalSystem.crystal_family : The crystal family of a crystal system.

    Notes
    -----
    ``str()`` writes the name in lower case. ``<`` orders the crystal families from triclinic to
    cubic.

    Guide: <https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    A crystal family from its name, here the second name of the triclinic one:

    >>> from symcrys.crystal_classes import CrystalFamily, CrystalSystem
    >>> CrystalFamily("anorthic")
    <CrystalFamily.Triclinic: 'triclinic'>

    The crystal systems of the hexagonal crystal family:

    >>> hexagonal = CrystalFamily("hexagonal")
    >>> [str(s) for s in CrystalSystem if s.crystal_family() is hexagonal]
    ['trigonal', 'hexagonal']
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Triclinic = "triclinic"
    Monoclinic = "monoclinic"
    Orthorhombic = "orthorhombic"
    Tetragonal = "tetragonal"
    Hexagonal = "hexagonal"
    Cubic = "cubic"

    def symbol(self) -> str:
        """The symbol, ``a``, ``m``, ``o``, ``t``, ``h`` or ``c``, with which the symbols of its
        Bravais lattices begin.

        Returns
        -------
        str
            One letter in lower case, that of the triclinic crystal family ``a`` for anorthic.

        See Also
        --------
        symcrys.lattices.BravaisLattice : The Bravais lattices of space.

        Examples
        --------
        The Bravais lattices of the cubic crystal family have symbols that begin with ``c``:

        >>> from symcrys.crystal_classes import CrystalFamily
        >>> from symcrys.lattices import BravaisLattice
        >>> CrystalFamily("cubic").symbol()
        'c'
        >>> [str(b) for b in BravaisLattice if str(b).startswith("c")]
        ['cP', 'cI', 'cF']
        """
        return _native.crystal_family_symbol(self.name)


class CrystalFormType(_Written, _Read, _Ordered):
    """One of the 47 types of crystal form, such as the cube or the tetragonal prism: the figure
    formed by all the faces that the operations of a crystal class make from one face.

    Parameters
    ----------
    value : str
        One of the names of the type, in any case and with white space around it. Between its words
        a space and a hyphen are read alike (``tetragonal-prism``, ``rhomb dodecahedron``). Several
        names are read for one type (``cube``, ``hexahedron``), and `names` lists them, but for
        ``pentagon-icositetrahedron``, read as pentagon-trioctahedron. A member of the class is
        given back as it is.

    Raises
    ------
    ParseError
        For a text that is none of its names.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.CrystalForm : A crystal form of a class, with its faces.

    Notes
    -----
    The literature has different names for the types. ``str()`` writes the first of those that the
    International Tables give. The sphenoid and the dome are one type here, as there; others count
    them as two and have 48 types.

    ``<`` orders the types from those of triclinic to those of cubic crystals.

    Guide: <https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#crystal-forms>.

    Examples
    --------
    A type from its name, and from another name for it:

    >>> from symcrys.crystal_classes import CrystalClass, CrystalFormType
    >>> CrystalFormType("tetragonal prism")
    <CrystalFormType.TetragonalPrism: 'tetragonal prism'>
    >>> CrystalFormType("hexahedron")
    <CrystalFormType.Cube: 'cube'>

    The types that occur in the class ``m-3m``, from the general form {hkl} to the cube {100}. A
    form {hhl} is of the first of its two types for ``|h| < |l|``, of the second for ``|h| > |l|``:

    >>> cubic = CrystalClass("m-3m").standard_setting()
    >>> for form in cubic.crystal_forms():
    ...     print(form.miller_indices(), form.form_type())
    h,k,l hexaoctahedron
    h,h,l tetragon-trioctahedron
    h,h,l trigon-trioctahedron
    0,k,l tetrahexahedron
    0,1,1 rhomb-dodecahedron
    1,1,1 octahedron
    1,0,0 cube
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Pedion = "pedion"
    Pinacoid = "pinacoid"
    Sphenoid = "sphenoid"
    RhombicDisphenoid = "rhombic disphenoid"
    RhombicPyramid = "rhombic pyramid"
    RhombicPrism = "rhombic prism"
    RhombicDipyramid = "rhombic dipyramid"
    TetragonalPyramid = "tetragonal pyramid"
    TetragonalDisphenoid = "tetragonal disphenoid"
    TetragonalPrism = "tetragonal prism"
    TetragonalTrapezohedron = "tetragonal trapezohedron"
    DitetragonalPyramid = "ditetragonal pyramid"
    TetragonalScalenohedron = "tetragonal scalenohedron"
    TetragonalDipyramid = "tetragonal dipyramid"
    DitetragonalPrism = "ditetragonal prism"
    DitetragonalDipyramid = "ditetragonal dipyramid"
    TrigonalPyramid = "trigonal pyramid"
    TrigonalPrism = "trigonal prism"
    TrigonalTrapezohedron = "trigonal trapezohedron"
    DitrigonalPyramid = "ditrigonal pyramid"
    Rhombohedron = "rhombohedron"
    DitrigonalPrism = "ditrigonal prism"
    HexagonalPyramid = "hexagonal pyramid"
    TrigonalDipyramid = "trigonal dipyramid"
    HexagonalPrism = "hexagonal prism"
    DitrigonalScalenohedron = "ditrigonal scalenohedron"
    HexagonalTrapezohedron = "hexagonal trapezohedron"
    DihexagonalPyramid = "dihexagonal pyramid"
    DitrigonalDipyramid = "ditrigonal dipyramid"
    DihexagonalPrism = "dihexagonal prism"
    HexagonalDipyramid = "hexagonal dipyramid"
    DihexagonalDipyramid = "dihexagonal dipyramid"
    Tetrahedron = "tetrahedron"
    Cube = "cube"
    Octahedron = "octahedron"
    PentagonTritetrahedron = "pentagon-tritetrahedron"
    PentagonDodecahedron = "pentagon-dodecahedron"
    TetragonTritetrahedron = "tetragon-tritetrahedron"
    TrigonTritetrahedron = "trigon-tritetrahedron"
    RhombDodecahedron = "rhomb-dodecahedron"
    Didodecahedron = "didodecahedron"
    TrigonTrioctahedron = "trigon-trioctahedron"
    TetragonTrioctahedron = "tetragon-trioctahedron"
    PentagonTrioctahedron = "pentagon-trioctahedron"
    Hexatetrahedron = "hexatetrahedron"
    Tetrahexahedron = "tetrahexahedron"
    Hexaoctahedron = "hexaoctahedron"

    def names(self) -> list[str]:
        """The English names of the type, in lower case, first the one that ``str()`` writes.

        Returns
        -------
        list of str
            One name or more, each read by `CrystalFormType`.

        Examples
        --------
        The pentagon-dodecahedron is also named after pyrite, on whose crystals it is common:

        >>> from symcrys.crystal_classes import CrystalFormType
        >>> CrystalFormType("pentagon-dodecahedron").names()
        ['pentagon-dodecahedron', 'dihexahedron', 'pyritohedron']
        """
        return _native.crystal_form_type_names(self.name)

    def faces(self) -> int:
        """The number of faces of a form of the type.

        Returns
        -------
        int
            The number, from 1 for the pedion to 48 for the hexaoctahedron.

        Examples
        --------
        The six faces of a cube enclose it. A prism has its side faces only, since the faces that
        would close it are another form, a pinacoid:

        >>> from symcrys.crystal_classes import CrystalFormType
        >>> CrystalFormType("cube").faces()
        6
        >>> CrystalFormType("tetragonal prism").faces()
        4
        """
        return _native.crystal_form_type_faces(self.name)

    def eigensymmetry(self) -> Eigensymmetry:
        """The symmetry of a form of the type as a figure of its own, which can be higher than that
        of the crystal: ``m-3m`` for the cube, also in a crystal of the class ``23``.

        Returns
        -------
        Eigensymmetry
            The crystal class of the figure, or for the pedion and the pinacoid the symmetry of a
            cone or a cylinder.

        Examples
        --------
        Pyrite, class ``m-3``, has cubes and pentagon-dodecahedra. The first has a higher symmetry
        than the crystal, the second the same:

        >>> from symcrys.crystal_classes import CrystalFormType
        >>> for name in ("cube", "pentagon-dodecahedron"):
        ...     print(name, CrystalFormType(name).eigensymmetry())
        cube m-3m
        pentagon-dodecahedron m-3

        A single face, a pedion, has the symmetry of a cone about its normal:

        >>> str(CrystalFormType("pedion").eigensymmetry())
        '∞m'
        """
        return _native.crystal_form_type_eigensymmetry(self.name)

    def hhl_condition(self) -> HhlCondition | None:
        """The condition on the indices of a cubic form ``{hhl}`` that tells the type from another
        with as many faces and the same symmetry; `None` for all types but the trigon- and the
        tetragon-trioctahedron, the trigon- and the tetragon-tritetrahedron.

        Returns
        -------
        HhlCondition or None
            The condition, or `None`.

        Examples
        --------
        Garnet, class ``m-3m``, often has the form {112}, a tetragon-trioctahedron, since
        ``|h| < |l|``:

        >>> from symcrys.crystal_classes import CrystalFormType
        >>> garnet = CrystalFormType("tetragon-trioctahedron")
        >>> str(garnet.hhl_condition())
        '|h|<|l|'

        The cube {100} is no form {hhl} with h and l different from zero, and its type has no
        condition:

        >>> CrystalFormType("cube").hhl_condition() is None
        True
        """
        return cast(
            "HhlCondition | None", _native.crystal_form_type_hhl_condition(self.name)
        )


class HhlCondition(_Written, _Read):
    """The condition on the indices of a cubic form ``{hhl}`` that decides between two types:
    ``|h| < |l|`` or ``|h| > |l|``.

    In the class ``m-3m``, ``{hhl}`` is a tetragon-trioctahedron for ``|h| < |l|`` and a
    trigon-trioctahedron for ``|h| > |l|``; in ``-43m``, it is a trigon-tritetrahedron for
    ``|h| < |l|`` and a tetragon-tritetrahedron for ``|h| > |l|``.

    Parameters
    ----------
    value : str
        The text of the condition, ``|h|<|l|`` or ``|h|>|l|``, with white space anywhere. A member
        of the class is given back as it is.

    Raises
    ------
    ParseError
        For another text.
    TypeError
        For a value of another type.

    See Also
    --------
    CrystalFormType.hhl_condition : The condition of a type.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#crystal-forms>.

    Examples
    --------
    The condition from its text:

    >>> from symcrys.crystal_classes import CrystalFormType, HhlCondition
    >>> HhlCondition("|h| < |l|")
    <HhlCondition.HSmaller: '|h|<|l|'>

    The types that it tells from others. The form {112} is a trigon-tritetrahedron in the class
    ``-43m`` and a tetragon-trioctahedron in ``m-3m``:

    >>> smaller = HhlCondition.HSmaller
    >>> [str(t) for t in CrystalFormType if t.hhl_condition() is smaller]
    ['trigon-tritetrahedron', 'tetragon-trioctahedron']
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    HSmaller = "|h|<|l|"
    HLarger = "|h|>|l|"


class Eigensymmetry(_Variant):
    """The symmetry of a type of crystal form as a figure of its own: that of a crystal class, or
    for the pedion that of a cone, ∞m, and for the pinacoid that of a cylinder, ∞/mm.

    It is one of three variants, ``Eigensymmetry.Class(CrystalClass.MBar3M)`` for a crystal class,
    ``Eigensymmetry.Cone()`` and ``Eigensymmetry.Cylinder()``. ``str()`` writes the symbol, which
    `parse` reads.

    Raises
    ------
    TypeError
        For ``Eigensymmetry()`` itself, which is none of its variants, and for a crystal class that
        is no `CrystalClass`.

    See Also
    --------
    CrystalFormType.eigensymmetry : The eigensymmetry of a type.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#crystal-forms>.

    Examples
    --------
    The eigensymmetry of the tetragonal prism is that of the class ``4/mmm``, that of the pinacoid
    that of a cylinder:

    >>> from symcrys.crystal_classes import CrystalFormType, Eigensymmetry
    >>> prism = CrystalFormType("tetragonal prism").eigensymmetry()
    >>> pinacoid = CrystalFormType("pinacoid").eigensymmetry()
    >>> str(prism), str(pinacoid)
    ('4/mmm', '∞/mm')

    The crystal class, where there is one, is read by a pattern:

    >>> for symmetry in (prism, pinacoid):
    ...     match symmetry:
    ...         case Eigensymmetry.Class(crystal_class):
    ...             print("the class", crystal_class)
    ...         case Eigensymmetry.Cone() | Eigensymmetry.Cylinder():
    ...             print("no crystal class")
    the class 4/mmm
    no crystal class
    """

    __slots__ = ()

    Class: TypeAlias = "_EigensymmetryClass"
    Cone: TypeAlias = "_EigensymmetryCone"
    Cylinder: TypeAlias = "_EigensymmetryCylinder"

    def __str__(self) -> str:
        return _native.eigensymmetry_text(self)

    def __hash__(self) -> int:
        return _native.eigensymmetry_hash(self)

    @staticmethod
    def parse(text: str) -> Eigensymmetry:
        """Reads the symbol of a crystal class, as `CrystalClass` reads it, or ``∞m`` or ``∞/mm``.

        Parameters
        ----------
        text : str
            The symbol, white space anywhere.

        Returns
        -------
        Eigensymmetry
            The variant of the symbol.

        Raises
        ------
        ParseError
            For a text that is none of these symbols.
        TypeError
            For a value that is no `str`.

        Examples
        --------
        The symbol of a crystal class, and that of the symmetry of a cone:

        >>> from symcrys.crystal_classes import Eigensymmetry
        >>> Eigensymmetry.parse("m-3m")
        Eigensymmetry.Class(crystal_class=<CrystalClass.MBar3M: 'm-3m'>)
        >>> Eigensymmetry.parse("∞m")
        Eigensymmetry.Cone()
        """
        return _native.eigensymmetry_read(text)


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryClass(Eigensymmetry):
    """The symmetry of the crystal class `crystal_class`.

    Parameters
    ----------
    crystal_class : CrystalClass
        The class.

    Raises
    ------
    TypeError
        For a value that is no `CrystalClass`.

    Examples
    --------
    The class of the figure is an attribute:

    >>> from symcrys.crystal_classes import CrystalClass, Eigensymmetry
    >>> Eigensymmetry.Class(CrystalClass("mmm")).crystal_class
    <CrystalClass.Mmm: 'mmm'>
    """

    crystal_class: CrystalClass


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryCone(Eigensymmetry):
    """The symmetry of a cone, ∞m, that of the pedion.

    Examples
    --------
    A pedion is one face, whose normal is the axis of the cone:

    >>> from symcrys.crystal_classes import CrystalFormType, Eigensymmetry
    >>> CrystalFormType("pedion").eigensymmetry() == Eigensymmetry.Cone()
    True
    """


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryCylinder(Eigensymmetry):
    """The symmetry of a cylinder, ∞/mm, that of the pinacoid.

    Examples
    --------
    A pinacoid is two parallel faces, whose normal is the axis of the cylinder:

    >>> from symcrys.crystal_classes import CrystalFormType, Eigensymmetry
    >>> CrystalFormType("pinacoid").eigensymmetry() == Eigensymmetry.Cylinder()
    True
    """


_nest(Eigensymmetry, _EigensymmetryClass, "Class")
_nest(Eigensymmetry, _EigensymmetryCone, "Cone")
_nest(Eigensymmetry, _EigensymmetryCylinder, "Cylinder")
