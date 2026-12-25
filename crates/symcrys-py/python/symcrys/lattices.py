"""Lattices in one, two and three dimensions: the parameters of a cell, the basis of a lattice in
Cartesian coordinates, the Bravais lattices with their cells, and the lattice systems.

- `CellParameters`, `PlaneCellParameters` and `CellAngles` hold the parameters of a cell;
  `CellRestrictions` says which of them a point group in a setting fixes, each named by a
  `CellParameter` or a `CellAngle`.
- `LatticeBasis` answers the metric tensor, the volume, the reciprocal basis, the vectors and angles
  of directions and faces, the coefficients of a Cartesian vector, and which operations are
  symmetries of the lattice.
- `BravaisLattice` and `PlaneBravaisLattice` are the Bravais lattices, `LatticeSystem` and
  `PlaneLatticeSystem` their systems by point symmetry.
- `LatticeCell` is a cell of a Bravais lattice of space, with the change of coordinates to another
  cell of it; `MonoclinicCell`, `CentredOrthorhombicCell`, `PrimitiveTetragonalCell`,
  `BodyCentredTetragonalCell`, `HexagonalCell`, `RhombohedralCell` and `CentredCubicCell` are the
  cells of each kind of lattice, `UniqueAxis`, `CellChoice`, `OrthorhombicSetting`,
  `RhombohedralSetting` and `TripleHexagonalCell` the choices that name them.
- `AxialSystem` names the axes of a setting of a trigonal or hexagonal group.

The crystal systems and crystal families, which classify point groups, are in
`symcrys.crystal_classes` and `symcrys.plane_point_groups`.

Notes
-----
The conventions of the lattices follow the International Tables for Crystallography.

Guide: <https://manganite.github.io/symcrys/lattices.html>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

Examples
--------
The cubic cell of silicon, a = 5.431 Å, and the spacing of its lattice planes (111):

>>> import numpy as np
>>> from symcrys.lattices import CellParameters
>>> silicon = CellParameters(5.431, 5.431, 5.431, 90, 90, 90)
>>> vector = silicon.lattice_basis().reciprocal() @ [1, 1, 1]
>>> round(1 / float(np.linalg.norm(vector)), 3)
3.136

The lattice of silicon is ``cF``. The axes of its primitive cell in those of the cube:

>>> from symcrys.lattices import CentredCubicCell, LatticeCell
>>> cube = LatticeCell.CF(CentredCubicCell.Conventional)
>>> primitive = LatticeCell.CF(CentredCubicCell.Primitive)
>>> str(cube.change_to(primitive))
'1/2(b+c),1/2(a+c),1/2(a+b);0,0,0'

The point symmetry of a rhombohedral lattice, such as that of calcite:

>>> from symcrys.lattices import LatticeSystem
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
    threefold axis turns them into one another; only trigonal groups have settings on them. A member
    selects a setting (``setting_with(axes=...)``), and `Setting.axes` gives that of a setting of a
    crystal class or a magnetic point group.

    Parameters
    ----------
    value : str
        The text, ``hexagonal axes`` or ``rhombohedral axes``, in any case, with white space around
        it and white space or a ``-`` between its words.

    Raises
    ------
    ParseError
        For a text that is neither of the two.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.LatticeSystem : The classification of a lattice, whatever its axes.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-conventional-coordinate-system-of-a-setting>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    The class ``-3m``, that of calcite, on rhombohedral axes, where its threefold axis lies along
    [111]:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> from symcrys.lattices import AxialSystem
    >>> axes = AxialSystem.Rhombohedral
    >>> setting = CrystalClass("-3m").setting_with(axes=axes)
    >>> str(setting)
    '-3 2/m'
    >>> str(setting.symbol_positions()[0].directions[0].direction())
    '[111]'

    The axes of the settings of a trigonal class:

    >>> [str(setting.axes()) for setting in CrystalClass("3").settings()]
    ['hexagonal axes', 'rhombohedral axes']

    A member from its text:

    >>> AxialSystem("Hexagonal Axes")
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
    monoclinic lattice (`MonoclinicCell`).

    Parameters
    ----------
    value : str
        The letter, ``a``, ``b`` or ``c``, in any case and with white space around it.

    Raises
    ------
    ParseError
        For a text that is none of the letters.
    TypeError
        For a value that is no `str`.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The class ``2/m`` with unique axis c. Its twofold rotation is about c:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> from symcrys.lattices import UniqueAxis
    >>> setting = CrystalClass("2/m").setting_with(unique_axis=UniqueAxis.C)
    >>> setting.full_symbol(), str(setting.operations()[1])
    ('1 1 2/m', '-x,-y,z')

    A member from its letter:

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

        Returns
        -------
        str
            The letter.

        Examples
        --------
        The letter of the standard unique axis:

        >>> from symcrys.lattices import UniqueAxis
        >>> UniqueAxis.default().letter()
        'b'
        """
        return _native.unique_axis_letter(self.name)


class LatticeSystem(_Written, _Read, _Ordered):
    """A lattice system of space: the Bravais lattices that have the same point symmetry, the
    holohedry.

    It belongs to a lattice, not to the axes on which it is described: a lattice ``hR`` is
    rhombohedral on hexagonal axes too. A crystal is classified by its own symmetry, in a
    `CrystalSystem`; a trigonal crystal has a hexagonal or a rhombohedral lattice
    (`CrystalClass.lattice_systems`).

    Parameters
    ----------
    value : str
        The name, such as ``rhombohedral``, in any case and with white space around it; ``anorthic``
        is read as triclinic.

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.BravaisLattice : The Bravais lattices.
    symcrys.crystal_classes.CrystalSystem : The classification of a point group.

    Notes
    -----
    ``<`` orders them from triclinic to cubic.

    Guide: <https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    The lattice systems with the point symmetry of their lattices:

    >>> from symcrys.lattices import LatticeSystem
    >>> for system in LatticeSystem:
    ...     print(system, system.holohedry())
    triclinic -1
    monoclinic 2/m
    orthorhombic mmm
    tetragonal 4/mmm
    hexagonal 6/mmm
    rhombohedral -3m
    cubic m-3m

    Quartz and calcite are both trigonal crystals. The lattice of quartz is hexagonal, that of
    calcite rhombohedral, the two that a trigonal class acts on:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> [str(system) for system in CrystalClass("32").lattice_systems()]
    ['hexagonal', 'rhombohedral']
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

        Returns
        -------
        list of BravaisLattice
            The lattices, in the order of the members of `BravaisLattice`.

        Examples
        --------
        The four orthorhombic lattices:

        >>> from symcrys.lattices import LatticeSystem
        >>> lattices = LatticeSystem.Orthorhombic.bravais_lattices()
        >>> [str(lattice) for lattice in lattices]
        ['oP', 'oS', 'oI', 'oF']
        """
        return cast("list[BravaisLattice]", _native.lattice_system_bravais_lattices(self.name))

    def holohedry(self) -> CrystalClass:
        """The holohedry, the point symmetry of the lattices of the system: ``-1``, ``2/m``,
        ``mmm``, ``4/mmm``, ``6/mmm``, ``-3m`` (rhombohedral) or ``m-3m``.

        Returns
        -------
        CrystalClass
            The holohedry, a crystal class.

        Examples
        --------
        A hexagonal lattice has the point symmetry ``6/mmm``, also in a trigonal crystal such as
        quartz:

        >>> from symcrys.lattices import LatticeSystem
        >>> LatticeSystem.Hexagonal.holohedry()
        <CrystalClass.SixOverMmm: '6/mmm'>
        """
        return cast("CrystalClass", _native.lattice_system_holohedry(self.name))


