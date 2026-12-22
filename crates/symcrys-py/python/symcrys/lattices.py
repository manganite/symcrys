"""The lattices, the second building block beside the point groups: what describes a basis, a
cell or a lattice, for every dimension. The basis of a lattice (`LatticeBasis`) with its metric,
reciprocal basis, directions, face normals, angles and Bravais group; the parameters of a cell
(`CellParameters`, `PlaneCellParameters`, `CellAngles`), its single parameters and angles
(`CellParameter`, `CellAngle`) and the restrictions a setting puts on them (`CellRestrictions`);
the Bravais lattices (`BravaisLattice`, `PlaneBravaisLattice`) and the lattice systems with their
holohedries; the cells of the Bravais lattices of space and the changes between them
(`LatticeCell`, ITA 2016 Table 1.5.1.1, pp. 77–80), with the choices that name them; and the axial
systems of the trigonal and hexagonal settings (`AxialSystem`).

The crate's module ``lattices``: <https://docs.rs/symcrys/latest/symcrys/lattices/index.html>.

>>> from symcrys.lattices import CellParameters, LatticeSystem
>>> CellParameters(4.0, 4.0, 6.0, 90.0, 90.0, 120.0).lattice_basis().metric()[0, 1]
np.float64(-8.0)
>>> LatticeSystem.Rhombohedral.holohedry()
<CrystalClass.Bar3M: '-3m'>
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING, TypeAlias, cast, final

from symcrys import _native
from symcrys._enumerations import _Default, _Ordered, _Read, _Written
from symcrys._methods import _own_methods
from symcrys._native import (
    CellAngles,
    CellParameters,
    CellRestrictions,
    LatticeBasis,
    MonoclinicCell,
    PlaneCellParameters,
)
from symcrys._variants import _HashedVariant, _nest

if TYPE_CHECKING:
    from symcrys._arrays import FractionArray, IntArray
    from symcrys._native import CoordinateChange
    from symcrys.crystal_classes import CrystalClass
    from symcrys.plane_point_groups import PlanePointGroup

__all__ = [
    "AxialSystem",
    "BodyCentredTetragonalCell",
    "BravaisLattice",
    "CellAngle",
    "CellAngles",
    "CellChoice",
    "CellParameter",
    "CellParameters",
    "CellRestrictions",
    "CentredCubicCell",
    "CentredOrthorhombicCell",
    "HexagonalCell",
    "LatticeBasis",
    "LatticeCell",
    "LatticeSystem",
    "MonoclinicCell",
    "OrthorhombicSetting",
    "PlaneBravaisLattice",
    "PlaneCellParameters",
    "PlaneLatticeSystem",
    "PrimitiveTetragonalCell",
    "RhombohedralCell",
    "RhombohedralSetting",
    "TripleHexagonalCell",
    "UniqueAxis",
]


class AxialSystem(_Written, _Read):
    """The axes of a setting of a trigonal or hexagonal group, a crystal class or a magnetic point
    group: hexagonal, where c is the threefold or sixfold axis, as in every setting of a hexagonal
    group, or rhombohedral, of a trigonal group only (ITA 2016 § 3.2.1.2.1, p. 721; Table 3.2.3.2,
    pp. 752–764); a criterion of `setting_with`. Its value is its text, ``hexagonal axes`` or
    ``rhombohedral axes``, the qualifier of the text of a setting; the class reads it in any case
    and with any spaces or a ``-`` between its words.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``AxialSystem``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.AxialSystem.html>.

    >>> from symcrys.crystal_classes import CrystalClass
    >>> CrystalClass.Three.setting(2).axes() is AxialSystem.Rhombohedral
    True
    >>> CrystalClass.Six.standard_setting().axes() is AxialSystem.Hexagonal
    True
    >>> str(AxialSystem.Rhombohedral)
    'rhombohedral axes'
    >>> AxialSystem(" Hexagonal  Axes ")
    <AxialSystem.Hexagonal: 'hexagonal axes'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Hexagonal = "hexagonal axes"
    Rhombohedral = "rhombohedral axes"


