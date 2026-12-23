"""Lattices in one, two and three dimensions: the parameters of a cell, the basis of a lattice in
Cartesian coordinates, the Bravais lattices with their cells, and the lattice systems.

- `CellParameters`, `PlaneCellParameters` and `CellAngles` hold the parameters of a cell;
  `CellRestrictions` says which of them a point group in a setting fixes, each named by a
  `CellParameter` or a `CellAngle`.
- `LatticeBasis` answers the metric tensor, the reciprocal basis, the vectors and angles of
  directions and faces, and which operations are symmetries of the lattice.
- `BravaisLattice` and `PlaneBravaisLattice` are the Bravais lattices, `LatticeSystem` and
  `PlaneLatticeSystem` their systems by point symmetry.
- `LatticeCell` is a cell of a Bravais lattice of space, with the change of coordinates to another
  cell of it; `MonoclinicCell`, `CentredOrthorhombicCell`, `PrimitiveTetragonalCell`,
  `BodyCentredTetragonalCell`, `HexagonalCell`, `RhombohedralCell` and `CentredCubicCell` are the
  cells of each kind of lattice, `UniqueAxis`, `CellChoice`, `OrthorhombicSetting`,
  `RhombohedralSetting` and `TripleHexagonalCell` the choices that name them.
- `AxialSystem` names the axes of a setting of a trigonal or hexagonal group.

The crystal systems and crystal families, which classify point groups, are in
`symcrys.crystal_classes` and `symcrys.plane_point_groups`. The conventions of the lattices follow
the International Tables for Crystallography; they are stated, each with its source, in
<https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md>,
"Classifications", "Changes of coordinates" (the cells), "Cartesian frame" and "Metric of a cell".

Guide: <https://manganite.github.io/symcrys/lattices.html>.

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
    """The axes on which a setting describes a trigonal or hexagonal group of space: hexagonal or
    rhombohedral ones.

    Hexagonal axes have c along the threefold or sixfold axis, and a and b of equal length normal to
    it, at 120° to each other. Rhombohedral axes have equal lengths and equal angles, and the
    threefold axis turns them into one another; only trigonal groups have settings on them. It
    selects a setting (``setting_with(axes=...)``). Made from its text,
    ``AxialSystem("rhombohedral axes")``, in any case, with white space around it and white space or
    a ``-`` between its words.

    Raises `ParseError` for a text that is neither of the two and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-conventional-coordinate-system-of-a-setting>.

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
    """The unique axis of a monoclinic cell, the one along the twofold axis or normal to the mirror
    plane: a, b (the standard) or c.

    It selects a setting of a monoclinic group (``setting_with(unique_axis=...)``) and a cell of a
    monoclinic lattice (`MonoclinicCell`). Made from its letter, ``UniqueAxis("c")``, in any case
    and with white space around it.

    Raises `ParseError` for a text that is none of its letters and `TypeError` for a value that is
    no `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

    >>> UniqueAxis("c")
    <UniqueAxis.C: 'c'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    A = "a"
    B = "b"
    C = "c"

    def letter(self) -> str:
        """The letter: ``a``, ``b`` or ``c``.

        >>> UniqueAxis.C.letter()
        'c'
        """
        return _native.unique_axis_letter(self.name)


class LatticeSystem(_Written, _Read, _Ordered):
    """A lattice system of space: the Bravais lattices that have the same point symmetry, the
    holohedry.

    It belongs to a lattice, not to the axes on which it is described: a lattice ``hR`` is
    rhombohedral on hexagonal axes too. A crystal is classified by its own symmetry, in a
    `CrystalSystem`; a trigonal crystal has a hexagonal or a rhombohedral lattice
    (`CrystalClass.lattice_systems`). Made from its name, ``LatticeSystem("rhombohedral")``, in any
    case and with white space around it; ``anorthic`` is read as triclinic. ``<`` orders them from
    triclinic to cubic.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices>.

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
        """The Bravais lattices of the system, such as ``cP``, ``cI`` and ``cF`` of the cubic one.

        >>> LatticeSystem.Cubic.bravais_lattices()
        [<BravaisLattice.CP: 'cP'>, <BravaisLattice.CI: 'cI'>, <BravaisLattice.CF: 'cF'>]
        """
        return cast("list[BravaisLattice]", _native.lattice_system_bravais_lattices(self.name))

    def holohedry(self) -> CrystalClass:
        """The holohedry, the point symmetry of the lattices of the system: ``-1``, ``2/m``,
        ``mmm``, ``4/mmm``, ``6/mmm``, ``-3m`` (rhombohedral) or ``m-3m``.

        >>> LatticeSystem.Hexagonal.holohedry()
        <CrystalClass.SixOverMmm: '6/mmm'>
        """
        return cast("CrystalClass", _native.lattice_system_holohedry(self.name))