class PlaneLatticeSystem(_Written, _Read, _Ordered):
    """A lattice system of the plane: the Bravais lattices that have the same point symmetry, the
    holohedry.

    A crystal of the plane is classified by its own symmetry, in a `PlaneCrystalSystem`; it has a
    lattice of the lattice system of the same name.

    Parameters
    ----------
    value : str
        The name, such as ``rectangular``, in any case and with white space around it.

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.PlaneBravaisLattice : The Bravais lattices of the plane.
    symcrys.plane_point_groups.PlaneCrystalSystem : The classification of a point group.

    Notes
    -----
    ``<`` orders them from oblique to hexagonal.

    Guide: <https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    The lattice systems of the plane with the point symmetry of their lattices:

    >>> from symcrys.lattices import PlaneLatticeSystem
    >>> for system in PlaneLatticeSystem:
    ...     print(system, system.holohedry())
    oblique 2
    rectangular 2mm
    square 4mm
    hexagonal 6mm
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Oblique = "oblique"
    Rectangular = "rectangular"
    Square = "square"
    Hexagonal = "hexagonal"

    def bravais_lattices(self) -> list[PlaneBravaisLattice]:
        """The Bravais lattices of the system, such as ``op`` and ``oc`` of the rectangular one.

        Returns
        -------
        list of PlaneBravaisLattice
            The lattices, a primitive one and in the rectangular system a centred one.

        Examples
        --------
        The rectangular lattices, primitive and centred:

        >>> from symcrys.lattices import PlaneLatticeSystem
        >>> lattices = PlaneLatticeSystem.Rectangular.bravais_lattices()
        >>> [str(lattice) for lattice in lattices]
        ['op', 'oc']
        """
        return cast(
            "list[PlaneBravaisLattice]", _native.plane_lattice_system_bravais_lattices(self.name)
        )

    def holohedry(self) -> PlanePointGroup:
        """The holohedry, the point symmetry of the lattices of the system: ``2``, ``2mm``, ``4mm``
        or ``6mm``.

        Returns
        -------
        PlanePointGroup
            The holohedry, a plane point group.

        Examples
        --------
        The point symmetry of a square lattice:

        >>> from symcrys.lattices import PlaneLatticeSystem
        >>> PlaneLatticeSystem.Square.holohedry()
        <PlanePointGroup.FourMm: '4mm'>
        """
        return cast("PlanePointGroup", _native.plane_lattice_system_holohedry(self.name))


class PlaneBravaisLattice(_Written, _Read):
    """One of the 5 Bravais lattices of the plane, by its symbol: ``mp`` oblique, ``op``
    rectangular, ``oc`` rectangular and centred, ``tp`` square, ``hp`` hexagonal.

    `PlaneGroup.bravais_lattice` gives the lattice of a plane group.

    Parameters
    ----------
    value : str
        The symbol, such as ``oc``, with white space around it but in its own case: ``mp`` is a
        lattice of the plane, ``mP`` one of space.

    Raises
    ------
    ParseError
        For a text that is none of the symbols.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.BravaisLattice : The Bravais lattices of space.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    The lattices of a primitive and of a centred plane group with mirror lines:

    >>> from symcrys.plane_groups import PlaneGroup
    >>> str(PlaneGroup("pm").bravais_lattice())
    'op'
    >>> str(PlaneGroup("cm").bravais_lattice())
    'oc'

    A member from its symbol:

    >>> from symcrys.lattices import PlaneBravaisLattice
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

        Returns
        -------
        str
            The symbol: a letter for the crystal family and one for the centring.

        Examples
        --------
        The symbol of the hexagonal lattice:

        >>> from symcrys.lattices import PlaneBravaisLattice
        >>> PlaneBravaisLattice.Hp.symbol()
        'hp'
        """
        return _native.plane_bravais_lattice_symbol(self.name)

    def is_centred(self) -> bool:
        """Whether the conventional cell holds a lattice point at its centre: `True` for ``oc``
        alone.

        Returns
        -------
        bool
            `True` for the centred rectangular lattice.

        Examples
        --------
        The two rectangular lattices:

        >>> from symcrys.lattices import PlaneBravaisLattice
        >>> PlaneBravaisLattice.Op.is_centred()
        False
        >>> PlaneBravaisLattice.Oc.is_centred()
        True
        """
        return _native.plane_bravais_lattice_is_centred(self.name)


class BravaisLattice(_Written, _Read):
    """One of the 14 Bravais lattices of space, by its symbol, such as ``hR`` or ``cF``: a letter
    for the crystal family and a letter for the centring.

    The first letter is ``a`` triclinic, ``m`` monoclinic, ``o`` orthorhombic, ``t`` tetragonal,
    ``h`` hexagonal or ``c`` cubic; the second ``P`` primitive, ``S`` centred on one pair of faces,
    ``I`` body centred, ``F`` centred on all faces or ``R`` rhombohedral.

    Parameters
    ----------
    value : str
        The symbol, such as ``hR``, with white space around it but in its own case: ``mP`` is a
        lattice of space, ``mp`` one of the plane.

    Raises
    ------
    ParseError
        For a text that is none of the symbols.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.PlaneBravaisLattice : The Bravais lattices of the plane.
    symcrys.lattices.LatticeCell : A cell of a Bravais lattice.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    The lattice of copper and of silicon, cubic and centred on all faces, from its symbol:

    >>> from symcrys.lattices import BravaisLattice
    >>> lattice = BravaisLattice("cF")
    >>> lattice, lattice.is_centred()
    (<BravaisLattice.CF: 'cF'>, True)

    The 14 lattices by their systems:

    >>> from symcrys.lattices import LatticeSystem
    >>> for system in LatticeSystem:
    ...     print(system, *system.bravais_lattices())
    triclinic aP
    monoclinic mP mS
    orthorhombic oP oS oI oF
    tetragonal tP tI
    hexagonal hP
    rhombohedral hR
    cubic cP cI cF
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

        Returns
        -------
        str
            The symbol: a letter for the crystal family and one for the centring.

        Examples
        --------
        The symbol of the body-centred tetragonal lattice:

        >>> from symcrys.lattices import BravaisLattice
        >>> BravaisLattice.TI.symbol()
        'tI'
        """
        return _native.bravais_lattice_symbol(self.name)

    def is_centred(self) -> bool:
        """Whether the conventional cell holds lattice points besides its corners: `False` for
        ``aP``, ``mP``, ``oP``, ``tP``, ``hP`` and ``cP``, `True` for the others.

        Returns
        -------
        bool
            `True` for a centred lattice. The conventional cell of ``hR`` is the triple hexagonal
            cell R₁, so that ``hR`` is centred.

        Examples
        --------
        The primitive and the centred lattices of the crystal family h:

        >>> from symcrys.lattices import BravaisLattice
        >>> BravaisLattice.HP.is_centred()
        False
        >>> BravaisLattice.HR.is_centred()
        True
        """
        return _native.bravais_lattice_is_centred(self.name)

    def conventional_cell(self) -> LatticeCell:
        """The conventional cell of the lattice in its standard setting: for a monoclinic lattice
        with unique axis b and cell choice 1, for ``hR`` the triple hexagonal cell R₁, obverse.

        Returns
        -------
        LatticeCell
            The cell, from which `LatticeCell.change_to` leads to the others.

        Examples
        --------
        The conventional cell of the lattice ``cI``, that of iron, and the change to its primitive
        cell:

        >>> from symcrys.lattices import BravaisLattice
        >>> from symcrys.lattices import CentredCubicCell, LatticeCell
        >>> cube = BravaisLattice("cI").conventional_cell()
        >>> cube == LatticeCell.CI(CentredCubicCell.Conventional)
        True
        >>> str(cube.change_to(LatticeCell.CI(CentredCubicCell.Primitive)))
        '1/2(-a+b+c),1/2(a-b+c),1/2(a+b-c);0,0,0'
        """
        return cast("LatticeCell", _native.bravais_lattice_conventional_cell(self.name))


class CellParameter(_Written, _Read, _Ordered):
    """A parameter of a unit cell: the length of an edge, a, b or c, or an angle between two edges,
    α between b and c, β between a and c, γ between a and b.

    Parameters
    ----------
    value : str or CellAngle
        The symbol or, for an angle, its name, ``α`` or ``alpha``, in any case and with white space
        around it, or the angle as a `CellAngle`.

    Raises
    ------
    ParseError
        For a text that is none of the symbols and names.
    TypeError
        For a value that is neither a `str` nor a `CellAngle`.

    See Also
    --------
    symcrys.lattices.CellParameters : The values of the parameters.
    symcrys.lattices.CellRestrictions : What the symmetry fixes of them.

    Notes
    -----
    ``<`` orders them a, b, c, α, β, γ.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions>.

    Examples
    --------
    The parameters that a cubic crystal leaves to be determined:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> setting = CrystalClass("m-3m").standard_setting()
    >>> setting.cell_restrictions().parameters
    [<CellParameter.A: 'a'>]

    A member from its name, and from an angle:

    >>> from symcrys.lattices import CellAngle, CellParameter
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

        Returns
        -------
        str
            The symbol.

        Examples
        --------
        The symbol of the monoclinic angle:

        >>> from symcrys.lattices import CellParameter
        >>> CellParameter.Beta.symbol()
        'β'
        """
        return _native.cell_parameter_symbol(self.name)


class CellAngle(_Written, _Read, _Ordered):
    """An angle between two edges of a unit cell: α between b and c, β between a and c, γ between a
    and b.

    Parameters
    ----------
    value : str
        The symbol or the name, ``γ`` or ``gamma``, in any case and with white space around it.

    Raises
    ------
    ParseError
        For a text that is none of the symbols and names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.CellAngles : The values of the angles of a cell.

    Notes
    -----
    ``<`` orders them α, β, γ.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions>.

    Examples
    --------
    The angles that a hexagonal crystal fixes, with their values:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> setting = CrystalClass("6").standard_setting()
    >>> for angle, value in setting.cell_restrictions().fixed_angles:
    ...     print(repr(angle), value)
    <CellAngle.Alpha: 'α'> 90.0
    <CellAngle.Beta: 'β'> 90.0
    <CellAngle.Gamma: 'γ'> 120.0

    A member from its name:

    >>> from symcrys.lattices import CellAngle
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

        Returns
        -------
        str
            The symbol.

        Examples
        --------
        The symbol of the angle between b and c:

        >>> from symcrys.lattices import CellAngle
        >>> CellAngle.Alpha.symbol()
        'α'
        """
        return _native.cell_angle_symbol(self.name)


@_own_methods
class CellChoice(_Written, _Read, _Default):
    """One of the three choices of the edges normal to the unique axis of a monoclinic cell,
    numbered 1 (the standard), 2 and 3.

    They give the centred lattice ``mS`` a cell of another centring each: C, A and I with unique
    axis b; A, B and I with unique axis c; B, C and I with unique axis a.

    Parameters
    ----------
    value : int or str
        The number, 1, 2 or 3, or its text, ``2``, with white space around it.

    Raises
    ------
    InvalidInputError
        For another number.
    ParseError
        For a text that is none of the numbers.
    TypeError
        For a value that is neither a `str` nor an `int`.

    See Also
    --------
    symcrys.lattices.MonoclinicCell : The cell, with its unique axis.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The change from cell choice 1 to 3 of a monoclinic lattice with unique axis b. For the space
    group P2₁/c it leads to P2₁/a:

    >>> from symcrys.lattices import CellChoice, LatticeCell
    >>> from symcrys.lattices import MonoclinicCell, UniqueAxis
    >>> first = LatticeCell.MP(MonoclinicCell(UniqueAxis.B, CellChoice.One))
    >>> third = LatticeCell.MP(MonoclinicCell(UniqueAxis.B, CellChoice(3)))
    >>> str(first.change_to(third))
    'c,b,-a-c;0,0,0'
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

        Returns
        -------
        int
            The number.

        Examples
        --------
        The number of the second cell choice:

        >>> from symcrys.lattices import CellChoice
        >>> CellChoice.Two.number()
        2
        """
        return _native.cell_choice_number(self.name)


@_own_methods
class OrthorhombicSetting(_Written, _Read, _Default):
    """One of the six ways to name the axes of an orthorhombic cell.

    Its symbol gives the new axes a′, b′, c′ in the standard axes a, b, c, a reversed one with
    ``-``: ``cab`` is a′ = c, b′ = a, c′ = b, and ``ba-c`` is a′ = b, b′ = a, c′ = −c.

    Parameters
    ----------
    value : str
        The symbol, such as ``ba-c``, in any case and with white space around it, but none in place
        of the ``-``, which is a sign.

    Raises
    ------
    ParseError
        For a text that is none of the symbols.
    TypeError
        For a value that is no `str`.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The space group Pnma is called Pbnm on the axes ``cab``. The change of coordinates between the
    two:

    >>> from symcrys.lattices import LatticeCell, OrthorhombicSetting
    >>> standard = LatticeCell.OP(OrthorhombicSetting.Abc)
    >>> str(standard.change_to(LatticeCell.OP(OrthorhombicSetting("cab"))))
    'c,a,b;0,0,0'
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

        Returns
        -------
        ndarray of int
            The matrix, of the determinant 1.

        Examples
        --------
        The axes of the setting ``cab``, c, a and b:

        >>> from symcrys.lattices import OrthorhombicSetting
        >>> OrthorhombicSetting.Cab.basis()
        array([[0, 1, 0],
               [0, 0, 1],
               [1, 0, 0]])
        """
        return cast("IntArray", _native.orthorhombic_setting_basis(self.name))

    def symbol(self) -> str:
        """The symbol, such as ``ba-c``.

        Returns
        -------
        str
            The symbol: the three new axes in the standard ones.

        Examples
        --------
        The symbols of the six settings:

        >>> from symcrys.lattices import OrthorhombicSetting
        >>> [setting.symbol() for setting in OrthorhombicSetting]
        ['abc', 'ba-c', 'cab', '-cba', 'bca', 'a-cb']
        """
        return _native.orthorhombic_setting_symbol(self.name)


@_own_methods
class RhombohedralSetting(_Written, _Read, _Default):
    """How the triple hexagonal cell of a rhombohedral lattice ``hR`` is centred: obverse (the
    standard) or reverse.

    The obverse cell has lattice points at 0, 0, 0; 2/3, 1/3, 1/3 and 1/3, 2/3, 2/3, the reverse
    one, with the axes −a, −b, c of the obverse cell, at 0, 0, 0; 1/3, 2/3, 1/3 and 2/3, 1/3, 2/3.

    Parameters
    ----------
    value : str
        The name, ``obverse`` or ``reverse``, in any case and with white space around it.

    Raises
    ------
    ParseError
        For a text that is neither of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.RhombohedralCell : The cells of a rhombohedral lattice.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The centring point 2/3, 1/3, 1/3 of the obverse cell has the coordinates −2/3, −1/3, 1/3 in the
    reverse one, which are 1/3, 2/3, 1/3 modulo the lattice:

    >>> from fractions import Fraction
    >>> from symcrys.lattices import LatticeCell, RhombohedralCell
    >>> from symcrys.lattices import RhombohedralSetting, TripleHexagonalCell
    >>> reverse = RhombohedralCell.Hexagonal(
    ...     TripleHexagonalCell.R1, RhombohedralSetting.Reverse
    ... )
    >>> obverse = LatticeCell.HR(RhombohedralCell.default())
    >>> change = obverse.change_to(LatticeCell.HR(reverse))
    >>> third = Fraction(1, 3)
    >>> print(*change.point([2 * third, third, third]))
    -2/3 -1/3 1/3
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
    the cell is obverse or reverse, a `RhombohedralSetting` says.

    Parameters
    ----------
    value : str
        The name, such as ``R1``, in any case and with white space around it, the number also as a
        subscript (``R₁``).

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.RhombohedralCell : The cells of a rhombohedral lattice.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The axes of the cell R₂ in those of the conventional cell R₁, turned by 120° about c:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> from symcrys.lattices import RhombohedralSetting, TripleHexagonalCell
    >>> second = RhombohedralCell.Hexagonal(
    ...     TripleHexagonalCell("R2"), RhombohedralSetting.Obverse
    ... )
    >>> conventional = BravaisLattice("hR").conventional_cell()
    >>> str(conventional.change_to(LatticeCell.HR(second)))
    'b,-a-b,c;0,0,0'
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

    C₁ has the axes a′ = a − b, b′ = a + b, c′ = c, C₂ a′ = a + b, b′ = −a + b, c′ = c.

    Parameters
    ----------
    value : str
        The name, ``conventional``, ``C1`` or ``C2``, in any case and with white space around it,
        the number also as a subscript (``C₁``).

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.LatticeCell : The cell with its lattice, and the change to another cell.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The axes of the C-centred cell C₁, turned by 45° about c:

    >>> from symcrys.lattices import LatticeCell, PrimitiveTetragonalCell
    >>> cell = LatticeCell.TP(PrimitiveTetragonalCell.Conventional)
    >>> centred = LatticeCell.TP(PrimitiveTetragonalCell("C1"))
    >>> str(cell.change_to(centred))
    'a-b,a+b,c;0,0,0'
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
    primitive cell has a′ = (−a + b + c)/2, b′ = (a − b + c)/2, c′ = (a + b − c)/2.

    Parameters
    ----------
    value : str
        The name, ``conventional``, ``F1``, ``F2`` or ``primitive``, in any case and with white
        space around it, the number also as a subscript (``F₁``).

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.LatticeCell : The cell with its lattice, and the change to another cell.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The axes of the F-centred cell F₁ and of the primitive cell:

    >>> from symcrys.lattices import BodyCentredTetragonalCell, LatticeCell
    >>> cell = LatticeCell.TI(BodyCentredTetragonalCell.Conventional)
    >>> for name in ("F1", "primitive"):
    ...     other = LatticeCell.TI(BodyCentredTetragonalCell(name))
    ...     print(cell.change_to(other))
    a-b,a+b,c;0,0,0
    1/2(-a+b+c),1/2(a-b+c),1/2(a+b-c);0,0,0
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

    - C₁, C₂ and C₃ are orthohexagonal, C-centred with right angles, and have c′ = c: C₁ a′ = a, b′
      = a + 2b; C₂ a′ = a + b, b′ = −a + b; C₃ a′ = b, b′ = −2a − b.
    - H₁, H₂ and H₃ are triple hexagonal and have c′ = c: H₁ a′ = a − b, b′ = a + 2b; H₂ a′ = 2a +
      b, b′ = −a + b; H₃ a′ = a + 2b, b′ = −2a − b.
    - D₁ and D₂ are triple rhombohedral: D₁ a′ = a + c, b′ = b + c, c′ = −a − b + c; D₂ a′ = −a + c,
      b′ = −b + c, c′ = a + b + c.

    Parameters
    ----------
    value : str
        The name, such as ``conventional`` or ``H1``, in any case and with white space around it,
        the number also as a subscript (``C₁``).

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.LatticeCell : The cell with its lattice, and the change to another cell.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The axes of the orthohexagonal cell C₁ and of the triple hexagonal cell H₁, which is turned by
    30° about c:

    >>> from symcrys.lattices import HexagonalCell, LatticeCell
    >>> cell = LatticeCell.HP(HexagonalCell.Conventional)
    >>> str(cell.change_to(LatticeCell.HP(HexagonalCell("C1"))))
    'a,a+2b,c;0,0,0'
    >>> str(cell.change_to(LatticeCell.HP(HexagonalCell("H1"))))
    'a-b,a+2b,c;0,0,0'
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

    The primitive cell has for ``cI`` the axes a′ = (−a + b + c)/2, b′ = (a − b + c)/2, c′ = (a + b
    − c)/2, for ``cF`` a′ = (b + c)/2, b′ = (a + c)/2, c′ = (a + b)/2.

    Parameters
    ----------
    value : str
        The name, ``conventional`` or ``primitive``, in any case and with white space around it.

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    symcrys.lattices.LatticeCell : The cell with its lattice, and the change to another cell.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The primitive cell of the lattice ``cF``, that of copper, whose volume is a quarter of the cube:

    >>> import numpy as np
    >>> from symcrys.lattices import CentredCubicCell, LatticeCell
    >>> cube = LatticeCell.CF(CentredCubicCell.Conventional)
    >>> primitive = LatticeCell.CF(CentredCubicCell("primitive"))
    >>> change = cube.change_to(primitive)
    >>> str(change)
    '1/2(b+c),1/2(a+c),1/2(a+b);0,0,0'
    >>> round(float(np.linalg.det(change.linear_part().astype(float))), 3)
    0.25
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Conventional = "conventional"
    Primitive = "primitive"


