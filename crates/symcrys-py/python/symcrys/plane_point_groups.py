"""The 10 plane point groups, the crystallographic point groups of the plane, with what classifies
them: the crystal systems, the crystal families and the types of edge form of the plane.

Guide: <https://manganite.github.io/symcrys/point-groups.html>.

>>> from symcrys.plane_point_groups import PlanePointGroup
>>> PlanePointGroup("4mm")
<PlanePointGroup.FourMm: '4mm'>
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written
from symcrys._keys import _PlainPointGroupKey, _SymbolQueryKey
from symcrys._methods import _own_methods

if TYPE_CHECKING:
    from symcrys.lattices import PlaneLatticeSystem

__all__ = [
    "PlaneCrystalFamily",
    "PlaneCrystalFormType",
    "PlaneCrystalSystem",
    "PlanePointGroup",
    "PlanePointGroupSymbol",
]

#: The symbols of the members of `PlanePointGroup`, for the annotations of a caller.
PlanePointGroupSymbol: TypeAlias = (
    Literal["1"] | Literal["2"] | Literal["m"] | Literal["2mm"] | Literal["4"] | Literal["4mm"]
    | Literal["3"] | Literal["3m"] | Literal["6"] | Literal["6mm"]
)


@_own_methods
class PlanePointGroup(_PlainPointGroupKey, _SymbolQueryKey):
    """One of the 10 plane point groups, the crystallographic point groups of the plane.

    It names the group, not its orientation: ``3m1`` and ``31m`` are the group ``3m``. Operations,
    positions and edge forms are asked of one of its settings (`standard_setting`, `settings`).

    Made from its symbol, ``PlanePointGroup("2mm")``, or that of a setting (``3m1``, ``31m``,
    ``11m``), white space anywhere; letters in lower case. A member is named after the symbol, with
    a first digit as a word (``TwoMm``); ``<`` orders the groups from oblique to hexagonal.

    Raises `ParseError` for a text that is no symbol of a plane point group and `TypeError` for a
    value that is no `str`.

    Printed source: ITA 2016 Table 3.2.3.1 (pp. 742–744), with the Wyckoff positions and edge forms
    of each group.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.

    >>> PlanePointGroup("2mm") is PlanePointGroup.TwoMm
    True
    >>> str(PlanePointGroup.M)
    'm'
    """

    _value_: PlanePointGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    Two = "2"
    M = "m"
    TwoMm = "2mm"
    Four = "4"
    FourMm = "4mm"
    Three = "3"
    ThreeM = "3m"
    Six = "6"
    SixMm = "6mm"

    def crystal_system(self) -> PlaneCrystalSystem:
        """The crystal system: hexagonal with a threefold or sixfold rotation, square with a
        fourfold one, rectangular with a reflection, oblique otherwise.

        >>> PlanePointGroup.ThreeM.crystal_system()
        <PlaneCrystalSystem.Hexagonal: 'hexagonal'>
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )

    def lattice_systems(self) -> list[PlaneLatticeSystem]:
        """The lattice systems on whose lattices the group acts: one, that of its crystal system.

        >>> PlanePointGroup.TwoMm.lattice_systems()
        [<PlaneLatticeSystem.Rectangular: 'rectangular'>]
        """
        return cast(
            "list[PlaneLatticeSystem]",
            _native.key_lattice_systems(type(self).__name__, self._position()),
        )