@_own_methods
class UniqueAxis(_Written, _Read, _Default):
    """The unique axis of a monoclinic cell, ``b`` the standard (ITA 2016 Table 3.2.3.2,
    pp. 745–747), a criterion of `setting_with`. Its value is its letter, which the class reads in
    any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``UniqueAxis``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.UniqueAxis.html>.

    >>> UniqueAxis("c")
    <UniqueAxis.C: 'c'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    A = "a"
    B = "b"
    C = "c"

    def letter(self) -> str:
        """The letter, ``a``, ``b`` or ``c``.

        >>> UniqueAxis.C.letter()
        'c'
        """
        return _native.unique_axis_letter(self.name)


class LatticeSystem(_Written, _Read, _Ordered):
    """A lattice system of space: the Bravais lattices of one holohedry, in the order of ITA 2016
    Table 1.3.4.1 (p. 39). Its value is the first name the table prints, in lower case; the class
    reads it in any case, and the second name, ``anorthic`` for the triclinic system, as well.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``LatticeSystem``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.LatticeSystem.html>.

    >>> list(LatticeSystem)[-1]
    <LatticeSystem.Cubic: 'cubic'>
    >>> str(LatticeSystem.Rhombohedral)
    'rhombohedral'
    >>> LatticeSystem("Anorthic")
    <LatticeSystem.Triclinic: 'triclinic'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Triclinic = "triclinic"
    Monoclinic = "monoclinic"
    Orthorhombic = "orthorhombic"
    Tetragonal = "tetragonal"
    Hexagonal = "hexagonal"
    Rhombohedral = "rhombohedral"
    Cubic = "cubic"

    def bravais_lattices(self) -> list[BravaisLattice]:
        """The Bravais lattices of the system (ITA 2016 Table 1.3.4.1, p. 39), in the order of the
        members of `BravaisLattice`.

        >>> LatticeSystem.Cubic.bravais_lattices()
        [<BravaisLattice.CP: 'cP'>, <BravaisLattice.CI: 'cI'>, <BravaisLattice.CF: 'cF'>]
        """
        return cast("list[BravaisLattice]", _native.lattice_system_bravais_lattices(self.name))

    def holohedry(self) -> CrystalClass:
        """The holohedry, the point symmetry of the lattices of the system (ITA 2016 § 1.3.4.4.2
        and Table 1.3.4.1, p. 39): of the classes that act on its lattices, the one of the highest
        order.

        >>> LatticeSystem.Hexagonal.holohedry()
        <CrystalClass.SixOverMmm: '6/mmm'>
        """
        return cast("CrystalClass", _native.lattice_system_holohedry(self.name))


class PlaneLatticeSystem(_Written, _Read, _Ordered):
    """A lattice system of the plane: the Bravais lattices of one holohedry, four in two
    dimensions (ITA 2016 § 1.3.4.4.2, p. 39), named as ITA 2016 Table 1.3.3.1 (p. 29) classifies
    the lattices of the plane. Its value is that name, in lower case, which the class reads in any
    case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``PlaneLatticeSystem``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.PlaneLatticeSystem.html>.

    >>> PlaneLatticeSystem.Oblique < PlaneLatticeSystem.Hexagonal
    True
    >>> str(PlaneLatticeSystem.Square)
    'square'
    >>> PlaneLatticeSystem("Rectangular")
    <PlaneLatticeSystem.Rectangular: 'rectangular'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Oblique = "oblique"
    Rectangular = "rectangular"
    Square = "square"
    Hexagonal = "hexagonal"

    def bravais_lattices(self) -> list[PlaneBravaisLattice]:
        """The Bravais lattices of the system (ITA 2016 Table 2.1.1.1, p. 143), in the order of
        the members of `PlaneBravaisLattice`.

        >>> PlaneLatticeSystem.Rectangular.bravais_lattices()
        [<PlaneBravaisLattice.Op: 'op'>, <PlaneBravaisLattice.Oc: 'oc'>]
        """
        return cast(
            "list[PlaneBravaisLattice]", _native.plane_lattice_system_bravais_lattices(self.name)
        )

    def holohedry(self) -> PlanePointGroup:
        """The holohedry, the point symmetry of the lattices of the system: of the plane point
        groups that act on its lattices, the one of the highest order.

        >>> PlaneLatticeSystem.Square.holohedry()
        <PlanePointGroup.FourMm: '4mm'>
        """
        return cast("PlanePointGroup", _native.plane_lattice_system_holohedry(self.name))


class PlaneBravaisLattice(_Written, _Read):
    """A Bravais lattice of the plane, in the order of ITA 2016 Table 2.1.1.1 (p. 143): ``mp``,
    ``op``, ``oc``, ``tp`` and ``hp``. Its value is its symbol, and the class makes the member from
    it, in its case (``mP`` is a lattice of space); the Bravais lattice of a plane group is its
    `PlaneGroup.bravais_lattice`.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``PlaneBravaisLattice``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.PlaneBravaisLattice.html>.

    >>> PlaneBravaisLattice("oc")
    <PlaneBravaisLattice.Oc: 'oc'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Mp = "mp"
    Op = "op"
    Oc = "oc"
    Tp = "tp"
    Hp = "hp"

    def symbol(self) -> str:
        """The symbol, such as ``oc``.

        >>> PlaneBravaisLattice.Hp.symbol()
        'hp'
        """
        return _native.plane_bravais_lattice_symbol(self.name)

    def is_centred(self) -> bool:
        """Whether the lattice is centred: its conventional cell holds the centring (1/2, 1/2),
        the centring type ``c`` of the second letter of its symbol (ITA 2016 Table 2.1.1.2,
        p. 144).

        >>> PlaneBravaisLattice.Oc.is_centred()
        True
        >>> PlaneBravaisLattice.Op.is_centred()
        False
        """
        return _native.plane_bravais_lattice_is_centred(self.name)