class PlaneLatticeSystem(_Written, _Read, _Ordered):
    """A lattice system of the plane: the Bravais lattices that have the same point symmetry, the
    holohedry.

    A crystal of the plane is classified by its own symmetry, in a `PlaneCrystalSystem`; it has a
    lattice of the lattice system of the same name. Made from its name,
    ``PlaneLatticeSystem("rectangular")``, in any case and with white space around it. ``<`` orders
    them from oblique to hexagonal.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices>.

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
        """The Bravais lattices of the system, such as ``op`` and ``oc`` of the rectangular one.

        >>> PlaneLatticeSystem.Rectangular.bravais_lattices()
        [<PlaneBravaisLattice.Op: 'op'>, <PlaneBravaisLattice.Oc: 'oc'>]
        """
        return cast(
            "list[PlaneBravaisLattice]", _native.plane_lattice_system_bravais_lattices(self.name)
        )

    def holohedry(self) -> PlanePointGroup:
        """The holohedry, the point symmetry of the lattices of the system: ``2``, ``2mm``, ``4mm``
        or ``6mm``.

        >>> PlaneLatticeSystem.Square.holohedry()
        <PlanePointGroup.FourMm: '4mm'>
        """
        return cast("PlanePointGroup", _native.plane_lattice_system_holohedry(self.name))


class PlaneBravaisLattice(_Written, _Read):
    """One of the 5 Bravais lattices of the plane, by its symbol: ``mp`` oblique, ``op``
    rectangular, ``oc`` rectangular and centred, ``tp`` square, ``hp`` hexagonal.

    `PlaneGroup.bravais_lattice` gives the lattice of a plane group. Made from its symbol,
    ``PlaneBravaisLattice("oc")``, with white space around it but in its own case: ``mp`` is a
    lattice of the plane, ``mP`` one of space.

    Raises `ParseError` for a text that is none of its symbols and `TypeError` for a value that is
    no `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices>.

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
        """Whether the conventional cell holds a lattice point at its centre: `True` for ``oc``
        alone.

        >>> PlaneBravaisLattice.Oc.is_centred()
        True
        >>> PlaneBravaisLattice.Op.is_centred()
        False
        """
        return _native.plane_bravais_lattice_is_centred(self.name)


class BravaisLattice(_Written, _Read):
    """One of the 14 Bravais lattices of space, by its symbol, such as ``hR`` or ``cF``: a letter
    for the crystal family and a letter for the centring.

    The first letter is ``a`` triclinic, ``m`` monoclinic, ``o`` orthorhombic, ``t`` tetragonal,
    ``h`` hexagonal or ``c`` cubic; the second ``P`` primitive, ``S`` centred on one pair of faces,
    ``I`` body centred, ``F`` centred on all faces or ``R`` rhombohedral. Made from its symbol,
    ``BravaisLattice("hR")``, with white space around it but in its own case: ``mP`` is a lattice of
    space, ``mp`` one of the plane.

    Raises `ParseError` for a text that is none of its symbols and `TypeError` for a value that is
    no `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices>.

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
        """Whether the conventional cell holds lattice points besides its corners: `False` for
        ``aP``, ``mP``, ``oP``, ``tP``, ``hP`` and ``cP``, `True` for the others.

        The conventional cell of ``hR`` is the triple hexagonal cell R₁, so that ``hR`` is centred.

        >>> BravaisLattice.OI.is_centred()
        True
        >>> BravaisLattice.HR.is_centred()
        True
        >>> BravaisLattice.HP.is_centred()
        False
        """
        return _native.bravais_lattice_is_centred(self.name)

    def conventional_cell(self) -> LatticeCell:
        """The conventional cell of the lattice in its standard setting: for a monoclinic lattice
        with unique axis b and cell choice 1, for ``hR`` the triple hexagonal cell R₁, obverse.

        >>> BravaisLattice.OI.conventional_cell()
        LatticeCell.OI(centred_orthorhombic_cell=CentredOrthorhombicCell.Conventional(orthorhombic_setting=<OrthorhombicSetting.Abc: 'abc'>))
        """
        return cast("LatticeCell", _native.bravais_lattice_conventional_cell(self.name))