class PlaneCrystalFamily(_Written, _Read, _Ordered):
    """A crystal family of the plane, which is one crystal system of the same name.

    Made from its name, ``PlaneCrystalFamily("rectangular")``, in any case and with white space
    around it; ``monoclinic``, ``orthorhombic`` and ``tetragonal``, the names of the corresponding
    crystal families of space, are read as oblique, rectangular and square. ``<`` orders them from
    oblique to hexagonal.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families>.

    >>> PlaneCrystalFamily.Oblique < PlaneCrystalFamily.Square
    True
    >>> str(PlaneCrystalFamily.Oblique)
    'oblique'
    >>> PlaneCrystalFamily("monoclinic")
    <PlaneCrystalFamily.Oblique: 'oblique'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Oblique = "oblique"
    Rectangular = "rectangular"
    Square = "square"
    Hexagonal = "hexagonal"

    def symbol(self) -> str:
        """The symbol, ``m``, ``o``, ``t`` or ``h``, with which the symbols of its Bravais lattices
        begin.

        >>> PlaneCrystalFamily.Oblique.symbol()
        'm'
        >>> [f.symbol() for f in PlaneCrystalFamily]
        ['m', 'o', 't', 'h']
        """
        return _native.plane_crystal_family_symbol(self.name)


class PlaneCrystalSystem(_Written, _Read, _Ordered):
    """A crystal system of the plane: the plane point groups that act on the same kinds of lattices.

    `PlanePointGroup.crystal_system` gives the crystal system of a plane point group,
    `PlaneGroup.crystal_system` that of a plane group. Made from its name,
    ``PlaneCrystalSystem("rectangular")``, in any case and with white space around it. ``<`` orders
    them from oblique to hexagonal.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families>.

    >>> PlaneCrystalSystem.Square > PlaneCrystalSystem.Rectangular
    True
    >>> str(PlaneCrystalSystem.Rectangular)
    'rectangular'
    >>> PlaneCrystalSystem(" Square ")
    <PlaneCrystalSystem.Square: 'square'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Oblique = "oblique"
    Rectangular = "rectangular"
    Square = "square"
    Hexagonal = "hexagonal"

    def crystal_family(self) -> PlaneCrystalFamily:
        """The crystal family, in the plane the one of the same name.

        >>> PlaneCrystalSystem.Square.crystal_family()
        <PlaneCrystalFamily.Square: 'square'>
        """
        return cast(
            "PlaneCrystalFamily", _native.plane_crystal_system_crystal_family(self.name)
        )

    def lattice_systems(self) -> list[PlaneLatticeSystem]:
        """The lattice systems on whose lattices the groups of the system act: in the plane one, of
        the same name.

        >>> PlaneCrystalSystem.Hexagonal.lattice_systems()
        [<PlaneLatticeSystem.Hexagonal: 'hexagonal'>]
        """
        return cast(
            "list[PlaneLatticeSystem]", _native.plane_crystal_system_lattice_systems(self.name)
        )


class PlaneCrystalFormType(_Written, _Read, _Ordered):
    """One of the 10 types of edge form of the plane, such as the square or the ditrigon: the figure
    formed by all the edges that the operations of a plane point group make from one edge.

    A type is told by its number of edges and its symmetry. Made from its name,
    ``PlaneCrystalFormType("pair of parallel edges")``, in any case and with white space around it,
    its words also joined by ``-``. ``<`` orders the types as the class lists them, from the single
    edge to the dihexagon.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/point-groups.html#edge-forms-and-the-forms-of-the-line>.

    >>> PlaneCrystalFormType("pair of parallel edges")
    <PlaneCrystalFormType.PairOfParallelEdges: 'pair of parallel edges'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    SingleEdge = "single edge"
    PairOfParallelEdges = "pair of parallel edges"
    PairOfEdges = "pair of edges"
    Rhomb = "rhomb"
    Square = "square"
    Ditetragon = "ditetragon"
    Trigon = "trigon"
    Ditrigon = "ditrigon"
    Hexagon = "hexagon"
    Dihexagon = "dihexagon"

    def names(self) -> list[str]:
        """The English names of the type, in lower case: one, such as ``pair of parallel edges``.

        >>> PlaneCrystalFormType.PairOfParallelEdges.names()
        ['pair of parallel edges']
        """
        return _native.plane_crystal_form_type_names(self.name)

    def edges(self) -> int:
        """The number of edges of a form of the type.

        >>> PlaneCrystalFormType.Ditrigon.edges()
        6
        """
        return _native.plane_crystal_form_type_edges(self.name)

    def eigensymmetry(self) -> PlanePointGroup:
        """The symmetry of a form of the type as a figure of its own: ``4mm`` for the square, ``3m``
        for the ditrigon.

        >>> PlaneCrystalFormType.Square.eigensymmetry()
        <PlanePointGroup.FourMm: '4mm'>
        """
        return cast("PlanePointGroup", _native.plane_crystal_form_type_eigensymmetry(self.name))
