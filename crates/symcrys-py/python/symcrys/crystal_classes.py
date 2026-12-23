"""The 32 crystal classes, the crystallographic point groups of space, with what classifies them:
the crystal systems, the crystal families and the types of crystal form.

Guide: <https://manganite.github.io/symcrys/point-groups.html>.

>>> from symcrys.crystal_classes import CrystalClass
>>> CrystalClass("4/m 2/m 2/m")
<CrystalClass.FourOverMmm: '4/mmm'>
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

    Made from its symbol, ``CrystalClass("4/mmm")``. Read as well are the full symbol
    (``4/m 2/m 2/m``), the symbol of any setting (``-62m``), a spelling such as ``m3m`` for ``m-3m``
    and the Schoenflies symbol, such as ``D4h`` (``S6`` and ``C3i`` are both ``-3``); an overbar
    also over its digit (``3̅``) or in LaTeX, white space anywhere; letters in their own case.
    ``6̅`` alone is refused, since in Shubnikov's notation it is the class ``-3``: write ``-6`` or
    ``-3``. A member is named after the symbol, with ``Bar`` for an overbar, ``Over`` for ``/`` and
    a first digit as a word (``Bar42M``, ``FourOverMmm``); ``<`` orders the classes from triclinic
    to cubic.

    Raises `ParseError` for a text that is no symbol of a crystal class and `TypeError` for a value
    that is no `str`.

    Printed source: ITA 2016 Table 3.2.3.2 (pp. 745–769), with the Wyckoff positions and crystal
    forms of each class.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.

    >>> CrystalClass("4/mmm") is CrystalClass.FourOverMmm
    True
    >>> CrystalClass("m3m")
    <CrystalClass.MBar3M: 'm-3m'>
    >>> str(CrystalClass.Three2)
    '32'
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

    def schoenflies_symbol(self) -> str:
        """The Schoenflies symbol, such as ``D2d``, its subscripts written on the line; the same in
        every setting. That of ``-3`` is ``C3i``, which is also written ``S6``.

        >>> CrystalClass.Bar42M.schoenflies_symbol()
        'D2d'
        """
        return _native.key_schoenflies_symbol(type(self).__name__, self._position())

    def shubnikov_symbol(self) -> str:
        """The Shubnikov symbol, such as ``m·2:m`` for ``mmm``; the same in every setting.

        An overbar marks a rotoreflection, not a rotoinversion as in a Hermann–Mauguin symbol:
        ``6̅`` is the class ``-3``. It is the combining character U+0305 after its digit.

        >>> CrystalClass.Mmm.shubnikov_symbol()
        'm·2:m'
        """
        return _native.key_shubnikov_symbol(type(self).__name__, self._position())

    def allows_property(self, property: TensorProperty) -> bool:
        """Whether a crystal of the class can have the property `property`, such as
        piezoelectricity: whether its symmetry leaves a component of the tensor of the property
        different from zero. It is the same in every setting.

        Raises `TypeError` for a value that is no `TensorProperty`.

        >>> from symcrys import TensorProperty
        >>> CrystalClass.FourMm.allows_property(TensorProperty.Pyroelectric)
        True
        """
        return _native.key_allows_property(type(self).__name__, self._position(), property)

    def allowed_properties(self) -> list[TensorProperty]:
        """The tensor properties that a crystal of the class can have, in the order of
        `TensorProperty`.

        >>> [str(p) for p in CrystalClass.Four22.allowed_properties()]
        ['gyrotropic', 'piezoelectric']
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

        >>> CrystalClass.Bar3M.crystal_system()
        <CrystalSystem.Trigonal: 'trigonal'>
        """
        return cast(
            "CrystalSystem", _native.key_crystal_system(type(self).__name__, self._position())
        )

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the class acts, the same in every setting: the
        hexagonal and the rhombohedral one for a trigonal class, that of its crystal system for
        every other.

        >>> CrystalClass.Bar3M.lattice_systems()
        [<LatticeSystem.Hexagonal: 'hexagonal'>, <LatticeSystem.Rhombohedral: 'rhombohedral'>]
        """
        return cast(
            "list[LatticeSystem]",
            _native.key_lattice_systems(type(self).__name__, self._position()),
        )


