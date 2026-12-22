"""The 32 crystal classes, the point groups of three dimensions without time reversal (ITA 2016
Table 3.2.3.2, pp. 745–769).

The crate's module ``crystal_classes``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/index.html>.

>>> from symcrys.crystal_classes import CrystalClass
>>> CrystalClass("4/m 2/m 2/m")
<CrystalClass.FourOverMmm: '4/mmm'>
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING, Literal, TypeAlias, cast, final

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written
from symcrys._keys import _PlainPointGroupKey
from symcrys._variants import _nest, _Variant

if TYPE_CHECKING:
    from symcrys._native import Setting
    from symcrys._vocabulary import TensorProperty
    from symcrys.lattices import AxialSystem, LatticeSystem, UniqueAxis

__all__ = [
    "CrystalClass",
    "CrystalClassSymbol",
    "CrystalFamily",
    "CrystalFormType",
    "CrystalSystem",
    "Eigensymmetry",
    "HhlCondition",
]

CrystalClassSymbol: TypeAlias = (
    Literal["1"] | Literal["-1"] | Literal["2"] | Literal["m"] | Literal["2/m"] | Literal["222"]
    | Literal["mm2"] | Literal["mmm"] | Literal["4"] | Literal["-4"] | Literal["4/m"]
    | Literal["422"] | Literal["4mm"] | Literal["-42m"] | Literal["4/mmm"] | Literal["3"]
    | Literal["-3"] | Literal["32"] | Literal["3m"] | Literal["-3m"] | Literal["6"] | Literal["-6"]
    | Literal["6/m"] | Literal["622"] | Literal["6mm"] | Literal["-6m2"] | Literal["6/mmm"]
    | Literal["23"] | Literal["m-3"] | Literal["432"] | Literal["-43m"] | Literal["m-3m"]
)


class CrystalClass(_PlainPointGroupKey):
    """A crystal class: one of the 32 crystallographic point groups, in the order of ITA 2016
    Table 3.2.3.2 (pp. 745–769). A member is named after the short Hermann–Mauguin symbol of the
    class, and its value is that symbol; the class makes the member from any text that the crate
    reads as a crystal class (full symbols, other spellings of the overbar, Schoenflies symbols),
    and ``str()`` writes its symbol.

    The crate's ``CrystalClass``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalClass.html>.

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
        """The Schoenflies symbol, subscripts written inline (``C3v``, ``D2d``, ``Oh``), as ITA
        2016 Table 3.2.3.2 (pp. 745–769) prints it: ``C3i`` for ``-3``. It names no orientation.

        >>> CrystalClass.Bar42M.schoenflies_symbol()
        'D2d'
        """
        return _native.key_schoenflies_symbol(type(self).__name__, self._position())

    def shubnikov_symbol(self) -> str:
        """The Shubnikov symbol of ITC Vol. D Table 1.5.2.3 (pp. 111–112), as print shows it: the
        overbar, which marks a rotoreflection, as the combining overbar U+0305 after its digit,
        ``·`` for the centred dot. It names no orientation.

        >>> CrystalClass.Mmm.shubnikov_symbol()
        'm·2:m'
        """
        return _native.key_shubnikov_symbol(type(self).__name__, self._position())

    def allows_property(self, property: TensorProperty) -> bool:
        """Whether the class allows the tensor property `property`, a member of
        `TensorProperty`: a non-zero tensor of its specification. It does not depend on the
        setting (ITA 2016 Table 3.2.2.1, p. 738).

        Raises `TypeError` for a property that is no member of `TensorProperty`.

        >>> from symcrys import TensorProperty
        >>> CrystalClass.FourMm.allows_property(TensorProperty.Pyroelectric)
        True
        """
        return _native.key_allows_property(type(self).__name__, self._position(), property)

    def allowed_properties(self) -> list[TensorProperty]:
        """The tensor properties the class allows, in the order of the members of
        `TensorProperty`.

        >>> [str(p) for p in CrystalClass.Four22.allowed_properties()]
        ['gyrotropic', 'piezoelectric']
        """
        return cast(
            "list[TensorProperty]",
            _native.key_allowed_properties(type(self).__name__, self._position()),
        )

    def setting_with(
        self,
        *,
        symbol: str | None = None,
        axes: AxialSystem | None = None,
        unique_axis: UniqueAxis | None = None,
    ) -> Setting[CrystalClass]:
        """The setting that the criteria given select, each optional: the settings `symbol` names
        (the key, the short or the full symbol of a setting, without a qualifier), and the `axes`
        of a trigonal setting or the `unique_axis` of a monoclinic one (ITA 2016 Table 3.2.3.2,
        pp. 745–769); of the settings that meet them the only one, or the standard setting where
        several do. Without criteria, the standard setting.

        Raises `InvalidInputError` for a criterion that does not apply to the class or that no
        setting meets, `ParseError` for a symbol of no setting of the class, `AmbiguousError` for
        one of several settings none of which is the standard setting, and `TypeError` for a
        criterion of another type.

        >>> from symcrys.lattices import AxialSystem, UniqueAxis
        >>> str(CrystalClass.Bar3M.setting_with(axes=AxialSystem.Rhombohedral))
        '-3 2/m'
        >>> CrystalClass.TwoOverM.setting_with(unique_axis=UniqueAxis.C).full_symbol()
        '1 1 2/m'
        """
        return cast(
            "Setting[CrystalClass]",
            _native.key_setting_with(
                type(self).__name__, self._position(), symbol, axes, unique_axis
            ),
        )

    def crystal_system(self) -> CrystalSystem:
        """The crystal system: cubic with more than one threefold axis, hexagonal with a sixfold
        axis of rotation or rotoinversion, trigonal with one threefold axis, tetragonal with a
        fourfold axis, orthorhombic with three twofold axes (of rotation or normal to a mirror
        plane), monoclinic with one, triclinic otherwise.

        >>> CrystalClass.Bar3M.crystal_system()
        <CrystalSystem.Trigonal: 'trigonal'>
        """
        return cast(
            "CrystalSystem", _native.key_crystal_system(type(self).__name__, self._position())
        )

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the class acts, those of its crystal system, the
        same in every setting.

        >>> CrystalClass.Bar3M.lattice_systems()
        [<LatticeSystem.Hexagonal: 'hexagonal'>, <LatticeSystem.Rhombohedral: 'rhombohedral'>]
        """
        return cast(
            "list[LatticeSystem]",
            _native.key_lattice_systems(type(self).__name__, self._position()),
        )


class CrystalSystem(_Written, _Read, _Ordered):
    """A crystal system of space (ITA 2016 Table 2.1.1.1, p. 143), in the order of the table; the
    crystal system of a class is its `CrystalClass.crystal_system`. Its value is its name as the
    table prints it, in lower case; the class reads it in any case, and the second name that
    ITA 2016 Table 1.4.1.1 (p. 45) prints, ``anorthic`` for the triclinic system, as well.

    The crate's ``CrystalSystem``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalSystem.html>.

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
        """The crystal family (ITA 2016 Table 2.1.1.1, p. 143): the trigonal and the hexagonal
        systems form the hexagonal crystal family, every other crystal system the crystal family
        of its name.

        >>> CrystalSystem.Trigonal.crystal_family()
        <CrystalFamily.Hexagonal: 'hexagonal'>
        """
        return cast("CrystalFamily", _native.crystal_system_crystal_family(self.name))

    def lattice_systems(self) -> list[LatticeSystem]:
        """The lattice systems on whose lattices the classes of the system act: those of its
        Bravais lattices in ITA 2016 Table 2.1.1.1 (p. 143), the hexagonal and the rhombohedral
        one for the trigonal system.

        >>> CrystalSystem.Cubic.lattice_systems()
        [<LatticeSystem.Cubic: 'cubic'>]
        """
        return cast("list[LatticeSystem]", _native.crystal_system_lattice_systems(self.name))