class CellParameter(_Written, _Read, _Ordered):
    """A parameter of a unit cell: the length of an edge, a, b or c, or an angle between two edges,
    α between b and c, β between a and c, γ between a and b.

    Made from its symbol or, for an angle, its name, ``CellParameter("α")`` or
    ``CellParameter("alpha")``, in any case and with white space around it, or from a `CellAngle`.
    ``<`` orders them a, b, c, α, β, γ.

    Raises `ParseError` for a text that is none of its symbols and names and `TypeError` for a value
    that is neither a `str` nor a `CellAngle`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions>.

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
        """The symbol: ``a``, ``b``, ``c``, ``α``, ``β`` or ``γ``.

        >>> CellParameter.Beta.symbol()
        'β'
        """
        return _native.cell_parameter_symbol(self.name)


class CellAngle(_Written, _Read, _Ordered):
    """An angle between two edges of a unit cell: α between b and c, β between a and c, γ between a
    and b.

    Made from its symbol or its name, ``CellAngle("γ")`` or ``CellAngle("gamma")``. Both are read in
    any case and with white space around them; ``<`` orders them α, β, γ.

    Raises `ParseError` for a text that is none of its symbols and names and `TypeError` for a value
    that is no `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions>.

    >>> CellAngle("gamma")
    <CellAngle.Gamma: 'γ'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Alpha = "α"
    Beta = "β"
    Gamma = "γ"

    def symbol(self) -> str:
        """The symbol: ``α``, ``β`` or ``γ``.

        >>> CellAngle.Alpha.symbol()
        'α'
        """
        return _native.cell_angle_symbol(self.name)


@_own_methods
class CellChoice(_Written, _Read, _Default):
    """One of the three choices of the edges normal to the unique axis of a monoclinic cell,
    numbered 1 (the standard), 2 and 3.

    They give the centred lattice ``mS`` a cell of another centring each: C, A and I with unique
    axis b; A, B and I with unique axis c; B, C and I with unique axis a. Made from its number,
    ``CellChoice(2)`` or ``CellChoice("2")``, the text with white space around it.

    Raises `ValueError` for another number, as an `int` or as a text (then its subclass
    `ParseError`), and `TypeError` for a value that is neither a `str` nor an `int`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
        """The number: 1, 2 or 3.

        >>> CellChoice.Two.number()
        2
        """
        return _native.cell_choice_number(self.name)


@_own_methods
class OrthorhombicSetting(_Written, _Read, _Default):
    """One of the six ways to name the axes of an orthorhombic cell.

    Its symbol gives the new axes a′, b′, c′ in the standard axes a, b, c, a reversed one with
    ``-``: ``cab`` is a′ = c, b′ = a, c′ = b, and ``ba-c`` is a′ = b, b′ = a, c′ = −c. Made from its
    symbol, ``OrthorhombicSetting("ba-c")``, in any case and with white space around it, but none in
    place of the ``-``, which is a sign.

    Raises `ParseError` for a text that is none of its symbols and `TypeError` for a value that is
    no `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
        """The matrix whose columns are the axes a′, b′, c′ of the setting in the standard axes a,
        b, c.

        >>> OrthorhombicSetting.Cab.basis()
        array([[0, 1, 0],
               [0, 0, 1],
               [1, 0, 0]])
        """
        return cast("IntArray", _native.orthorhombic_setting_basis(self.name))

    def symbol(self) -> str:
        """The symbol, such as ``ba-c``.

        >>> OrthorhombicSetting.MinusCba.symbol()
        '-cba'
        """
        return _native.orthorhombic_setting_symbol(self.name)