class BravaisLattice(_Written, _Read):
    """A Bravais lattice of space, one of the 14, in the order of ITA 2016 Table 1.3.4.1 (p. 39).
    Its value is its symbol, such as ``mS``, and the class makes the member from it, in its
    case: ``mP`` is a lattice of space, ``mp`` one of the plane.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``BravaisLattice``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.BravaisLattice.html>.

    >>> BravaisLattice("hR")
    <BravaisLattice.HR: 'hR'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    AP = "aP"
    MP = "mP"
    MS = "mS"
    OP = "oP"
    OS = "oS"
    OI = "oI"
    OF = "oF"
    TP = "tP"
    TI = "tI"
    HP = "hP"
    HR = "hR"
    CP = "cP"
    CI = "cI"
    CF = "cF"

    def symbol(self) -> str:
        """The symbol, such as ``mS``.

        >>> BravaisLattice.TI.symbol()
        'tI'
        """
        return _native.bravais_lattice_symbol(self.name)

    def is_centred(self) -> bool:
        """Whether the lattice is centred: its conventional cell in the standard setting
        (`conventional_cell`) holds lattice points besides its corners, those of the centring type
        of the second letter of its symbol (ITA 2016 Table 2.1.1.2, p. 144): ``I``, ``F``, ``S``,
        which stands for C, A, B or I (Table 2.1.1.1, p. 143, footnote ¶), and ``R``. ITA gives
        ``hR`` two descriptions (Table 2.1.1.1); its conventional cell here is the triple obverse
        cell of hexagonal axes, rhombohedrally centred (Table 2.1.1.2, p. 144).

        >>> BravaisLattice.OI.is_centred()
        True
        >>> BravaisLattice.HR.is_centred()
        True
        >>> BravaisLattice.HP.is_centred()
        False
        """
        return _native.bravais_lattice_is_centred(self.name)

    def conventional_cell(self) -> LatticeCell:
        """The conventional cell of the lattice in the standard setting, a `LatticeCell`.

        >>> BravaisLattice.OI.conventional_cell()
        LatticeCell.OI(centred_orthorhombic_cell=CentredOrthorhombicCell.Conventional(orthorhombic_setting=<OrthorhombicSetting.Abc: 'abc'>))
        """
        return cast("LatticeCell", _native.bravais_lattice_conventional_cell(self.name))


class CellParameter(_Written, _Read, _Ordered):
    """A parameter of a cell: an edge length or an angle, in the order of ITA 2016 Table 2.1.1.1
    (p. 143). Its value is ITA's symbol, ``a``, ``b``, ``c``, ``α``, ``β``, ``γ``; the class makes
    the member from it and from the name of an angle (``alpha``), in any case, and from a member
    of `CellAngle`, the parameter of that angle.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is neither a `str` nor a member of `CellAngle`.

    The crate's ``CellParameter``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.CellParameter.html>.

    >>> CellParameter("alpha")
    <CellParameter.Alpha: 'α'>
    >>> CellParameter(CellAngle.Gamma)
    <CellParameter.Gamma: 'γ'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    A = "a"
    B = "b"
    C = "c"
    Alpha = "α"
    Beta = "β"
    Gamma = "γ"

    @classmethod
    def _missing_(cls, value: object) -> CellParameter:
        # A text other than the one the crate writes, or a member of `CellAngle`: the member that
        # the crate reads in the text or makes of the angle.
        return cls[_native.cell_parameter_read(value)]

    def symbol(self) -> str:
        """ITA's symbol, such as ``α``.

        >>> CellParameter.Beta.symbol()
        'β'
        """
        return _native.cell_parameter_symbol(self.name)


class CellAngle(_Written, _Read, _Ordered):
    """An angle of a cell, in the order of ITA 2016 Table 2.1.1.1 (p. 143): α between b and c, β
    between a and c, γ between a and b. Its value is ITA's symbol, and the class makes the member
    from it and from its name (``gamma``), in any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``CellAngle``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.CellAngle.html>.

    >>> CellAngle("gamma")
    <CellAngle.Gamma: 'γ'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Alpha = "α"
    Beta = "β"
    Gamma = "γ"

    def symbol(self) -> str:
        """ITA's symbol, such as ``γ``.

        >>> CellAngle.Alpha.symbol()
        'α'
        """
        return _native.cell_angle_symbol(self.name)


@_own_methods
class CellChoice(_Written, _Read, _Default):
    """A monoclinic cell choice (ITA 2016 § 1.5.4.3 and Table 1.5.1.1, p. 77): of unique axis b
    the cells of a centred lattice are C, A and I centred, of c A, B and I, of a B, C and I. Its
    value is its number as a text; the class makes the member from it and from its number, an
    `int`.

    Raises `ValueError` for a number of no cell choice, with a text that names the cell choices,
    numbered 1, 2 and 3: the crate's `InvalidInputError` where the crate reads the number, and
    otherwise a `ValueError` of the package; `ParseError` for a text of no cell choice,
    `TypeError` for a value that is neither a `str` nor an `int`, and `OverflowError` for an `int`
    beyond the 64-bit integers.

    The crate's ``CellChoice``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.CellChoice.html>.

    >>> CellChoice(2)
    <CellChoice.Two: '2'>
    >>> CellChoice("3").number()
    3
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    Two = "2"
    Three = "3"

    @classmethod
    def _missing_(cls, value: object) -> CellChoice:
        # A text other than the one the crate writes, or a number: the member that the crate
        # reads in the text or makes of the number.
        return cls[_native.cell_choice_read(value)]

    def number(self) -> int:
        """The number, 1, 2 or 3.

        >>> CellChoice.Two.number()
        2
        """
        return _native.cell_choice_number(self.name)