class CrystalFamily(_Written, _Read, _Ordered):
    """A crystal family of space (ITA 2016 Table 2.1.1.1, p. 143), in the order of the table. Its
    value is the first name the table prints, in lower case; the class reads it in any case, and
    the second name, ``anorthic`` for the triclinic family, as well.

    The crate's ``CrystalFamily``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalFamily.html>.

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
        """The symbol (ITA 2016 Table 2.1.1.1, p. 143): ``a``, ``m``, ``o``, ``t``, ``h`` or
        ``c``, the first letter of the symbols of its Bravais lattices.

        >>> CrystalFamily.Triclinic.symbol()
        'a'
        >>> [f.symbol() for f in CrystalFamily]
        ['a', 'm', 'o', 't', 'h', 'c']
        """
        return _native.crystal_family_symbol(self.name)


class CrystalFormType(_Written, _Read, _Ordered):
    """A type of crystal form of space: one of the 47 face forms (ITA 2016 Table 3.2.1.3,
    pp. 724–726), in the order of the table. Its value is its key, the first of its names with
    its words joined by ``-``, which the class reads with its words joined by spaces as well.

    The crate's ``CrystalFormType``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalFormType.html>.

    >>> CrystalFormType("rhomb dodecahedron")
    <CrystalFormType.RhombDodecahedron: 'rhomb-dodecahedron'>
    >>> str(CrystalFormType.Cube)
    'cube'
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Pedion = "pedion"
    Pinacoid = "pinacoid"
    Sphenoid = "sphenoid"
    RhombicDisphenoid = "rhombic-disphenoid"
    RhombicPyramid = "rhombic-pyramid"
    RhombicPrism = "rhombic-prism"
    RhombicDipyramid = "rhombic-dipyramid"
    TetragonalPyramid = "tetragonal-pyramid"
    TetragonalDisphenoid = "tetragonal-disphenoid"
    TetragonalPrism = "tetragonal-prism"
    TetragonalTrapezohedron = "tetragonal-trapezohedron"
    DitetragonalPyramid = "ditetragonal-pyramid"
    TetragonalScalenohedron = "tetragonal-scalenohedron"
    TetragonalDipyramid = "tetragonal-dipyramid"
    DitetragonalPrism = "ditetragonal-prism"
    DitetragonalDipyramid = "ditetragonal-dipyramid"
    TrigonalPyramid = "trigonal-pyramid"
    TrigonalPrism = "trigonal-prism"
    TrigonalTrapezohedron = "trigonal-trapezohedron"
    DitrigonalPyramid = "ditrigonal-pyramid"
    Rhombohedron = "rhombohedron"
    DitrigonalPrism = "ditrigonal-prism"
    HexagonalPyramid = "hexagonal-pyramid"
    TrigonalDipyramid = "trigonal-dipyramid"
    HexagonalPrism = "hexagonal-prism"
    DitrigonalScalenohedron = "ditrigonal-scalenohedron"
    HexagonalTrapezohedron = "hexagonal-trapezohedron"
    DihexagonalPyramid = "dihexagonal-pyramid"
    DitrigonalDipyramid = "ditrigonal-dipyramid"
    DihexagonalPrism = "dihexagonal-prism"
    HexagonalDipyramid = "hexagonal-dipyramid"
    DihexagonalDipyramid = "dihexagonal-dipyramid"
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
        """The names of the type as ITA prints them, the first the one the crate writes.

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
        """The eigensymmetry: the point group of a form of the type as a figure of its own
        (ITA 2016 § 3.2.1.2.4, p. 723).

        >>> CrystalFormType.Cube.eigensymmetry()
        Eigensymmetry.Class(crystal_class=<CrystalClass.MBar3M: 'm-3m'>)
        """
        return _native.crystal_form_type_eigensymmetry(self.name)

    def hhl_condition(self) -> HhlCondition | None:
        """The condition on the indices (hhl) of a cubic form whose type it decides, `None` for
        the other types (ITA 2016 Table 3.2.3.2, pp. 762–769).

        >>> CrystalFormType.TrigonTrioctahedron.hhl_condition()
        <HhlCondition.HLarger: '|h|>|l|'>
        """
        return cast(
            "HhlCondition | None", _native.crystal_form_type_hhl_condition(self.name)
        )


class HhlCondition(_Written, _Read):
    """The condition on the indices (hhl) of a cubic form that tells its type with the name
    (ITA 2016 Table 3.2.3.2, pp. 762–769): a trigon- or a tetragon-trioctahedron, a trigon- or a
    tetragon-tritetrahedron.

    The crate's ``HhlCondition``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.HhlCondition.html>.

    >>> str(HhlCondition.HLarger)
    '|h|>|l|'
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    HSmaller = "|h|<|l|"
    HLarger = "|h|>|l|"