class CrystalSystem(_Written, _Read, _Ordered):
    """A crystal system of space: the crystal classes that act on the same kinds of lattices.

    It belongs to a class, not to the axes or to the lattice of a crystal: ``-3m`` is trigonal on
    hexagonal axes and on a hexagonal lattice too. `CrystalClass.crystal_system` gives the crystal
    system of a class. Made from its name, ``CrystalSystem("trigonal")``, in any case and with white
    space around it; ``anorthic`` is read as triclinic. ``<`` orders them from triclinic to cubic.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families>.

    >>> CrystalSystem.Trigonal < CrystalSystem.Hexagonal
    True
    >>> str(CrystalSystem.Trigonal)
    'trigonal'
    >>> CrystalSystem("Cubic")
    <CrystalSystem.Cubic: 'cubic'>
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

        >>> CrystalSystem.Trigonal.crystal_family()
        <CrystalFamily.Hexagonal: 'hexagonal'>
        """
        return cast("CrystalFamily", _native.crystal_system_crystal_family(self.name))

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the classes of the system act: the hexagonal and
        the rhombohedral one for the trigonal crystal system, the one of the same name for every
        other.

        >>> CrystalSystem.Cubic.lattice_systems()
        [<LatticeSystem.Cubic: 'cubic'>]
        """
        return cast("list[LatticeSystem]", _native.crystal_system_lattice_systems(self.name))


class CrystalFamily(_Written, _Read, _Ordered):
    """A crystal family of space: the crystal systems whose classes share a lattice system.

    The trigonal and the hexagonal crystal system form the hexagonal crystal family, since trigonal
    and hexagonal crystals can both have a hexagonal lattice; every other crystal family is one
    crystal system. Made from its name, ``CrystalFamily("hexagonal")``, in any case and with white
    space around it; ``anorthic`` is read as triclinic. ``<`` orders them from triclinic to cubic.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families>.

    >>> CrystalFamily.Hexagonal > CrystalFamily.Tetragonal
    True
    >>> str(CrystalFamily.Triclinic)
    'triclinic'
    >>> CrystalFamily("anorthic")
    <CrystalFamily.Triclinic: 'triclinic'>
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

        >>> CrystalFamily.Triclinic.symbol()
        'a'
        >>> [f.symbol() for f in CrystalFamily]
        ['a', 'm', 'o', 't', 'h', 'c']
        """
        return _native.crystal_family_symbol(self.name)


class CrystalFormType(_Written, _Read, _Ordered):
    """One of the 47 types of crystal form, such as the cube or the tetragonal prism: the figure
    formed by all the faces that the operations of a crystal class make from one face.

    Made from one of its names, ``CrystalFormType("tetragonal prism")``, in any case and with white
    space around it, its words also joined by ``-``; several names are read for one type (``cube``,
    ``hexahedron``), and `names` lists them, but for ``pentagon-icositetrahedron``, read as
    pentagon-trioctahedron. ``<`` orders the types from those of triclinic to those of cubic
    crystals.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Printed source: ITA 2016 Table 3.2.1.3 (pp. 724–726), for the names, which differ in the
    literature.

    Guide: <https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms>.

    >>> CrystalFormType("rhomb dodecahedron")
    <CrystalFormType.RhombDodecahedron: 'rhomb-dodecahedron'>
    >>> CrystalFormType("hexahedron")
    <CrystalFormType.Cube: 'cube'>
    >>> str(CrystalFormType.Cube)
    'cube'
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

        >>> CrystalFormType.Pedion.names()
        ['pedion', 'monohedron']
        """
        return _native.crystal_form_type_names(self.name)

    def faces(self) -> int:
        """The number of faces of a form of the type.

        >>> CrystalFormType.Hexaoctahedron.faces()
        48
        """
        return _native.crystal_form_type_faces(self.name)

    def eigensymmetry(self) -> Eigensymmetry:
        """The symmetry of a form of the type as a figure of its own, which can be higher than that
        of the crystal: ``m-3m`` for the cube, also in a crystal of the class ``23``.

        >>> CrystalFormType.Cube.eigensymmetry()
        Eigensymmetry.Class(crystal_class=<CrystalClass.MBar3M: 'm-3m'>)
        """
        return _native.crystal_form_type_eigensymmetry(self.name)

    def hhl_condition(self) -> HhlCondition | None:
        """The condition on the indices of a cubic form ``{hhl}`` that tells the type from another
        with as many faces and the same symmetry; `None` for all types but the trigon- and the
        tetragon-trioctahedron, the trigon- and the tetragon-tritetrahedron.

        >>> CrystalFormType.TrigonTrioctahedron.hhl_condition()
        <HhlCondition.HLarger: '|h|>|l|'>
        """
        return cast(
            "HhlCondition | None", _native.crystal_form_type_hhl_condition(self.name)
        )


class HhlCondition(_Written, _Read):
    """The condition on the indices of a cubic form ``{hhl}`` that decides between two types:
    ``|h| < |l|`` or ``|h| > |l|``.

    In the class ``m-3m``, ``{hhl}`` is a tetragon-trioctahedron for ``|h| < |l|`` and a
    trigon-trioctahedron for ``|h| > |l|``; in ``-43m``, it is a trigon-tritetrahedron for
    ``|h| < |l|`` and a tetragon-tritetrahedron for ``|h| > |l|``. Made from its text,
    ``HhlCondition("|h|<|l|")``, white space anywhere.

    Raises `ParseError` for another text and `TypeError` for a value that is no `str`.

    Guide: <https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms>.

    >>> str(HhlCondition.HLarger)
    '|h|>|l|'
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    HSmaller = "|h|<|l|"
    HLarger = "|h|>|l|"


