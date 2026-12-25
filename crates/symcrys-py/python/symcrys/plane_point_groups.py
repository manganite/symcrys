"""The 10 plane point groups, the crystallographic point groups of the plane, with what classifies
them: the crystal systems, the crystal families and the types of edge form of the plane.

Notes
-----
Guide: <https://manganite.github.io/symcrys/point-groups.html>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

Examples
--------
The group ``4mm``, the symmetry of a square, and its edge forms, each with the indices of an edge.
The two squares are turned by 45° against each other:

>>> from symcrys.plane_point_groups import PlanePointGroup
>>> square = PlanePointGroup("4mm")
>>> for form in square.standard_setting().crystal_forms():
...     print(form.miller_indices(), form.form_type())
h,k ditetragon
1,1 square
1,0 square
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written
from symcrys._keys import _PlainPointGroupKey, _SymbolQueryKey
from symcrys._methods import _own_methods

if TYPE_CHECKING:
    from symcrys._keys import _S
    from symcrys._native import Setting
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

    Parameters
    ----------
    value : str
        A symbol of the group, such as ``2mm``, or that of one of its settings (``3m1``, ``31m``,
        ``11m``), white space anywhere, letters in lower case. A member of the class is given back
        as it is.

    Raises
    ------
    ParseError
        For a text that is no symbol of a plane point group, such as ``p2mm``, that of a plane
        group, or ``mm2``, that of a crystal class. A symbol that names a crystal class too, such as
        ``4mm``, is read as that of the plane point group.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.plane_groups.PlaneGroup : The groups of the plane with translations.

    Notes
    -----
    A member is named after the symbol, with a first digit as a word (``TwoMm``). ``<`` orders the
    groups from oblique to hexagonal.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-and-symbols>.

    Examples
    --------
    The symmetry of a rectangle, from its symbol:

    >>> from symcrys.plane_point_groups import PlanePointGroup
    >>> PlanePointGroup("2mm")
    <PlanePointGroup.TwoMm: '2mm'>

    The symbols ``3m1`` and ``31m`` tell two orientations of the symmetry of a triangle, one group:

    >>> str(PlanePointGroup("31m"))
    '3m'

    The ten groups in their order:

    >>> [str(group) for group in PlanePointGroup]
    ['1', '2', 'm', '2mm', '4', '4mm', '3', '3m', '6', '6mm']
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

    def settings(self: _S) -> list[Setting[_S]]:
        """The settings of the group, the standard setting first, in the order of their numbers.

        - ``3m`` has two: ``3m1``, whose mirror lines are normal to a, b and a + b, and ``31m``,
          whose mirror lines lie along them.
        - ``m`` has two: ``m``, whose mirror line lies along b, and ``11m``, whose mirror line lies
          along a, the orientation of the frieze groups ``p11m`` and ``p11g``.
        - Every other group has one.

        Returns
        -------
        list of Setting
            The settings, setting 1 first.

        See Also
        --------
        PlanePointGroup.setting_with : The setting of a symbol.

        Examples
        --------
        The two settings of ``3m``, those of the plane groups ``p3m1`` and ``p31m``:

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> [setting.symbol() for setting in PlanePointGroup("3m").settings()]
        ['3m1', '31m']

        The reflection of the two settings of ``m``, x to −x in the first, y to −y in the second:

        >>> for setting in PlanePointGroup("m").settings():
        ...     print(setting.symbol(), setting.operations()[1])
        m -x,y
        11m x,-y
        """
        return cast("list[Setting[_S]]", self._call("key_settings"))

    def crystal_system(self) -> PlaneCrystalSystem:
        """The crystal system: hexagonal with a threefold or sixfold rotation, square with a
        fourfold one, rectangular with a reflection, oblique otherwise.

        Returns
        -------
        PlaneCrystalSystem
            The crystal system, the same in every setting.

        Examples
        --------
        In the plane, a group with a threefold rotation belongs to the hexagonal crystal system;
        there is no trigonal one:

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> for symbol in ("2", "2mm", "4", "3m"):
        ...     print(symbol, "is", PlanePointGroup(symbol).crystal_system())
        2 is oblique
        2mm is rectangular
        4 is square
        3m is hexagonal
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )

    def lattice_systems(self) -> list[PlaneLatticeSystem]:
        """The lattice systems on whose lattices the group acts: one, that of its crystal system.

        Returns
        -------
        list of PlaneLatticeSystem
            One lattice system.

        Examples
        --------
        The group ``2mm`` acts on the rectangular lattices, primitive or centred:

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> [str(s) for s in PlanePointGroup("2mm").lattice_systems()]
        ['rectangular']
        """
        return cast(
            "list[PlaneLatticeSystem]",
            _native.key_lattice_systems(type(self).__name__, self._position()),
        )


