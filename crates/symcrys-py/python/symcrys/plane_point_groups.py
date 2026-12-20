"""The 10 plane point groups, the point groups of two dimensions (ITA 2016 Table 3.2.3.1, pp.
742–744).

The crate's module ``plane_point_groups``: <https://docs.rs/symcrys/latest/symcrys/plane_point_groups/index.html>.

>>> from symcrys.plane_point_groups import PlanePointGroup
>>> PlanePointGroup("4mm")
<PlanePointGroup.FourMm: '4mm'>
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written
from symcrys._keys import _PlainPointGroupKey

if TYPE_CHECKING:
    from symcrys._native import Setting
    from symcrys.lattices import PlaneLatticeSystem

__all__ = [
    "PlaneCrystalFamily",
    "PlaneCrystalFormType",
    "PlaneCrystalSystem",
    "PlanePointGroup",
    "PlanePointGroupSymbol",
]

PlanePointGroupSymbol: TypeAlias = (
    Literal["1"] | Literal["2"] | Literal["m"] | Literal["2mm"] | Literal["4"] | Literal["4mm"]
    | Literal["3"] | Literal["3m"] | Literal["6"] | Literal["6mm"]
)


class PlanePointGroup(_PlainPointGroupKey):
    """A plane point group: one of the 10 two-dimensional crystallographic point groups, in the
    order of ITA 2016 Table 3.2.1.1 (p. 720). A member is named after the symbol of the group,
    and its value is that symbol; the class makes the member from any text that the crate reads
    as a plane point group, and ``str()`` writes its symbol.

    The crate's ``PlanePointGroup``: <https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlanePointGroup.html>.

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

    def setting_with(self, *, symbol: str | None = None) -> Setting[PlanePointGroup]:
        """The setting that the symbol `symbol` names (the key, the short or the full symbol of a
        setting), the default setting where several do or where it is not given.

        Raises `ParseError` for a symbol of no setting of the group and `TypeError` for a symbol
        that is no `str`.

        >>> PlanePointGroup.ThreeM.setting_with(symbol="31m").number()
        2
        """
        return cast(
            "Setting[PlanePointGroup]",
            _native.key_setting_with(type(self).__name__, self._position(), symbol),
        )

    def crystal_system(self) -> PlaneCrystalSystem:
        """The crystal system of the plane (ITA 2016 Table 2.1.1.1, p. 143).

        >>> PlanePointGroup.ThreeM.crystal_system()
        <PlaneCrystalSystem.Hexagonal: 'Hexagonal'>
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )

    def lattice_systems(self) -> list[PlaneLatticeSystem]:
        """The lattice systems of the plane on whose lattices the group acts, those of its crystal
        system.

        >>> PlanePointGroup.TwoMm.lattice_systems()
        [<PlaneLatticeSystem.Rectangular: 'Rectangular'>]
        """
        return cast(
            "list[PlaneLatticeSystem]",
            _native.key_lattice_systems(type(self).__name__, self._position()),
        )


class PlaneCrystalFamily(_Ordered):
    """A crystal family of the plane (ITA 2016 Table 2.1.1.1, p. 143, block "Two dimensions"):
    one per crystal system of the plane (ITA 2016 § 1.3.4.4.4, p. 40).

    The crate's ``PlaneCrystalFamily``: <https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlaneCrystalFamily.html>.

    >>> PlaneCrystalFamily.Oblique < PlaneCrystalFamily.Square
    True
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Oblique = "Oblique"
    Rectangular = "Rectangular"
    Square = "Square"
    Hexagonal = "Hexagonal"


class PlaneCrystalSystem(_Ordered):
    """A crystal system of the plane (ITA 2016 Table 2.1.1.1, p. 143, block "Two dimensions");
    the crystal system of a plane point group is its `PlanePointGroup.crystal_system`.

    The crate's ``PlaneCrystalSystem``: <https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlaneCrystalSystem.html>.

    >>> PlaneCrystalSystem.Square > PlaneCrystalSystem.Rectangular
    True
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Oblique = "Oblique"
    Rectangular = "Rectangular"
    Square = "Square"
    Hexagonal = "Hexagonal"

    def crystal_family(self) -> PlaneCrystalFamily:
        """The crystal family (ITA 2016 Table 2.1.1.1, p. 143): in the plane every crystal system
        forms the crystal family of its name (ITA 2016 § 1.3.4.4.4, p. 40).

        >>> PlaneCrystalSystem.Square.crystal_family()
        <PlaneCrystalFamily.Square: 'Square'>
        """
        return cast(
            "PlaneCrystalFamily", _native.plane_crystal_system_crystal_family(self.name)
        )

    def lattice_systems(self) -> list[PlaneLatticeSystem]:
        """The lattice systems on whose lattices the groups of the system act (ITA 2016
        § 1.3.4.4.2, p. 39): the lattice system of the name of the crystal system.

        >>> PlaneCrystalSystem.Hexagonal.lattice_systems()
        [<PlaneLatticeSystem.Hexagonal: 'Hexagonal'>]
        """
        return cast(
            "list[PlaneLatticeSystem]", _native.plane_crystal_system_lattice_systems(self.name)
        )


class PlaneCrystalFormType(_Written, _Read, _Ordered):
    """A type of crystal form of the plane, an edge form (ITA 2016 Table 3.2.3.1, pp. 742–744),
    in the order in which they first occur among the plane point groups. A type follows from its
    number of edges and its eigensymmetry; its value is its name with the words joined by ``-``,
    and the class makes the member from its printed name as well.

    The crate's ``PlaneCrystalFormType``: <https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlaneCrystalFormType.html>.

    >>> PlaneCrystalFormType("pair of parallel edges")
    <PlaneCrystalFormType.PairOfParallelEdges: 'pair-of-parallel-edges'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    SingleEdge = "single-edge"
    PairOfParallelEdges = "pair-of-parallel-edges"
    PairOfEdges = "pair-of-edges"
    Rhomb = "rhomb"
    Square = "square"
    Ditetragon = "ditetragon"
    Trigon = "trigon"
    Ditrigon = "ditrigon"
    Hexagon = "hexagon"
    Dihexagon = "dihexagon"

    def names(self) -> list[str]:
        """The usual English names (ITA 2016 Table 3.2.3.1, pp. 742–744), in lower case.

        >>> PlaneCrystalFormType.PairOfParallelEdges.names()
        ['pair of parallel edges']
        """
        return _native.plane_crystal_form_type_names(self.name)

    def edges(self) -> int:
        """The number of edges.

        >>> PlaneCrystalFormType.Ditrigon.edges()
        6
        """
        return _native.plane_crystal_form_type_edges(self.name)

    def eigensymmetry(self) -> PlanePointGroup:
        """The eigensymmetry, the plane point group of the form as a figure of its own, which with
        the number of edges defines the type.

        >>> PlaneCrystalFormType.Square.eigensymmetry()
        <PlanePointGroup.FourMm: '4mm'>
        """
        return cast("PlanePointGroup", _native.plane_crystal_form_type_eigensymmetry(self.name))