class Eigensymmetry(_Variant):
    """The eigensymmetry of a type of crystal form: the point group of the form as a figure of its
    own (ITA 2016 § 3.2.1.2.4, p. 723). Pedion and pinacoid have a non-crystallographic one, that
    of a cone or of a cylinder; every other type that of a crystal class. One class per variant,
    nested in this one; ``str()`` writes the crate's text, which `parse` reads.

    The crate's ``Eigensymmetry``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.Eigensymmetry.html>.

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
        """The eigensymmetry the crate reads in `text`: the symbol of a crystal class, or that of
        the cone or the cylinder as the crate writes it.

        Raises `ParseError` for a text of no eigensymmetry and `TypeError` for a text that is no
        `str`.

        >>> Eigensymmetry.parse("m-3m")
        Eigensymmetry.Class(crystal_class=<CrystalClass.MBar3M: 'm-3m'>)
        """
        return _native.eigensymmetry_read(text)


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryClass(Eigensymmetry):
    """The eigensymmetry of the crystal class `crystal_class`.

    >>> Eigensymmetry.Class(CrystalClass.Mmm).crystal_class
    <CrystalClass.Mmm: 'mmm'>
    """

    crystal_class: CrystalClass


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryCone(Eigensymmetry):
    """The eigensymmetry of a cone, that of the pedion.

    >>> CrystalFormType.Pedion.eigensymmetry() == Eigensymmetry.Cone()
    True
    """


@final
@dataclass(frozen=True, eq=False)
class _EigensymmetryCylinder(Eigensymmetry):
    """The eigensymmetry of a cylinder, that of the pinacoid.

    >>> CrystalFormType.Pinacoid.eigensymmetry() == Eigensymmetry.Cylinder()
    True
    """


_nest(Eigensymmetry, _EigensymmetryClass, "Class")
_nest(Eigensymmetry, _EigensymmetryCone, "Cone")
_nest(Eigensymmetry, _EigensymmetryCylinder, "Cylinder")