class PlaneCrystalFamily(_Written, _Read, _Ordered):
    """A crystal family of the plane, which is one crystal system of the same name.

    Parameters
    ----------
    value : str
        The name of the crystal family, in any case and with white space around it; ``monoclinic``,
        ``orthorhombic`` and ``tetragonal``, the names of the corresponding crystal families of
        space, are read as oblique, rectangular and square. A member of the class is given back as
        it is.

    Raises
    ------
    ParseError
        For a text that is none of its names.
    TypeError
        For a value of another type.

    See Also
    --------
    PlaneCrystalSystem.crystal_family : The crystal family of a crystal system.

    Notes
    -----
    ``str()`` writes the name in lower case. ``<`` orders the crystal families from oblique to
    hexagonal.

    Guide: <https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    The four crystal families:

    >>> from symcrys.plane_point_groups import PlaneCrystalFamily
    >>> [str(family) for family in PlaneCrystalFamily]
    ['oblique', 'rectangular', 'square', 'hexagonal']

    One of them by the name of its counterpart in space:

    >>> PlaneCrystalFamily("tetragonal")
    <PlaneCrystalFamily.Square: 'square'>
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

        Returns
        -------
        str
            One letter in lower case, that of the corresponding crystal family of space: monoclinic,
            orthorhombic, tetragonal or hexagonal.

        See Also
        --------
        symcrys.lattices.PlaneBravaisLattice : The Bravais lattices of the plane.

        Examples
        --------
        The two Bravais lattices of the rectangular crystal family, primitive and centred, have
        symbols that begin with ``o``:

        >>> from symcrys.lattices import PlaneBravaisLattice
        >>> from symcrys.plane_point_groups import PlaneCrystalFamily
        >>> PlaneCrystalFamily("rectangular").symbol()
        'o'
        >>> [str(b) for b in PlaneBravaisLattice if str(b).startswith("o")]
        ['op', 'oc']
        """
        return _native.plane_crystal_family_symbol(self.name)