class CentredOrthorhombicCell(_HashedVariant):
    """A cell of a centred orthorhombic lattice, ``oI`` or ``oF``: the conventional cell in one of
    the six settings, or a primitive cell.

    It is made as one of its variants, ``CentredOrthorhombicCell.Conventional(setting)`` or
    ``CentredOrthorhombicCell.Primitive()``.

    Raises
    ------
    TypeError
        For a field of another type, or where the class itself is called in place of a variant.

    See Also
    --------
    symcrys.lattices.LatticeCell : The cell with its lattice, and the change to another cell.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The conventional cell of the lattice ``oI``, and the axes of its primitive cell:

    >>> from symcrys.lattices import CentredOrthorhombicCell, LatticeCell
    >>> conventional = LatticeCell.OI(CentredOrthorhombicCell.default())
    >>> primitive = LatticeCell.OI(CentredOrthorhombicCell.Primitive())
    >>> str(conventional.change_to(primitive))
    '1/2(-a+b+c),1/2(a-b+c),1/2(a+b-c);0,0,0'

    A cell in another setting. ``match`` reads the setting back:

    >>> from symcrys.lattices import OrthorhombicSetting
    >>> cell = CentredOrthorhombicCell.Conventional(OrthorhombicSetting.Cab)
    >>> match cell:
    ...     case CentredOrthorhombicCell.Conventional(setting):
    ...         print(setting)
    cab
    """

    __slots__ = ()

    Conventional: TypeAlias = "_CentredOrthorhombicCellConventional"
    Primitive: TypeAlias = "_CentredOrthorhombicCellPrimitive"

    def __hash__(self) -> int:
        return _native.centred_orthorhombic_cell_hash(self)

    @staticmethod
    def default() -> CentredOrthorhombicCell:
        """The standard cell, the conventional one in the setting ``abc``.

        Returns
        -------
        CentredOrthorhombicCell
            The cell.

        Examples
        --------
        The setting of the standard cell:

        >>> from symcrys.lattices import CentredOrthorhombicCell
        >>> CentredOrthorhombicCell.default().orthorhombic_setting
        <OrthorhombicSetting.Abc: 'abc'>
        """
        return cast("CentredOrthorhombicCell", _native.centred_orthorhombic_cell_default())