@_own_methods
class OrthorhombicSetting(_Written, _Read, _Default):
    """One of the six settings of an orthorhombic cell, by the basis of the cell in the standard
    one (ITA 2016 Table 1.5.4.4, p. 98, in its column order): ``abc``, the standard, ``ba-c``
    (a′ = b, b′ = a, c′ = −c), ``cab``, ``-cba``, ``bca`` and ``a-cb``. Its value is its symbol,
    which the class reads in any case; its ``-`` is a sign, for which no space stands.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``OrthorhombicSetting``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.OrthorhombicSetting.html>.

    >>> OrthorhombicSetting("ba-c")
    <OrthorhombicSetting.BaMinusC: 'ba-c'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Abc = "abc"
    BaMinusC = "ba-c"
    Cab = "cab"
    MinusCba = "-cba"
    Bca = "bca"
    AMinusCb = "a-cb"

    def basis(self) -> IntArray:
        """The basis of the setting in the standard one: the integer matrix P whose columns are
        a′, b′, c′ in a, b, c (ITA 2016 eq. (1.5.1.4), p. 76).

        >>> OrthorhombicSetting.Cab.basis()
        array([[0, 1, 0],
               [0, 0, 1],
               [1, 0, 0]])
        """
        return cast("IntArray", _native.orthorhombic_setting_basis(self.name))

    def symbol(self) -> str:
        """The symbol, such as ``ba-c``: a′, b′, c′ as the letters of the standard vectors, with
        their signs.

        >>> OrthorhombicSetting.MinusCba.symbol()
        '-cba'
        """
        return _native.orthorhombic_setting_symbol(self.name)


@_own_methods
class RhombohedralSetting(_Written, _Read, _Default):
    """The setting of the triple hexagonal cell of an ``hR`` lattice (ITA 2016 Fig. 1.5.1.6,
    p. 81): obverse, the standard, with the lattice points 0, 0, 0; 2/3, 1/3, 1/3; 1/3, 2/3, 2/3,
    or reverse, with 0, 0, 0; 1/3, 2/3, 1/3; 2/3, 1/3, 2/3. Its value is its name in the crate's
    text, which the class reads in any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``RhombohedralSetting``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.RhombohedralSetting.html>.

    >>> RhombohedralSetting("reverse")
    <RhombohedralSetting.Reverse: 'reverse'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Obverse = "obverse"
    Reverse = "reverse"


@_own_methods
class TripleHexagonalCell(_Written, _Read, _Default):
    """One of the three triple hexagonal cells R₁, R₂, R₃ of an ``hR`` lattice (ITA 2016 Table
    1.5.1.1, p. 78): R₁ the standard, R₂ and R₃ R₁ turned once and twice by the threefold rotation
    about c. Its value is the symbol of the table in ASCII (``R1``), which the class reads in any
    case and with the subscripts of print (``R₁``).

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``TripleHexagonalCell``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.TripleHexagonalCell.html>.

    >>> TripleHexagonalCell.default()
    <TripleHexagonalCell.R1: 'R1'>
    >>> TripleHexagonalCell("R₂")
    <TripleHexagonalCell.R2: 'R2'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    R1 = "R1"
    R2 = "R2"
    R3 = "R3"


@_own_methods
class PrimitiveTetragonalCell(_Written, _Read, _Default):
    """A cell of a ``tP`` lattice (ITA 2016 Table 1.5.1.1, p. 78): the conventional cell P, the
    standard, or the C-centred cell C₁ (a′ = a − b, b′ = a + b) or C₂, C₁ turned by the fourfold
    rotation about c. Its value is its text, ``conventional`` or the symbol of the table in ASCII
    (``C1``), which the class reads in any case and with the subscripts of print (``C₁``).

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``PrimitiveTetragonalCell``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.PrimitiveTetragonalCell.html>.

    >>> PrimitiveTetragonalCell.default()
    <PrimitiveTetragonalCell.Conventional: 'conventional'>
    >>> PrimitiveTetragonalCell("C₁")
    <PrimitiveTetragonalCell.C1: 'C1'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Conventional = "conventional"
    C1 = "C1"
    C2 = "C2"