class Eigensymmetry(_Variant):
    """The symmetry of a type of crystal form as a figure of its own: that of a crystal class, or
    for the pedion that of a cone, ∞m, and for the pinacoid that of a cylinder, ∞/mm.

    Made as one of its variants, ``Eigensymmetry.Class(CrystalClass.MBar3M)``,
    ``Eigensymmetry.Cone()`` or ``Eigensymmetry.Cylinder()``; ``str()`` writes the symbol, which
    `parse` reads.

    Guide: <https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms>.

    >>> eigensymmetry = Eigensymmetry.Class(CrystalClass.FourOverMmm)
    >>> str(eigensymmetry)
    '4/mmm'
    >>> match eigensymmetry:
    ...     case Eigensymmetry.Class(crystal_class):
    ...         print(crystal_class)
    4/mmm
    >>> Eigensymmetry.parse(str(Eigensymmetry.Cone())) == Eigensymmetry.Cone()
    True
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

        Raises `ParseError` for a text that is none of them and `TypeError` for a value that is no
        `str`.

        >>> Eigensymmetry.parse("m-3m")
        Eigensymmetry.Class(crystal_class=<CrystalClass.MBar3M: 'm-3m'>)
        """
        return _native.eigensymmetry_read(text)


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryClass(Eigensymmetry):
    """The symmetry of the crystal class `crystal_class`.

    >>> Eigensymmetry.Class(CrystalClass.Mmm).crystal_class
    <CrystalClass.Mmm: 'mmm'>
    """

    crystal_class: CrystalClass


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryCone(Eigensymmetry):
    """The symmetry of a cone, ∞m, that of the pedion.

    >>> CrystalFormType.Pedion.eigensymmetry() == Eigensymmetry.Cone()
    True
    """


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryCylinder(Eigensymmetry):
    """The symmetry of a cylinder, ∞/mm, that of the pinacoid.

    >>> CrystalFormType.Pinacoid.eigensymmetry() == Eigensymmetry.Cylinder()
    True
    """


_nest(Eigensymmetry, _EigensymmetryClass, "Class")
_nest(Eigensymmetry, _EigensymmetryCone, "Cone")
_nest(Eigensymmetry, _EigensymmetryCylinder, "Cylinder")