@_own_methods
class RhombohedralSetting(_Written, _Read, _Default):
    """How the triple hexagonal cell of a rhombohedral lattice ``hR`` is centred: obverse (the
    standard) or reverse.

    The obverse cell has lattice points at 0, 0, 0; 2/3, 1/3, 1/3 and 1/3, 2/3, 2/3, the reverse
    one, with the axes −a, −b, c of the obverse cell, at 0, 0, 0; 1/3, 2/3, 1/3 and 2/3, 1/3, 2/3.
    Made from its name, ``RhombohedralSetting("reverse")``, in any case and with white space around
    it.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

    >>> RhombohedralSetting("reverse")
    <RhombohedralSetting.Reverse: 'reverse'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Obverse = "obverse"
    Reverse = "reverse"


@_own_methods
class TripleHexagonalCell(_Written, _Read, _Default):
    """One of the three triple hexagonal cells R₁, R₂, R₃ of a rhombohedral lattice ``hR``, which
    have the axis c in common.

    In the axes of R₁ (the standard), R₂ has a′ = b, b′ = −a − b and R₃ a′ = −a − b, b′ = a. Whether
    the cell is obverse or reverse, a `RhombohedralSetting` says. Made from its name,
    ``TripleHexagonalCell("R1")``, in any case and with white space around it, the number also as a
    subscript (``R₁``).

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
    """A cell of a primitive tetragonal lattice ``tP``: the conventional cell, or a C-centred cell
    C₁ or C₂ of twice its volume.

    C₁ has the axes a′ = a − b, b′ = a + b, c′ = c, C₂ a′ = a + b, b′ = −a + b, c′ = c. Made from
    its name, ``PrimitiveTetragonalCell("conventional")`` or ``PrimitiveTetragonalCell("C1")``, in
    any case and with white space around it, the number also as a subscript (``C₁``).

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
    """A cell of a body-centred tetragonal lattice ``tI``: the conventional cell, an F-centred cell
    F₁ or F₂ of twice its volume, or a primitive cell.

    F₁ has the axes a′ = a − b, b′ = a + b, c′ = c, F₂ a′ = a + b, b′ = −a + b, c′ = c; the
    primitive cell has a′ = (−a + b + c)/2, b′ = (a − b + c)/2, c′ = (a + b − c)/2. Made from its
    name, ``BodyCentredTetragonalCell("conventional")``, ``BodyCentredTetragonalCell("F1")`` or
    ``BodyCentredTetragonalCell("primitive")``, in any case and with white space around it, the
    number also as a subscript (``F₁``).

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
    """A cell of a hexagonal lattice ``hP``: the conventional cell, or one of the larger cells C₁ to
    C₃, H₁ to H₃, D₁ and D₂.

    - C₁, C₂ and C₃ are orthohexagonal, C-centred with right angles, and have c′ = c:
      C₁ a′ = a, b′ = a + 2b; C₂ a′ = a + b, b′ = −a + b; C₃ a′ = b, b′ = −2a − b.
    - H₁, H₂ and H₃ are triple hexagonal and have c′ = c:
      H₁ a′ = a − b, b′ = a + 2b; H₂ a′ = 2a + b, b′ = −a + b; H₃ a′ = a + 2b, b′ = −2a − b.
    - D₁ and D₂ are triple rhombohedral:
      D₁ a′ = a + c, b′ = b + c, c′ = −a − b + c; D₂ a′ = −a + c, b′ = −b + c, c′ = a + b + c.

    Made from its name, ``HexagonalCell("conventional")`` or ``HexagonalCell("H1")``, in any case
    and with white space around it, the number also as a subscript (``C₁``).

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
    """A cell of a centred cubic lattice, ``cI`` or ``cF``: the conventional cell or a primitive
    cell.

    The primitive cell has for ``cI`` the axes a′ = (−a + b + c)/2, b′ = (a − b + c)/2,
    c′ = (a + b − c)/2, for ``cF`` a′ = (b + c)/2, b′ = (a + c)/2, c′ = (a + b)/2. Made from its
    name, ``CentredCubicCell("conventional")`` or ``CentredCubicCell("primitive")``, in any case and
    with white space around it.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
    """A cell of a centred orthorhombic lattice, ``oI`` or ``oF``: the conventional cell in one of
    the six settings, or a primitive cell.

    Made as one of its variants, ``CentredOrthorhombicCell.Conventional(OrthorhombicSetting.Cab)``
    or ``CentredOrthorhombicCell.Primitive()``.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
        """The standard cell, the conventional one in the setting ``abc``.

        >>> CentredOrthorhombicCell.default()
        CentredOrthorhombicCell.Conventional(orthorhombic_setting=<OrthorhombicSetting.Abc: 'abc'>)
        """
        return cast("CentredOrthorhombicCell", _native.centred_orthorhombic_cell_default())


@final
@dataclass(frozen=True, eq=False)
class _CentredOrthorhombicCellConventional(CentredOrthorhombicCell):
    """The conventional cell in the setting `orthorhombic_setting`.

    >>> CentredOrthorhombicCell.Conventional(OrthorhombicSetting.Bca).orthorhombic_setting
    <OrthorhombicSetting.Bca: 'bca'>
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _CentredOrthorhombicCellPrimitive(CentredOrthorhombicCell):
    """The primitive cell of the setting ``abc``: for ``oI`` a′ = (−a + b + c)/2,
    b′ = (a − b + c)/2, c′ = (a + b − c)/2, for ``oF`` a′ = (b + c)/2, b′ = (a + c)/2,
    c′ = (a + b)/2.

    >>> CentredOrthorhombicCell.Primitive() == CentredOrthorhombicCell.Primitive()
    True
    """