@_own_methods
class BodyCentredTetragonalCell(_Written, _Read, _Default):
    """A cell of a ``tI`` lattice (ITA 2016 Table 1.5.1.1, pp. 77–78): the conventional cell I,
    the standard, the F-centred cell F₁ (a′ = a − b, b′ = a + b) or F₂, F₁ turned by the fourfold
    rotation about c, or the primitive cell t − a, t − b, t − c with t = (a + b + c)/2. Its value is
    its text, ``conventional``, ``primitive`` or the symbol of the table in ASCII (``F1``), which the
    class reads in any case and with the subscripts of print (``F₁``).

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``BodyCentredTetragonalCell``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.BodyCentredTetragonalCell.html>.

    >>> BodyCentredTetragonalCell.default()
    <BodyCentredTetragonalCell.Conventional: 'conventional'>
    >>> str(BodyCentredTetragonalCell.F2)
    'F2'
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Conventional = "conventional"
    F1 = "F1"
    F2 = "F2"
    Primitive = "primitive"


@_own_methods
class HexagonalCell(_Written, _Read, _Default):
    """A cell of an ``hP`` lattice (ITA 2016 Table 1.5.1.1, pp. 78–79): the conventional cell P,
    the standard; the orthohexagonal C-centred cells C₁, C₂, C₃; the triple hexagonal cells H₁,
    H₂, H₃; the triple rhombohedral cells D₁, D₂. The second and third of each kind are the first
    turned by the sixfold rotation about c, D₂ by the twofold. Its value is its text,
    ``conventional`` or the symbol of the table in ASCII (``C1``), which the class reads in any
    case and with the subscripts of print (``C₁``).

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``HexagonalCell``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.HexagonalCell.html>.

    >>> HexagonalCell.default()
    <HexagonalCell.Conventional: 'conventional'>
    >>> HexagonalCell("d1")
    <HexagonalCell.D1: 'D1'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Conventional = "conventional"
    C1 = "C1"
    C2 = "C2"
    C3 = "C3"
    H1 = "H1"
    H2 = "H2"
    H3 = "H3"
    D1 = "D1"
    D2 = "D2"