class PlaneCrystalSystem(_Written, _Read, _Ordered):
    """A crystal system of the plane: the plane point groups that act on the same kinds of lattices.

    `PlanePointGroup.crystal_system` gives the crystal system of a plane point group,
    `PlaneGroup.crystal_system` that of a plane group.

    Parameters
    ----------
    value : str
        The name of the crystal system, in any case and with white space around it. A member of the
        class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is none of its names, such as ``tetragonal``, the name of a crystal system
        of space.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.crystal_classes.CrystalSystem : The crystal systems of space.

    Notes
    -----
    ``str()`` writes the name in lower case. ``<`` orders the crystal systems from oblique to
    hexagonal.

    Guide: <https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#classifications>.

    Examples
    --------
    The plane groups of the square crystal system:

    >>> from symcrys.plane_groups import PlaneGroup
    >>> from symcrys.plane_point_groups import PlaneCrystalSystem
    >>> square = PlaneCrystalSystem("square")
    >>> [str(g) for g in PlaneGroup if g.crystal_system() is square]
    ['p4', 'p4mm', 'p4gm']
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Oblique = "oblique"
    Rectangular = "rectangular"
    Square = "square"
    Hexagonal = "hexagonal"

    def crystal_family(self) -> PlaneCrystalFamily:
        """The crystal family, in the plane the one of the same name.

        Returns
        -------
        PlaneCrystalFamily
            The crystal family.

        Examples
        --------
        The crystal family of the square crystal system:

        >>> from symcrys.plane_point_groups import PlaneCrystalSystem
        >>> PlaneCrystalSystem("square").crystal_family()
        <PlaneCrystalFamily.Square: 'square'>
        """
        return cast(
            "PlaneCrystalFamily", _native.plane_crystal_system_crystal_family(self.name)
        )

    def lattice_systems(self) -> list[PlaneLatticeSystem]:
        """The lattice systems on whose lattices the groups of the system act: in the plane one, of
        the same name.

        Returns
        -------
        list of PlaneLatticeSystem
            One lattice system.

        Examples
        --------
        Those of the hexagonal crystal system, to which the groups with a threefold rotation belong
        too:

        >>> from symcrys.plane_point_groups import PlaneCrystalSystem
        >>> [str(s) for s in PlaneCrystalSystem("hexagonal").lattice_systems()]
        ['hexagonal']
        """
        return cast(
            "list[PlaneLatticeSystem]", _native.plane_crystal_system_lattice_systems(self.name)
        )


class PlaneCrystalFormType(_Written, _Read, _Ordered):
    """One of the 10 types of edge form of the plane, such as the square or the ditrigon: the figure
    formed by all the edges that the operations of a plane point group make from one edge.

    A type is told by its number of edges and its symmetry.

    Parameters
    ----------
    value : str
        The name of the type, in any case and with white space around it, its words also joined by
        ``-``. A member of the class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is none of its names.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.CrystalForm : An edge form of a group, with its edges.
    symcrys.crystal_classes.CrystalFormType : The types of crystal form of space.

    Notes
    -----
    ``<`` orders the types as the class lists them, from the single edge to the dihexagon.

    Guide: <https://manganite.github.io/symcrys/point-groups.html#edge-forms-and-the-forms-of-the-line>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#crystal-forms>.

    Examples
    --------
    A type from its name:

    >>> from symcrys.plane_point_groups import PlaneCrystalFormType
    >>> from symcrys.plane_point_groups import PlanePointGroup
    >>> PlaneCrystalFormType("pair of parallel edges")
    <PlaneCrystalFormType.PairOfParallelEdges: 'pair of parallel edges'>

    The types that occur in the group ``3m1``. A general edge gives a ditrigon, or a hexagon where
    it is parallel to a mirror line; an edge normal to a mirror line gives a trigon, an equilateral
    triangle:

    >>> setting = PlanePointGroup("3m").standard_setting()
    >>> [str(form.form_type()) for form in setting.crystal_forms()]
    ['ditrigon', 'hexagon', 'trigon']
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

        Returns
        -------
        list of str
            One name, that which ``str()`` writes.

        Examples
        --------
        The name of the first type:

        >>> from symcrys.plane_point_groups import PlaneCrystalFormType
        >>> PlaneCrystalFormType.SingleEdge.names()
        ['single edge']
        """
        return _native.plane_crystal_form_type_names(self.name)

    def edges(self) -> int:
        """The number of edges of a form of the type.

        Returns
        -------
        int
            The number, from 1 for the single edge to 12 for the dihexagon.

        Examples
        --------
        A ditrigon has as many edges as a hexagon, but a lower symmetry:

        >>> from symcrys.plane_point_groups import PlaneCrystalFormType
        >>> for name in ("ditrigon", "hexagon"):
        ...     form_type = PlaneCrystalFormType(name)
        ...     print(name, form_type.edges(), form_type.eigensymmetry())
        ditrigon 6 3m
        hexagon 6 6mm
        """
        return _native.plane_crystal_form_type_edges(self.name)

    def eigensymmetry(self) -> PlanePointGroup:
        """The symmetry of a form of the type as a figure of its own: ``4mm`` for the square, ``3m``
        for the ditrigon.

        Returns
        -------
        PlanePointGroup
            The plane point group of the figure.

        Examples
        --------
        The edges that the group ``4`` makes from one edge form a square, whose symmetry has
        reflections too:

        >>> from symcrys.plane_point_groups import PlanePointGroup
        >>> form = PlanePointGroup("4").standard_setting().crystal_forms()[0]
        >>> str(form.form_type())
        'square'
        >>> form.form_type().eigensymmetry()
        <PlanePointGroup.FourMm: '4mm'>
        """
        return cast("PlanePointGroup", _native.plane_crystal_form_type_eigensymmetry(self.name))