_nest(CentredOrthorhombicCell, _CentredOrthorhombicCellConventional, "Conventional")
_nest(CentredOrthorhombicCell, _CentredOrthorhombicCellPrimitive, "Primitive")


class RhombohedralCell(_HashedVariant):
    """A cell of a rhombohedral lattice ``hR``: the primitive cell of rhombohedral axes, a triple
    hexagonal cell R₁ to R₃, or a centred monoclinic cell C₁ to C₃, A₁ to A₃.

    In the axes a, b, c of the triple hexagonal cell R₁, obverse, the primitive cell has
    a′ = (2a + b + c)/3, b′ = (−a + b + c)/3, c′ = (−a − 2b + c)/3, and the C-centred cells with
    unique axis b have c′ = c and

    - C₁: a′ = (2a + b − 2c)/3, b′ = b;
    - C₂: a′ = (−a + b − 2c)/3, b′ = −a − b;
    - C₃: a′ = (−a − 2b − 2c)/3, b′ = a.

    The A-centred cells A₁ to A₃, with unique axis c, are C₁ to C₃ with the axes c′, a′, b′. ITA
    calls the three cells of a centring cell choices 1 to 3; unlike those of a `CellChoice`, they
    are centred alike.

    Made as one of its variants, ``RhombohedralCell.Rhombohedral()``,
    ``RhombohedralCell.Hexagonal(TripleHexagonalCell.R2, RhombohedralSetting.Reverse)`` or
    ``RhombohedralCell.C1()``.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
        """The standard cell, the triple hexagonal cell R₁, obverse.

        >>> RhombohedralCell.default()
        RhombohedralCell.Hexagonal(triple_hexagonal_cell=<TripleHexagonalCell.R1: 'R1'>, rhombohedral_setting=<RhombohedralSetting.Obverse: 'obverse'>)
        """
        return cast("RhombohedralCell", _native.rhombohedral_cell_default())


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellRhombohedral(RhombohedralCell):
    """The primitive cell of rhombohedral axes: a′ = (2a + b + c)/3, b′ = (−a + b + c)/3,
    c′ = (−a − 2b + c)/3 in the axes of the triple hexagonal cell R₁, obverse.

    >>> RhombohedralCell.Rhombohedral() == RhombohedralCell.Rhombohedral()
    True
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellHexagonal(RhombohedralCell):
    """The triple hexagonal cell `triple_hexagonal_cell`, obverse or reverse as
    `rhombohedral_setting` says.

    >>> RhombohedralCell.default().rhombohedral_setting
    <RhombohedralSetting.Obverse: 'obverse'>
    """

    triple_hexagonal_cell: TripleHexagonalCell
    rhombohedral_setting: RhombohedralSetting


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC1(RhombohedralCell):
    """The C-centred monoclinic cell C₁, unique axis b: a′ = (2a + b − 2c)/3, b′ = b, c′ = c. The
    axes a, b, c are those of the triple hexagonal cell R₁, obverse.

    >>> RhombohedralCell.C1() == RhombohedralCell.C2()
    False
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC2(RhombohedralCell):
    """The C-centred monoclinic cell C₂, unique axis b: a′ = (−a + b − 2c)/3, b′ = −a − b, c′ = c.
    The axes a, b, c are those of the triple hexagonal cell R₁, obverse.

    >>> RhombohedralCell.C2()
    RhombohedralCell.C2()
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC3(RhombohedralCell):
    """The C-centred monoclinic cell C₃, unique axis b: a′ = (−a − 2b − 2c)/3, b′ = a, c′ = c. The
    axes a, b, c are those of the triple hexagonal cell R₁, obverse.

    >>> RhombohedralCell.C3()
    RhombohedralCell.C3()
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA1(RhombohedralCell):
    """The A-centred monoclinic cell A₁, unique axis c: the axes c′, a′, b′ of C₁.

    >>> RhombohedralCell.A1()
    RhombohedralCell.A1()
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA2(RhombohedralCell):
    """The A-centred monoclinic cell A₂, unique axis c: the axes c′, a′, b′ of C₂.

    >>> RhombohedralCell.A2()
    RhombohedralCell.A2()
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA3(RhombohedralCell):
    """The A-centred monoclinic cell A₃, unique axis c: the axes c′, a′, b′ of C₃.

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
    """A cell of a Bravais lattice of space: it names the lattice and one of its usual cells.

    One lattice is described in many cells, the conventional one, primitive ones and larger ones;
    `change_to` gives the change of coordinates from one to another. Made as the variant of the
    lattice with its cell, ``LatticeCell.CF(CentredCubicCell.Primitive)``;
    `BravaisLattice.conventional_cell` gives the conventional cell of a lattice.

    Printed source: ITA 2016 Table 1.5.1.1 (pp. 77–80), which prints the main changes; the cell R
    from which it gives the monoclinic cells of ``hR`` is R₁, obverse.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.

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
        """The basis vectors of the cell, the columns of the matrix, in the axes a, b, c of the
        conventional cell of the lattice in its standard setting.

        >>> LatticeCell.CI(CentredCubicCell.Primitive).basis()
        array([[Fraction(-1, 2), Fraction(1, 2), Fraction(1, 2)],
               [Fraction(1, 2), Fraction(-1, 2), Fraction(1, 2)],
               [Fraction(1, 2), Fraction(1, 2), Fraction(-1, 2)]], dtype=object)
        """
        return cast("FractionArray", _native.lattice_cell_basis(self))

    def change_to(self, to: LatticeCell) -> CoordinateChange:
        """The change of coordinates from this cell to the cell `to` of the same lattice, exact and
        with the same origin.

        Its linear part P gives the axes of `to` in those of this cell, (a′, b′, c′) = (a, b, c)·P;
        the change back is ``to.change_to(cell)``.

        Raises `InvalidInputError` for a cell of another lattice and `TypeError` for a value that is
        no `LatticeCell`.

        >>> LatticeCell.OP(OrthorhombicSetting.BaMinusC).change_to(LatticeCell.OP(OrthorhombicSetting.Abc)).linear_part()
        array([[Fraction(0, 1), Fraction(1, 1), Fraction(0, 1)],
               [Fraction(1, 1), Fraction(0, 1), Fraction(0, 1)],
               [Fraction(0, 1), Fraction(0, 1), Fraction(-1, 1)]], dtype=object)
        """
        return cast("CoordinateChange", _native.lattice_cell_change_to(self, to))


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellAP(LatticeCell):
    """The conventional cell of the lattice ``aP``.

    >>> LatticeCell.AP().lattice()
    <BravaisLattice.AP: 'aP'>
    """


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellMP(LatticeCell):
    """A cell of the lattice ``mP``: the monoclinic cell `monoclinic_cell`.

    >>> LatticeCell.MP(MonoclinicCell.default()).monoclinic_cell.cell_choice
    <CellChoice.One: '1'>
    """

    monoclinic_cell: MonoclinicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellMS(LatticeCell):
    """A cell of the lattice ``mS``: the monoclinic cell `monoclinic_cell`.

    >>> LatticeCell.MS(MonoclinicCell.default()).lattice()
    <BravaisLattice.MS: 'mS'>
    """

    monoclinic_cell: MonoclinicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOP(LatticeCell):
    """A cell of the lattice ``oP``: the conventional cell in the setting `orthorhombic_setting`.

    >>> LatticeCell.OP(OrthorhombicSetting.Cab).orthorhombic_setting
    <OrthorhombicSetting.Cab: 'cab'>
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOS(LatticeCell):
    """A cell of the lattice ``oS``: the conventional cell in the setting `orthorhombic_setting`.

    >>> LatticeCell.OS(OrthorhombicSetting.Abc).lattice()
    <BravaisLattice.OS: 'oS'>
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOI(LatticeCell):
    """A cell of the lattice ``oI``: `centred_orthorhombic_cell`.

    >>> LatticeCell.OI(CentredOrthorhombicCell.Primitive()).lattice()
    <BravaisLattice.OI: 'oI'>
    """

    centred_orthorhombic_cell: CentredOrthorhombicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOF(LatticeCell):
    """A cell of the lattice ``oF``: `centred_orthorhombic_cell`.

    >>> LatticeCell.OF(CentredOrthorhombicCell.default()).lattice()
    <BravaisLattice.OF: 'oF'>
    """

    centred_orthorhombic_cell: CentredOrthorhombicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellTP(LatticeCell):
    """A cell of the lattice ``tP``: `primitive_tetragonal_cell`.

    >>> LatticeCell.TP(PrimitiveTetragonalCell.C1).lattice()
    <BravaisLattice.TP: 'tP'>
    """

    primitive_tetragonal_cell: PrimitiveTetragonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellTI(LatticeCell):
    """A cell of the lattice ``tI``: `body_centred_tetragonal_cell`.

    >>> LatticeCell.TI(BodyCentredTetragonalCell.F1).lattice()
    <BravaisLattice.TI: 'tI'>
    """

    body_centred_tetragonal_cell: BodyCentredTetragonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellHP(LatticeCell):
    """A cell of the lattice ``hP``: `hexagonal_cell`.

    >>> LatticeCell.HP(HexagonalCell.H1).lattice()
    <BravaisLattice.HP: 'hP'>
    """

    hexagonal_cell: HexagonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellHR(LatticeCell):
    """A cell of the lattice ``hR``: `rhombohedral_cell`.

    >>> LatticeCell.HR(RhombohedralCell.Rhombohedral()).lattice()
    <BravaisLattice.HR: 'hR'>
    """

    rhombohedral_cell: RhombohedralCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCP(LatticeCell):
    """The conventional cell of the lattice ``cP``.

    >>> LatticeCell.CP().lattice()
    <BravaisLattice.CP: 'cP'>
    """


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCI(LatticeCell):
    """A cell of the lattice ``cI``: `centred_cubic_cell`.

    >>> LatticeCell.CI(CentredCubicCell.Conventional).lattice()
    <BravaisLattice.CI: 'cI'>
    """

    centred_cubic_cell: CentredCubicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCF(LatticeCell):
    """A cell of the lattice ``cF``: `centred_cubic_cell`.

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