@_own_methods
class CentredCubicCell(_Written, _Read, _Default):
    """A cell of a ``cI`` or ``cF`` lattice (ITA 2016 Table 1.5.1.1, p. 77): the conventional cell,
    the standard, or the primitive cell that ITA gives for it. Its value is its text,
    ``conventional`` or ``primitive``, which the class reads in any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``CentredCubicCell``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.CentredCubicCell.html>.

    >>> CentredCubicCell.default()
    <CentredCubicCell.Conventional: 'conventional'>
    >>> str(CentredCubicCell.Primitive)
    'primitive'
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Conventional = "conventional"
    Primitive = "primitive"


class CentredOrthorhombicCell(_HashedVariant):
    """A cell of an ``oI`` or ``oF`` lattice (ITA 2016 Table 1.5.1.1, p. 77): the conventional
    cell in a setting, a member of `OrthorhombicSetting`, or the primitive cell of the standard
    setting. One class per variant, nested in this one; ``CentredOrthorhombicCell.default()`` is
    the conventional cell of the standard setting. It has no text form: print gives no symbol for
    all of its cells, and the crate makes up none.

    The crate's ``CentredOrthorhombicCell``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.CentredOrthorhombicCell.html>.

    >>> cell = CentredOrthorhombicCell.Conventional(OrthorhombicSetting.Cab)
    >>> match cell:
    ...     case CentredOrthorhombicCell.Conventional(setting):
    ...         print(setting)
    cab
    >>> CentredOrthorhombicCell.default() == CentredOrthorhombicCell.Conventional(OrthorhombicSetting.Abc)
    True
    """

    __slots__ = ()

    Conventional: TypeAlias = "_CentredOrthorhombicCellConventional"
    Primitive: TypeAlias = "_CentredOrthorhombicCellPrimitive"

    def __hash__(self) -> int:
        return _native.centred_orthorhombic_cell_hash(self)

    @staticmethod
    def default() -> CentredOrthorhombicCell:
        """The conventional cell of the standard setting (the crate's default).

        >>> CentredOrthorhombicCell.default()
        CentredOrthorhombicCell.Conventional(orthorhombic_setting=<OrthorhombicSetting.Abc: 'abc'>)
        """
        return cast("CentredOrthorhombicCell", _native.centred_orthorhombic_cell_default())


@final
@dataclass(frozen=True, eq=False)
class _CentredOrthorhombicCellConventional(CentredOrthorhombicCell):
    """The conventional cell in the setting `orthorhombic_setting`, a member of
    `OrthorhombicSetting`.

    >>> CentredOrthorhombicCell.Conventional(OrthorhombicSetting.Bca).orthorhombic_setting
    <OrthorhombicSetting.Bca: 'bca'>
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _CentredOrthorhombicCellPrimitive(CentredOrthorhombicCell):
    """The primitive cell of the standard setting.

    >>> CentredOrthorhombicCell.Primitive() == CentredOrthorhombicCell.Primitive()
    True
    """


_nest(CentredOrthorhombicCell, _CentredOrthorhombicCellConventional, "Conventional")
_nest(CentredOrthorhombicCell, _CentredOrthorhombicCellPrimitive, "Primitive")


class RhombohedralCell(_HashedVariant):
    """A cell of an ``hR`` lattice (ITA 2016 Table 1.5.1.1, pp. 78–80): the primitive cell of
    rhombohedral axes; a triple hexagonal cell, a member of `TripleHexagonalCell`, in the obverse
    or reverse setting, a member of `RhombohedralSetting`; or one of the C-centred monoclinic
    cells C₁, C₂, C₃ and the A-centred ones A₁, A₂, A₃, named by an index, not a cell choice
    (ITA 2016 Figs. 1.5.1.9 and 1.5.1.10, p. 82). One class per variant, nested in this one;
    ``RhombohedralCell.default()`` is R₁ in the obverse setting. It has no text form: print gives
    no symbol for all of its cells, and the crate makes up none.

    The crate's ``RhombohedralCell``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.RhombohedralCell.html>.

    >>> cell = RhombohedralCell.Hexagonal(TripleHexagonalCell.R2, RhombohedralSetting.Reverse)
    >>> match cell:
    ...     case RhombohedralCell.Hexagonal(triple, setting):
    ...         print(triple.name, setting)
    R2 reverse
    """

    __slots__ = ()

    Rhombohedral: TypeAlias = "_RhombohedralCellRhombohedral"
    Hexagonal: TypeAlias = "_RhombohedralCellHexagonal"
    C1: TypeAlias = "_RhombohedralCellC1"
    C2: TypeAlias = "_RhombohedralCellC2"
    C3: TypeAlias = "_RhombohedralCellC3"
    A1: TypeAlias = "_RhombohedralCellA1"
    A2: TypeAlias = "_RhombohedralCellA2"
    A3: TypeAlias = "_RhombohedralCellA3"

    def __hash__(self) -> int:
        return _native.rhombohedral_cell_hash(self)

    @staticmethod
    def default() -> RhombohedralCell:
        """The triple hexagonal cell R₁ in the obverse setting (the crate's default).

        >>> RhombohedralCell.default()
        RhombohedralCell.Hexagonal(triple_hexagonal_cell=<TripleHexagonalCell.R1: 'R1'>, rhombohedral_setting=<RhombohedralSetting.Obverse: 'obverse'>)
        """
        return cast("RhombohedralCell", _native.rhombohedral_cell_default())


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellRhombohedral(RhombohedralCell):
    """The primitive cell of rhombohedral axes.

    >>> RhombohedralCell.Rhombohedral() == RhombohedralCell.Rhombohedral()
    True
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellHexagonal(RhombohedralCell):
    """The triple hexagonal cell `triple_hexagonal_cell` in the setting `rhombohedral_setting`.

    >>> RhombohedralCell.default().rhombohedral_setting
    <RhombohedralSetting.Obverse: 'obverse'>
    """

    triple_hexagonal_cell: TripleHexagonalCell
    rhombohedral_setting: RhombohedralSetting


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC1(RhombohedralCell):
    """The C-centred monoclinic cell C₁, its unique axis b₁ along a twofold axis of the lattice.

    >>> RhombohedralCell.C1() == RhombohedralCell.C2()
    False
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC2(RhombohedralCell):
    """The C-centred monoclinic cell C₂, C₁ turned by the threefold rotation about c.

    >>> RhombohedralCell.C2()
    RhombohedralCell.C2()
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC3(RhombohedralCell):
    """The C-centred monoclinic cell C₃, C₁ turned twice by the threefold rotation.

    >>> RhombohedralCell.C3()
    RhombohedralCell.C3()
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA1(RhombohedralCell):
    """The A-centred monoclinic cell A₁, C₁ with unique axis c.

    >>> RhombohedralCell.A1()
    RhombohedralCell.A1()
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA2(RhombohedralCell):
    """The A-centred monoclinic cell A₂, C₂ with unique axis c.

    >>> RhombohedralCell.A2()
    RhombohedralCell.A2()
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA3(RhombohedralCell):
    """The A-centred monoclinic cell A₃, C₃ with unique axis c.

    >>> RhombohedralCell.A3()
    RhombohedralCell.A3()
    """


_nest(RhombohedralCell, _RhombohedralCellRhombohedral, "Rhombohedral")
_nest(RhombohedralCell, _RhombohedralCellHexagonal, "Hexagonal")
_nest(RhombohedralCell, _RhombohedralCellC1, "C1")
_nest(RhombohedralCell, _RhombohedralCellC2, "C2")
_nest(RhombohedralCell, _RhombohedralCellC3, "C3")
_nest(RhombohedralCell, _RhombohedralCellA1, "A1")
_nest(RhombohedralCell, _RhombohedralCellA2, "A2")
_nest(RhombohedralCell, _RhombohedralCellA3, "A3")


class LatticeCell(_HashedVariant):
    """A cell of a Bravais lattice of space: the lattice, one variant per symbol, and the cell it
    has, as ITA 2016 Table 1.5.1.1 (pp. 77–80) defines it, in the conventional cell of the
    standard setting; the changes between two cells of one lattice are those of the table. One
    class per variant, nested in this one, its field the cell of the lattice; the conventional
    cell of each lattice is `BravaisLattice.conventional_cell`. It has no text form: print gives
    no symbol for all of its cells, and the crate makes up none.

    The crate's ``LatticeCell``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.LatticeCell.html>.

    >>> conventional = LatticeCell.CF(CentredCubicCell.Conventional)
    >>> primitive = LatticeCell.CF(CentredCubicCell.Primitive)
    >>> conventional.change_to(primitive).linear_part()
    array([[Fraction(0, 1), Fraction(1, 2), Fraction(1, 2)],
           [Fraction(1, 2), Fraction(0, 1), Fraction(1, 2)],
           [Fraction(1, 2), Fraction(1, 2), Fraction(0, 1)]], dtype=object)
    >>> match primitive:
    ...     case LatticeCell.CF(cell):
    ...         print(cell.name)
    Primitive
    """

    __slots__ = ()

    AP: TypeAlias = "_LatticeCellAP"
    MP: TypeAlias = "_LatticeCellMP"
    MS: TypeAlias = "_LatticeCellMS"
    OP: TypeAlias = "_LatticeCellOP"
    OS: TypeAlias = "_LatticeCellOS"
    OI: TypeAlias = "_LatticeCellOI"
    OF: TypeAlias = "_LatticeCellOF"
    TP: TypeAlias = "_LatticeCellTP"
    TI: TypeAlias = "_LatticeCellTI"
    HP: TypeAlias = "_LatticeCellHP"
    HR: TypeAlias = "_LatticeCellHR"
    CP: TypeAlias = "_LatticeCellCP"
    CI: TypeAlias = "_LatticeCellCI"
    CF: TypeAlias = "_LatticeCellCF"

    def __hash__(self) -> int:
        return _native.lattice_cell_hash(self)

    def lattice(self) -> BravaisLattice:
        """The Bravais lattice of the cell.

        >>> LatticeCell.TI(BodyCentredTetragonalCell.Primitive).lattice()
        <BravaisLattice.TI: 'tI'>
        """
        return cast("BravaisLattice", _native.lattice_cell_lattice(self))

    def basis(self) -> FractionArray:
        """The basis of the cell in the conventional cell of the standard setting: the matrix
        whose columns are its basis vectors in a, b, c.

        >>> LatticeCell.CI(CentredCubicCell.Primitive).basis()
        array([[Fraction(-1, 2), Fraction(1, 2), Fraction(1, 2)],
               [Fraction(1, 2), Fraction(-1, 2), Fraction(1, 2)],
               [Fraction(1, 2), Fraction(1, 2), Fraction(-1, 2)]], dtype=object)
        """
        return cast("FractionArray", _native.lattice_cell_basis(self))

    def change_to(self, to: LatticeCell) -> CoordinateChange:
        """The change of coordinates from this cell to the cell `to` of the same lattice, P = B⁻¹·B′
        of their bases, the origin kept (ITA 2016 Table 1.5.1.1, pp. 77–80).

        Raises `InvalidInputError` for a cell of another Bravais lattice and `TypeError` for a
        value that is no `LatticeCell`.

        >>> LatticeCell.OP(OrthorhombicSetting.BaMinusC).change_to(LatticeCell.OP(OrthorhombicSetting.Abc)).linear_part()
        array([[Fraction(0, 1), Fraction(1, 1), Fraction(0, 1)],
               [Fraction(1, 1), Fraction(0, 1), Fraction(0, 1)],
               [Fraction(0, 1), Fraction(0, 1), Fraction(-1, 1)]], dtype=object)
        """
        return cast("CoordinateChange", _native.lattice_cell_change_to(self, to))


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellAP(LatticeCell):
    """A cell of ``aP``: the conventional cell only.

    >>> LatticeCell.AP().lattice()
    <BravaisLattice.AP: 'aP'>
    """


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellMP(LatticeCell):
    """A cell of ``mP``, the monoclinic cell `monoclinic_cell`, a `MonoclinicCell`.

    >>> LatticeCell.MP(MonoclinicCell.default()).monoclinic_cell.cell_choice
    <CellChoice.One: '1'>
    """

    monoclinic_cell: MonoclinicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellMS(LatticeCell):
    """A cell of ``mS``, the monoclinic cell `monoclinic_cell`, a `MonoclinicCell`.

    >>> LatticeCell.MS(MonoclinicCell.default()).lattice()
    <BravaisLattice.MS: 'mS'>
    """

    monoclinic_cell: MonoclinicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOP(LatticeCell):
    """A cell of ``oP``, the cell of the setting `orthorhombic_setting`, a member of
    `OrthorhombicSetting`.

    >>> LatticeCell.OP(OrthorhombicSetting.Cab).orthorhombic_setting
    <OrthorhombicSetting.Cab: 'cab'>
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOS(LatticeCell):
    """A cell of ``oS``, the cell of the setting `orthorhombic_setting`, a member of
    `OrthorhombicSetting`.

    >>> LatticeCell.OS(OrthorhombicSetting.Abc).lattice()
    <BravaisLattice.OS: 'oS'>
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOI(LatticeCell):
    """A cell of ``oI``, the cell `centred_orthorhombic_cell`, a `CentredOrthorhombicCell`.

    >>> LatticeCell.OI(CentredOrthorhombicCell.Primitive()).lattice()
    <BravaisLattice.OI: 'oI'>
    """

    centred_orthorhombic_cell: CentredOrthorhombicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOF(LatticeCell):
    """A cell of ``oF``, the cell `centred_orthorhombic_cell`, a `CentredOrthorhombicCell`.

    >>> LatticeCell.OF(CentredOrthorhombicCell.default()).lattice()
    <BravaisLattice.OF: 'oF'>
    """

    centred_orthorhombic_cell: CentredOrthorhombicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellTP(LatticeCell):
    """A cell of ``tP``, the cell `primitive_tetragonal_cell`, a member of
    `PrimitiveTetragonalCell`.

    >>> LatticeCell.TP(PrimitiveTetragonalCell.C1).lattice()
    <BravaisLattice.TP: 'tP'>
    """

    primitive_tetragonal_cell: PrimitiveTetragonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellTI(LatticeCell):
    """A cell of ``tI``, the cell `body_centred_tetragonal_cell`, a member of
    `BodyCentredTetragonalCell`.

    >>> LatticeCell.TI(BodyCentredTetragonalCell.F1).lattice()
    <BravaisLattice.TI: 'tI'>
    """

    body_centred_tetragonal_cell: BodyCentredTetragonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellHP(LatticeCell):
    """A cell of ``hP``, the cell `hexagonal_cell`, a member of `HexagonalCell`.

    >>> LatticeCell.HP(HexagonalCell.H1).lattice()
    <BravaisLattice.HP: 'hP'>
    """

    hexagonal_cell: HexagonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellHR(LatticeCell):
    """A cell of ``hR``, the cell `rhombohedral_cell`, a `RhombohedralCell`.

    >>> LatticeCell.HR(RhombohedralCell.Rhombohedral()).lattice()
    <BravaisLattice.HR: 'hR'>
    """

    rhombohedral_cell: RhombohedralCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCP(LatticeCell):
    """A cell of ``cP``: the conventional cell only.

    >>> LatticeCell.CP().lattice()
    <BravaisLattice.CP: 'cP'>
    """


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCI(LatticeCell):
    """A cell of ``cI``, the cell `centred_cubic_cell`, a member of `CentredCubicCell`.

    >>> LatticeCell.CI(CentredCubicCell.Conventional).lattice()
    <BravaisLattice.CI: 'cI'>
    """

    centred_cubic_cell: CentredCubicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCF(LatticeCell):
    """A cell of ``cF``, the cell `centred_cubic_cell`, a member of `CentredCubicCell`.

    >>> LatticeCell.CF(CentredCubicCell.Primitive).lattice()
    <BravaisLattice.CF: 'cF'>
    """

    centred_cubic_cell: CentredCubicCell


_nest(LatticeCell, _LatticeCellAP, "AP")
_nest(LatticeCell, _LatticeCellMP, "MP")
_nest(LatticeCell, _LatticeCellMS, "MS")
_nest(LatticeCell, _LatticeCellOP, "OP")
_nest(LatticeCell, _LatticeCellOS, "OS")
_nest(LatticeCell, _LatticeCellOI, "OI")
_nest(LatticeCell, _LatticeCellOF, "OF")
_nest(LatticeCell, _LatticeCellTP, "TP")
_nest(LatticeCell, _LatticeCellTI, "TI")
_nest(LatticeCell, _LatticeCellHP, "HP")
_nest(LatticeCell, _LatticeCellHR, "HR")
_nest(LatticeCell, _LatticeCellCP, "CP")
_nest(LatticeCell, _LatticeCellCI, "CI")
_nest(LatticeCell, _LatticeCellCF, "CF")