@final
@dataclass(frozen=True, eq=False)
class _CentredOrthorhombicCellConventional(CentredOrthorhombicCell):
    """The conventional cell in the setting `orthorhombic_setting`.

    Parameters
    ----------
    orthorhombic_setting : OrthorhombicSetting
        How the axes are named.

    Examples
    --------
    The axes of the cell in the setting ``cab`` in those of the standard one, for the lattice
    ``oF``:

    >>> from symcrys.lattices import CentredOrthorhombicCell, LatticeCell
    >>> from symcrys.lattices import OrthorhombicSetting
    >>> cell = CentredOrthorhombicCell.Conventional(OrthorhombicSetting.Cab)
    >>> standard = LatticeCell.OF(CentredOrthorhombicCell.default())
    >>> str(standard.change_to(LatticeCell.OF(cell)))
    'c,a,b;0,0,0'
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _CentredOrthorhombicCellPrimitive(CentredOrthorhombicCell):
    """The primitive cell of the setting ``abc``: for ``oI`` a′ = (−a + b + c)/2, b′ = (a − b +
    c)/2, c′ = (a + b − c)/2, for ``oF`` a′ = (b + c)/2, b′ = (a + c)/2, c′ = (a + b)/2.

    Examples
    --------
    The axes of the primitive cell of the lattice ``oF``:

    >>> from symcrys.lattices import CentredOrthorhombicCell, LatticeCell
    >>> conventional = LatticeCell.OF(CentredOrthorhombicCell.default())
    >>> primitive = LatticeCell.OF(CentredOrthorhombicCell.Primitive())
    >>> str(conventional.change_to(primitive))
    '1/2(b+c),1/2(a+c),1/2(a+b);0,0,0'
    """


_nest(CentredOrthorhombicCell, _CentredOrthorhombicCellConventional, "Conventional")
_nest(CentredOrthorhombicCell, _CentredOrthorhombicCellPrimitive, "Primitive")


class RhombohedralCell(_HashedVariant):
    """A cell of a rhombohedral lattice ``hR``: the primitive cell of rhombohedral axes, a triple
    hexagonal cell R₁ to R₃, or a centred monoclinic cell C₁ to C₃, A₁ to A₃.

    In the axes a, b, c of the triple hexagonal cell R₁, obverse, the primitive cell has a′ = (2a +
    b + c)/3, b′ = (−a + b + c)/3, c′ = (−a − 2b + c)/3, and the C-centred cells with unique axis b
    have c′ = c and

    - C₁: a′ = (2a + b − 2c)/3, b′ = b;
    - C₂: a′ = (−a + b − 2c)/3, b′ = −a − b;
    - C₃: a′ = (−a − 2b − 2c)/3, b′ = a.

    The A-centred cells A₁ to A₃, with unique axis c, are C₁ to C₃ with the axes c′, a′, b′.

    It is made as one of its variants, such as ``RhombohedralCell.Rhombohedral()``,
    ``RhombohedralCell.C1()`` or ``RhombohedralCell.Hexagonal(cell, setting)``.

    Raises
    ------
    TypeError
        For a field of another type, or where the class itself is called in place of a variant.

    See Also
    --------
    symcrys.lattices.LatticeCell : The cell with its lattice, and the change to another cell.

    Notes
    -----
    The International Tables call the three cells of a centring cell choices 1 to 3; unlike those of
    a `CellChoice`, they are centred alike.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The rhombohedral cell of calcite from its hexagonal one, a = 4.990 Å and c = 17.062 Å. The
    change of coordinates gives the metric tensor, and this the edge and the angle:

    >>> import numpy as np
    >>> from symcrys.lattices import CellParameters, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> hexagonal = LatticeCell.HR(RhombohedralCell.default())
    >>> primitive = LatticeCell.HR(RhombohedralCell.Rhombohedral())
    >>> change = hexagonal.change_to(primitive)
    >>> str(change)
    '1/3(2a+b+c),1/3(-a+b+c),1/3(-a-2b+c);0,0,0'
    >>> calcite = CellParameters(4.990, 4.990, 17.062, 90, 90, 120)
    >>> g = change.metric(calcite.lattice_basis().metric())
    >>> round(float(np.sqrt(g[0, 0])), 3)
    6.375
    >>> round(float(np.degrees(np.arccos(g[0, 1] / g[0, 0]))), 2)
    46.08

    A triple hexagonal cell. ``match`` reads its fields back:

    >>> from symcrys.lattices import RhombohedralSetting, TripleHexagonalCell
    >>> cell = RhombohedralCell.Hexagonal(
    ...     TripleHexagonalCell.R2, RhombohedralSetting.Reverse
    ... )
    >>> match cell:
    ...     case RhombohedralCell.Hexagonal(triple, setting):
    ...         print(triple, setting)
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

        Returns
        -------
        RhombohedralCell
            The cell.

        Examples
        --------
        The fields of the standard cell:

        >>> from symcrys.lattices import RhombohedralCell
        >>> cell = RhombohedralCell.default()
        >>> str(cell.triple_hexagonal_cell), str(cell.rhombohedral_setting)
        ('R1', 'obverse')
        """
        return cast("RhombohedralCell", _native.rhombohedral_cell_default())


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellRhombohedral(RhombohedralCell):
    """The primitive cell of rhombohedral axes: a′ = (2a + b + c)/3, b′ = (−a + b + c)/3, c′ = (−a −
    2b + c)/3 in the axes of the triple hexagonal cell R₁, obverse.

    Examples
    --------
    Its axes in those of the conventional cell:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> hexagonal = BravaisLattice("hR").conventional_cell()
    >>> cell = LatticeCell.HR(RhombohedralCell.Rhombohedral())
    >>> str(hexagonal.change_to(cell))
    '1/3(2a+b+c),1/3(-a+b+c),1/3(-a-2b+c);0,0,0'
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellHexagonal(RhombohedralCell):
    """The triple hexagonal cell `triple_hexagonal_cell`, obverse or reverse as
    `rhombohedral_setting` says.

    Parameters
    ----------
    triple_hexagonal_cell : TripleHexagonalCell
        Which of the cells R₁, R₂ and R₃.
    rhombohedral_setting : RhombohedralSetting
        How it is centred, obverse or reverse.

    Examples
    --------
    The conventional cell is the cell R₁, obverse:

    >>> from symcrys.lattices import RhombohedralCell
    >>> from symcrys.lattices import RhombohedralSetting, TripleHexagonalCell
    >>> cell = RhombohedralCell.Hexagonal(
    ...     TripleHexagonalCell.R1, RhombohedralSetting.Obverse
    ... )
    >>> cell == RhombohedralCell.default()
    True
    """

    triple_hexagonal_cell: TripleHexagonalCell
    rhombohedral_setting: RhombohedralSetting


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC1(RhombohedralCell):
    """The C-centred monoclinic cell C₁, unique axis b: a′ = (2a + b − 2c)/3, b′ = b, c′ = c. The
    axes a, b, c are those of the triple hexagonal cell R₁, obverse.

    Examples
    --------
    Its axes in those of the conventional cell:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> hexagonal = BravaisLattice("hR").conventional_cell()
    >>> cell = LatticeCell.HR(RhombohedralCell.C1())
    >>> str(hexagonal.change_to(cell))
    '1/3(2a+b-2c),b,c;0,0,0'
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC2(RhombohedralCell):
    """The C-centred monoclinic cell C₂, unique axis b: a′ = (−a + b − 2c)/3, b′ = −a − b, c′ = c.
    The axes a, b, c are those of the triple hexagonal cell R₁, obverse.

    Examples
    --------
    Its axes in those of the conventional cell:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> hexagonal = BravaisLattice("hR").conventional_cell()
    >>> cell = LatticeCell.HR(RhombohedralCell.C2())
    >>> str(hexagonal.change_to(cell))
    '1/3(-a+b-2c),-a-b,c;0,0,0'
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellC3(RhombohedralCell):
    """The C-centred monoclinic cell C₃, unique axis b: a′ = (−a − 2b − 2c)/3, b′ = a, c′ = c. The
    axes a, b, c are those of the triple hexagonal cell R₁, obverse.

    Examples
    --------
    Its axes in those of the conventional cell:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> hexagonal = BravaisLattice("hR").conventional_cell()
    >>> cell = LatticeCell.HR(RhombohedralCell.C3())
    >>> str(hexagonal.change_to(cell))
    '1/3(-a-2b-2c),a,c;0,0,0'
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA1(RhombohedralCell):
    """The A-centred monoclinic cell A₁, unique axis c: the axes c′, a′, b′ of C₁.

    Examples
    --------
    Its axes in those of the conventional cell:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> hexagonal = BravaisLattice("hR").conventional_cell()
    >>> cell = LatticeCell.HR(RhombohedralCell.A1())
    >>> str(hexagonal.change_to(cell))
    'c,1/3(2a+b-2c),b;0,0,0'
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA2(RhombohedralCell):
    """The A-centred monoclinic cell A₂, unique axis c: the axes c′, a′, b′ of C₂.

    Examples
    --------
    Its axes in those of the conventional cell:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> hexagonal = BravaisLattice("hR").conventional_cell()
    >>> cell = LatticeCell.HR(RhombohedralCell.A2())
    >>> str(hexagonal.change_to(cell))
    'c,1/3(-a+b-2c),-a-b;0,0,0'
    """


