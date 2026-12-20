"""The lattices, the second building block beside the point groups: what describes a basis, a
cell or a lattice, for every dimension (the lattice systems with their holohedries, the Bravais
lattices of the plane, the axial systems of the trigonal settings, the unique axis of a monoclinic
cell).

The crate's module ``lattices``: <https://docs.rs/symcrys/latest/symcrys/lattices/index.html>.

>>> from symcrys.lattices import LatticeSystem
>>> LatticeSystem.Rhombohedral.holohedry()
<CrystalClass.Bar3M: '-3m'>
"""

from __future__ import annotations

import enum
from typing import TYPE_CHECKING, cast

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written

if TYPE_CHECKING:
    from symcrys.crystal_classes import CrystalClass
    from symcrys.plane_point_groups import PlanePointGroup

__all__ = [
    "AxialSystem",
    "LatticeSystem",
    "PlaneBravaisLattice",
    "PlaneLatticeSystem",
    "UniqueAxis",
]


class AxialSystem(enum.Enum):
    """The axes of a trigonal setting of a crystal class or a magnetic point group: hexagonal or
    rhombohedral (ITA 2016 Table 3.2.3.2, pp. 752–759), a criterion of `setting_with`.

    The crate's ``AxialSystem``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.AxialSystem.html>.

    >>> from symcrys.crystal_classes import CrystalClass
    >>> CrystalClass.Three.setting(2).axes() is AxialSystem.Rhombohedral
    True
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Hexagonal = "Hexagonal"
    Rhombohedral = "Rhombohedral"


class UniqueAxis(_Written, _Read):
    """The unique axis of a monoclinic cell, ``b`` the standard (ITA 2016 Table 3.2.3.2,
    pp. 745–747), a criterion of `setting_with`. Its value is its letter.

    The crate's ``UniqueAxis``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.UniqueAxis.html>.

    >>> UniqueAxis("c")
    <UniqueAxis.C: 'c'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    A = "a"
    B = "b"
    C = "c"

    @staticmethod
    def default() -> UniqueAxis:
        """The standard unique axis, ``b``.

        >>> UniqueAxis.default()
        <UniqueAxis.B: 'b'>
        """
        return cast("UniqueAxis", _native.unique_axis_default())

    def letter(self) -> str:
        """The letter, ``a``, ``b`` or ``c``.

        >>> UniqueAxis.C.letter()
        'c'
        """
        return _native.unique_axis_letter(self.name)


class LatticeSystem(_Ordered):
    """A lattice system of space: the Bravais lattices of one holohedry, in the order of ITA 2016
    Table 1.3.4.1 (p. 39).

    The crate's ``LatticeSystem``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.LatticeSystem.html>.

    >>> list(LatticeSystem)[-1]
    <LatticeSystem.Cubic: 'Cubic'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Triclinic = "Triclinic"
    Monoclinic = "Monoclinic"
    Orthorhombic = "Orthorhombic"
    Tetragonal = "Tetragonal"
    Hexagonal = "Hexagonal"
    Rhombohedral = "Rhombohedral"
    Cubic = "Cubic"

    def holohedry(self) -> CrystalClass:
        """The holohedry, the point symmetry of the lattices of the system (ITA 2016 § 1.3.4.4.2
        and Table 1.3.4.1, p. 39): of the classes that act on its lattices, the one of the highest
        order.

        >>> LatticeSystem.Hexagonal.holohedry()
        <CrystalClass.SixOverMmm: '6/mmm'>
        """
        return cast("CrystalClass", _native.lattice_system_holohedry(self.name))


class PlaneLatticeSystem(_Ordered):
    """A lattice system of the plane: the Bravais lattices of one holohedry, four in two
    dimensions (ITA 2016 § 1.3.4.4.2, p. 39), named as ITA 2016 Table 1.3.3.1 (p. 29) classifies
    the lattices of the plane.

    The crate's ``PlaneLatticeSystem``: <https://docs.rs/symcrys/latest/symcrys/lattices/enum.PlaneLatticeSystem.html>.

    >>> PlaneLatticeSystem.Oblique < PlaneLatticeSystem.Hexagonal
    True
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Oblique = "Oblique"
    Rectangular = "Rectangular"
    Square = "Square"
    Hexagonal = "Hexagonal"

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
    it; the Bravais lattice of a plane group is its `PlaneGroup.bravais_lattice`.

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
        """Whether the lattice is centred: its conventional cell holds the centring (1/2, 1/2).

        >>> PlaneBravaisLattice.Oc.is_centred()
        True
        """
        return _native.plane_bravais_lattice_is_centred(self.name)