@final
@dataclass(frozen=True, eq=False)
class _RhombohedralCellA3(RhombohedralCell):
    """The A-centred monoclinic cell A₃, unique axis c: the axes c′, a′, b′ of C₃.

    Examples
    --------
    Its axes in those of the conventional cell:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> from symcrys.lattices import RhombohedralCell
    >>> hexagonal = BravaisLattice("hR").conventional_cell()
    >>> cell = LatticeCell.HR(RhombohedralCell.A3())
    >>> str(hexagonal.change_to(cell))
    'c,1/3(-a-2b-2c),a;0,0,0'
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
    `change_to` gives the change of coordinates from one to another. A cell is made as the variant
    of the lattice with its cell, ``LatticeCell.CF(CentredCubicCell.Primitive)``;
    `BravaisLattice.conventional_cell` gives the conventional cell of a lattice.

    Raises
    ------
    TypeError
        For a field of another type, or where the class itself is called in place of a variant.

    See Also
    --------
    symcrys.CoordinateChange : The change of points, directions, faces and metric tensors.
    symcrys.lattices.BravaisLattice : The lattice alone.

    Notes
    -----
    The cells are those of the International Tables, which list the main changes between them.

    Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.

    Examples
    --------
    The axes of the primitive cell of the cubic F lattice in those of the cube:

    >>> from symcrys.lattices import CentredCubicCell, LatticeCell
    >>> cube = LatticeCell.CF(CentredCubicCell.Conventional)
    >>> primitive = LatticeCell.CF(CentredCubicCell.Primitive)
    >>> change = cube.change_to(primitive)
    >>> str(change)
    '1/2(b+c),1/2(a+c),1/2(a+b);0,0,0'

    An atom at 1/4, 1/4, 1/4 of the cube, as in silicon, has the same coordinates in it, since the
    axes of the primitive cell add up to the diagonal of the cube:

    >>> change.point([0.25, 0.25, 0.25])
    array([0.25, 0.25, 0.25])

    ``match`` reads the cell back from a cell of this lattice:

    >>> match primitive:
    ...     case LatticeCell.CF(cell):
    ...         print(cell)
    primitive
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

        Returns
        -------
        BravaisLattice
            The lattice, the same for all of its cells.

        Examples
        --------
        The lattice of a primitive cell of a body-centred tetragonal lattice:

        >>> from symcrys.lattices import BodyCentredTetragonalCell, LatticeCell
        >>> cell = LatticeCell.TI(BodyCentredTetragonalCell.Primitive)
        >>> cell.lattice()
        <BravaisLattice.TI: 'tI'>
        """
        return cast("BravaisLattice", _native.lattice_cell_lattice(self))

    def basis(self) -> FractionArray:
        """The basis vectors of the cell, the columns of the matrix, in the axes a, b, c of the
        conventional cell of the lattice in its standard setting.

        Returns
        -------
        ndarray of Fraction
            The matrix. Its determinant is the volume of the cell, in units of the conventional one.

        See Also
        --------
        LatticeCell.change_to : The change of coordinates between two cells.

        Examples
        --------
        The primitive cell of the lattice ``cI``, half as large as the cube:

        >>> import numpy as np
        >>> from symcrys.lattices import CentredCubicCell, LatticeCell
        >>> basis = LatticeCell.CI(CentredCubicCell.Primitive).basis()
        >>> basis.astype(float)
        array([[-0.5,  0.5,  0.5],
               [ 0.5, -0.5,  0.5],
               [ 0.5,  0.5, -0.5]])
        >>> round(float(np.linalg.det(basis.astype(float))), 3)
        0.5
        """
        return cast("FractionArray", _native.lattice_cell_basis(self))

    def change_to(self, to: LatticeCell) -> CoordinateChange:
        """The change of coordinates from this cell to the cell `to` of the same lattice, exact and
        with the same origin.

        Parameters
        ----------
        to : LatticeCell
            The other cell, of the same Bravais lattice.

        Returns
        -------
        CoordinateChange
            The change. Its linear part P gives the axes of `to` in those of this cell, (a′, b′, c′)
            = (a, b, c)·P; the change back is ``to.change_to(cell)``.

        Raises
        ------
        InvalidInputError
            For a cell of another lattice.
        TypeError
            For a value that is no `LatticeCell`.

        Examples
        --------
        From the hexagonal cell of a rhombohedral lattice to its rhombohedral axes, and back:

        >>> from symcrys.lattices import LatticeCell, RhombohedralCell
        >>> hexagonal = LatticeCell.HR(RhombohedralCell.default())
        >>> primitive = LatticeCell.HR(RhombohedralCell.Rhombohedral())
        >>> str(hexagonal.change_to(primitive))
        '1/3(2a+b+c),1/3(-a+b+c),1/3(-a-2b+c);0,0,0'
        >>> str(primitive.change_to(hexagonal))
        'a-b,b-c,a+b+c;0,0,0'

        The face (104) of the hexagonal cell, along which calcite cleaves, is (211) on the
        rhombohedral axes:

        >>> from symcrys import Hkl
        >>> change = hexagonal.change_to(primitive)
        >>> print(*change.face(Hkl(1, 0, 4)))
        2 1 1
        """
        return cast("CoordinateChange", _native.lattice_cell_change_to(self, to))


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellAP(LatticeCell):
    """The conventional cell of the lattice ``aP``.

    Examples
    --------
    The one cell of a triclinic lattice:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> BravaisLattice("aP").conventional_cell() == LatticeCell.AP()
    True
    """


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellMP(LatticeCell):
    """A cell of the lattice ``mP``: the monoclinic cell `monoclinic_cell`.

    Parameters
    ----------
    monoclinic_cell : MonoclinicCell
        The unique axis and the cell choice.

    Examples
    --------
    The axes of the cell with unique axis c in those of the standard one:

    >>> from symcrys.lattices import CellChoice, LatticeCell
    >>> from symcrys.lattices import MonoclinicCell, UniqueAxis
    >>> standard = LatticeCell.MP(MonoclinicCell.default())
    >>> other = LatticeCell.MP(MonoclinicCell(UniqueAxis.C, CellChoice.One))
    >>> str(standard.change_to(other))
    'c,a,b;0,0,0'
    """

    monoclinic_cell: MonoclinicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellMS(LatticeCell):
    """A cell of the lattice ``mS``: the monoclinic cell `monoclinic_cell`.

    Parameters
    ----------
    monoclinic_cell : MonoclinicCell
        The unique axis and the cell choice.

    Examples
    --------
    The axes of the I-centred cell, cell choice 3, in those of the C-centred one:

    >>> from symcrys.lattices import CellChoice, LatticeCell
    >>> from symcrys.lattices import MonoclinicCell, UniqueAxis
    >>> standard = LatticeCell.MS(MonoclinicCell.default())
    >>> other = LatticeCell.MS(MonoclinicCell(UniqueAxis.B, CellChoice.Three))
    >>> str(standard.change_to(other))
    'c,b,-a-c;0,0,0'
    """

    monoclinic_cell: MonoclinicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOP(LatticeCell):
    """A cell of the lattice ``oP``: the conventional cell in the setting `orthorhombic_setting`.

    Parameters
    ----------
    orthorhombic_setting : OrthorhombicSetting
        How the axes are named.

    Examples
    --------
    The axes ``cab`` in the standard ones:

    >>> from symcrys.lattices import LatticeCell, OrthorhombicSetting
    >>> standard = LatticeCell.OP(OrthorhombicSetting.Abc)
    >>> other = LatticeCell.OP(OrthorhombicSetting.Cab)
    >>> str(standard.change_to(other))
    'c,a,b;0,0,0'
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOS(LatticeCell):
    """A cell of the lattice ``oS``: the conventional cell in the setting `orthorhombic_setting`.

    Parameters
    ----------
    orthorhombic_setting : OrthorhombicSetting
        How the axes are named.

    Examples
    --------
    The axes ``bca`` in the standard ones. The C-centred cell becomes a B-centred one:

    >>> from symcrys.lattices import LatticeCell, OrthorhombicSetting
    >>> standard = LatticeCell.OS(OrthorhombicSetting.Abc)
    >>> other = LatticeCell.OS(OrthorhombicSetting.Bca)
    >>> change = standard.change_to(other)
    >>> str(change)
    'b,c,a;0,0,0'
    >>> change.point([0.5, 0.5, 0.0])
    array([0.5, 0. , 0.5])
    """

    orthorhombic_setting: OrthorhombicSetting


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOI(LatticeCell):
    """A cell of the lattice ``oI``: `centred_orthorhombic_cell`.

    Parameters
    ----------
    centred_orthorhombic_cell : CentredOrthorhombicCell
        The conventional cell in a setting, or the primitive one.

    Examples
    --------
    The axes of the primitive cell in those of the conventional one:

    >>> from symcrys.lattices import CentredOrthorhombicCell, LatticeCell
    >>> conventional = LatticeCell.OI(CentredOrthorhombicCell.default())
    >>> primitive = LatticeCell.OI(CentredOrthorhombicCell.Primitive())
    >>> str(conventional.change_to(primitive))
    '1/2(-a+b+c),1/2(a-b+c),1/2(a+b-c);0,0,0'
    """

    centred_orthorhombic_cell: CentredOrthorhombicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellOF(LatticeCell):
    """A cell of the lattice ``oF``: `centred_orthorhombic_cell`.

    Parameters
    ----------
    centred_orthorhombic_cell : CentredOrthorhombicCell
        The conventional cell in a setting, or the primitive one.

    Examples
    --------
    The axes of the primitive cell in those of the conventional one:

    >>> from symcrys.lattices import CentredOrthorhombicCell, LatticeCell
    >>> conventional = LatticeCell.OF(CentredOrthorhombicCell.default())
    >>> primitive = LatticeCell.OF(CentredOrthorhombicCell.Primitive())
    >>> str(conventional.change_to(primitive))
    '1/2(b+c),1/2(a+c),1/2(a+b);0,0,0'
    """

    centred_orthorhombic_cell: CentredOrthorhombicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellTP(LatticeCell):
    """A cell of the lattice ``tP``: `primitive_tetragonal_cell`.

    Parameters
    ----------
    primitive_tetragonal_cell : PrimitiveTetragonalCell
        The conventional cell, or a C-centred one.

    Examples
    --------
    The axes of the C-centred cell C₁ in those of the conventional one:

    >>> from symcrys.lattices import LatticeCell, PrimitiveTetragonalCell
    >>> conventional = LatticeCell.TP(PrimitiveTetragonalCell.Conventional)
    >>> other = LatticeCell.TP(PrimitiveTetragonalCell.C1)
    >>> str(conventional.change_to(other))
    'a-b,a+b,c;0,0,0'
    """

    primitive_tetragonal_cell: PrimitiveTetragonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellTI(LatticeCell):
    """A cell of the lattice ``tI``: `body_centred_tetragonal_cell`.

    Parameters
    ----------
    body_centred_tetragonal_cell : BodyCentredTetragonalCell
        The conventional cell, an F-centred one or the primitive one.

    Examples
    --------
    The axes of the F-centred cell F₁ in those of the conventional one:

    >>> from symcrys.lattices import BodyCentredTetragonalCell, LatticeCell
    >>> conventional = LatticeCell.TI(BodyCentredTetragonalCell.Conventional)
    >>> other = LatticeCell.TI(BodyCentredTetragonalCell.F1)
    >>> str(conventional.change_to(other))
    'a-b,a+b,c;0,0,0'
    """

    body_centred_tetragonal_cell: BodyCentredTetragonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellHP(LatticeCell):
    """A cell of the lattice ``hP``: `hexagonal_cell`.

    Parameters
    ----------
    hexagonal_cell : HexagonalCell
        The conventional cell, or a larger one.

    Examples
    --------
    The axes of the triple hexagonal cell H₁ in those of the conventional one:

    >>> from symcrys.lattices import HexagonalCell, LatticeCell
    >>> conventional = LatticeCell.HP(HexagonalCell.Conventional)
    >>> other = LatticeCell.HP(HexagonalCell.H1)
    >>> str(conventional.change_to(other))
    'a-b,a+2b,c;0,0,0'
    """

    hexagonal_cell: HexagonalCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellHR(LatticeCell):
    """A cell of the lattice ``hR``: `rhombohedral_cell`.

    Parameters
    ----------
    rhombohedral_cell : RhombohedralCell
        The primitive cell, a triple hexagonal or a centred monoclinic one.

    Examples
    --------
    The axes of the primitive cell in those of the hexagonal one:

    >>> from symcrys.lattices import LatticeCell, RhombohedralCell
    >>> hexagonal = LatticeCell.HR(RhombohedralCell.default())
    >>> primitive = LatticeCell.HR(RhombohedralCell.Rhombohedral())
    >>> str(hexagonal.change_to(primitive))
    '1/3(2a+b+c),1/3(-a+b+c),1/3(-a-2b+c);0,0,0'
    """

    rhombohedral_cell: RhombohedralCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCP(LatticeCell):
    """The conventional cell of the lattice ``cP``.

    Examples
    --------
    The one cell of a primitive cubic lattice:

    >>> from symcrys.lattices import BravaisLattice, LatticeCell
    >>> BravaisLattice("cP").conventional_cell() == LatticeCell.CP()
    True
    """


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCI(LatticeCell):
    """A cell of the lattice ``cI``: `centred_cubic_cell`.

    Parameters
    ----------
    centred_cubic_cell : CentredCubicCell
        The conventional cell, or the primitive one.

    Examples
    --------
    The axes of the primitive cell in those of the cube:

    >>> from symcrys.lattices import CentredCubicCell, LatticeCell
    >>> conventional = LatticeCell.CI(CentredCubicCell.Conventional)
    >>> other = LatticeCell.CI(CentredCubicCell.Primitive)
    >>> str(conventional.change_to(other))
    '1/2(-a+b+c),1/2(a-b+c),1/2(a+b-c);0,0,0'
    """

    centred_cubic_cell: CentredCubicCell


@final
@dataclass(frozen=True, eq=False)
class _LatticeCellCF(LatticeCell):
    """A cell of the lattice ``cF``: `centred_cubic_cell`.

    Parameters
    ----------
    centred_cubic_cell : CentredCubicCell
        The conventional cell, or the primitive one.

    Examples
    --------
    The axes of the primitive cell in those of the cube:

    >>> from symcrys.lattices import CentredCubicCell, LatticeCell
    >>> conventional = LatticeCell.CF(CentredCubicCell.Conventional)
    >>> other = LatticeCell.CF(CentredCubicCell.Primitive)
    >>> str(conventional.change_to(other))
    '1/2(b+c),1/2(a+c),1/2(a+b);0,0,0'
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
