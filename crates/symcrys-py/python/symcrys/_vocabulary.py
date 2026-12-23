"""The enumerations of the generic results of the crate: the kinds and senses of the descriptions
of operations, the kinds of the symmetry elements, the tensor properties and what specifies a
property tensor (its rank, kind, intrinsic symmetry and time parity, and the factors of Voigt's
notation). The package exports them at its root.
"""

# The rule of these enumerations: `crates/MAPPING.md`, rule E.

from __future__ import annotations

import enum
from typing import TYPE_CHECKING, cast

from symcrys import _native
from symcrys._enumerations import _Ordered, _Read, _Written

if TYPE_CHECKING:
    from symcrys._native import MagneticTensorSpec, TensorSpec

__all__ = [
    "AffineOperationKind",
    "IntrinsicSymmetry",
    "MagneticTensorProperty",
    "OperationKind",
    "Sense",
    "SymmetryElementKind",
    "TensorKind",
    "TensorProperty",
    "TensorRank",
    "TimeParity",
    "VoigtFactor",
]


class AffineOperationKind(_Written, _Read):
    """The kind of a symmetry operation of a group with translations: the identity, a translation, a
    rotation, a screw rotation, the inversion, a rotoinversion, a reflection or a glide reflection.

    Given by `AffineOperationDescription.kind`, or made from its name.

    Parameters
    ----------
    value : str
        The name, such as ``screw rotation``, in any case and with white space around it, its words
        also joined by ``-``.

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    OperationKind : The kind of a point operation.

    Notes
    -----
    The inversion of the plane is a rotation, by 180°, that of the line a reflection.

    Guide: <https://manganite.github.io/symcrys/operations.html#operations-with-a-translation-part>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#axes-of-operations>.

    Examples
    --------
    The operations of the plane group ``p2gg``, two of them glide reflections:

    >>> from symcrys.plane_groups import PlaneGroup
    >>> setting = PlaneGroup("p2gg").standard_setting()
    >>> [str(d.kind) for d in setting.describe_operations()]
    ['identity', 'rotation', 'glide reflection', 'glide reflection']

    A member from its name:

    >>> from symcrys import AffineOperationKind
    >>> AffineOperationKind("Screw Rotation")
    <AffineOperationKind.ScrewRotation: 'screw rotation'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Identity = "identity"
    Translation = "translation"
    Rotation = "rotation"
    ScrewRotation = "screw rotation"
    Inversion = "inversion"
    Rotoinversion = "rotoinversion"
    Reflection = "reflection"
    GlideReflection = "glide reflection"


class SymmetryElementKind(_Written, _Read, _Ordered):
    """The kind of a symmetry element: a mirror, a glide plane or line, a rotation axis or point, a
    screw axis, a rotoinversion axis or an inversion centre.

    Given by `SymmetryElement.kind`, or made from its name.

    Parameters
    ----------
    value : str
        The name, such as ``mirror``, or a fuller one (``mirror plane``, ``rotation axis``,
        ``centre of symmetry``), in any case and with white space around it, its words also joined
        by ``-``.

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    Notes
    -----
    A mirror is a plane in space, a line in the plane and a point on the line.

    ``<`` orders the kinds as listed here.

    Guide: <https://manganite.github.io/symcrys/groups-with-translations.html#symmetry-elements>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#symmetry-elements>.

    Examples
    --------
    The kinds of the elements of the class ``-4``:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> setting = CrystalClass("-4").standard_setting()
    >>> [str(element.kind) for element in setting.symmetry_elements()]
    ['rotoinversion', 'rotation']

    A member from its name, in the words for the plane:

    >>> from symcrys import SymmetryElementKind
    >>> SymmetryElementKind("Rotation Point")
    <SymmetryElementKind.Rotation: 'rotation'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Mirror = "mirror"
    Glide = "glide"
    Rotation = "rotation"
    Screw = "screw"
    Rotoinversion = "rotoinversion"
    Centre = "inversion centre"


class OperationKind(_Written, _Read):
    """The kind of a point operation: the identity, the inversion, a rotation, a rotoinversion or a
    reflection.

    Given by `OperationDescription.kind`, or made from its name.

    Parameters
    ----------
    value : str
        The name, such as ``reflection``, in any case and with white space around it.

    Raises
    ------
    ParseError
        For a text that is none of the names.
    TypeError
        For a value that is no `str`.

    See Also
    --------
    AffineOperationKind : The kind of an operation with a translation part.

    Notes
    -----
    The inversion of the plane is a rotation, by 180°, that of the line a reflection.

    Guide: <https://manganite.github.io/symcrys/operations.html#point-operations>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#axes-of-operations>.

    Examples
    --------
    The operations of the class ``2/m``:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> setting = CrystalClass("2/m").standard_setting()
    >>> for description in setting.describe_operations():
    ...     print(description, description.kind)
    1 identity
    2_010 rotation
    -1 inversion
    m_010 reflection

    The reflections among the operations of the class ``m-3m``, those of its nine mirror planes:

    >>> from symcrys import OperationKind
    >>> setting = CrystalClass("m-3m").standard_setting()
    >>> kinds = [d.kind for d in setting.describe_operations()]
    >>> kinds.count(OperationKind.Reflection)
    9
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Identity = "identity"
    Inversion = "inversion"
    Rotation = "rotation"
    Rotoinversion = "rotoinversion"
    Reflection = "reflection"


class Sense(_Written, _Read):
    """The sense of a rotation n or a rotoinversion n̄ with n = 3, 4 or 6 about its axis: ``+`` or
    ``-``.

    ``+`` is counter-clockwise, seen from the tip of the axis towards the origin; for a
    rotoinversion it is the sense of its rotation. In the plane ``+`` turns a towards b, in
    Cartesian coordinates x towards y. Given by `OperationDescription.sense`, or made from its name.

    Parameters
    ----------
    value : str
        The name, ``positive`` or ``negative``, in any case and with white space around it.

    Raises
    ------
    ParseError
        For a text that is neither of the names, such as ``+``.
    TypeError
        For a value that is no `str`.

    Notes
    -----
    Guide: <https://manganite.github.io/symcrys/operations.html#point-operations>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#axes-of-operations>.

    Examples
    --------
    The two threefold rotations about c, by +120° and by −120°:

    >>> from symcrys import OperationDescription
    >>> OperationDescription("3+_001", dimension=3).sense
    <Sense.Plus: 'positive'>
    >>> OperationDescription("3-_001", dimension=3).sense
    <Sense.Minus: 'negative'>

    A member from its name:

    >>> from symcrys import Sense
    >>> Sense("positive") is Sense.Plus
    True
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Plus = "positive"
    Minus = "negative"


class TensorProperty(_Written, _Read):
    """A property that a crystal has only if its symmetry leaves the tensor of the property
    different from zero: pyroelectricity, ferroaxial order, gyrotropy (optical activity) or
    piezoelectricity.

    - ``Pyroelectric``: a spontaneous electric polarization, which changes with the temperature, a
      polar vector;
    - ``Ferroaxial``: ferroaxial order, a net rotation of structural units about an axis, described
      by an axial vector, the axial toroidal moment;
    - ``Gyrotropic``: optical activity, the rotation of the plane of polarized light, described by
      the gyration tensor ``g_ij``, axial, of rank 2 and symmetric;
    - ``Piezoelectric``: a polarization linear in the stress, ``P_i = d_ijk T_jk``, a polar tensor
      of rank 3, symmetric in j and k. The susceptibility of second-harmonic generation is a tensor
      of the same kind, so that the same classes allow it, with a tensor of the same form.

    `CrystalClass.allows_property` answers whether a crystal class has it; how large the effect is,
    symmetry does not say. The tensors of all four are time-even. Made from its name,
    ``TensorProperty("piezoelectric")``, in any case and with white space around it.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Printed source: ITA 2016 Table 3.2.2.1 (p. 738), the classes that allow pyroelectricity,
    piezoelectricity and optical activity.

    Guide: <https://manganite.github.io/symcrys/tensors.html#the-properties-that-a-group-allows>.

    >>> TensorProperty("piezoelectric")
    <TensorProperty.Piezoelectric: 'piezoelectric'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Pyroelectric = "pyroelectric"
    Ferroaxial = "ferroaxial"
    Gyrotropic = "gyrotropic"
    Piezoelectric = "piezoelectric"

    def spec(self) -> TensorSpec:
        """What kind of tensor describes the property: a polar vector for pyroelectricity, an axial
        vector for ferroaxial order, an axial tensor of rank 2, symmetric, for gyrotropy, and a
        polar tensor of rank 3, symmetric in its last two indices, for piezoelectricity.

        >>> TensorProperty.Pyroelectric.spec()
        TensorSpec(<TensorRank.One: 'One'>, <TensorKind.Polar: 'polar'>, <IntrinsicSymmetry.General: 'general'>)
        """
        return cast("TensorSpec", _native.tensor_property_spec(self.name))


class MagneticTensorProperty(_Written, _Read):
    """A property that a crystal has only if its magnetic symmetry leaves the tensor of the property
    different from zero.

    Four are those of a `TensorProperty`, whose tensors time reversal leaves unchanged: a magnetic
    point group has them exactly where its crystal class does. The tensors of the other four change
    sign under time reversal; a grey group, that of a crystal without magnetic order, has none of
    them:

    - ``Ferrotoroidic``: a spontaneous toroidal moment, a polar vector; it is allowed exactly where
      the magnetoelectric tensor need not be symmetric;
    - ``Ferromagnetic``: a spontaneous magnetization, of a ferromagnet, a ferrimagnet or a weak
      ferromagnet, an axial vector;
    - ``Magnetoelectric``: the linear magnetoelectric effect, a polarization linear in the magnetic
      field, ``P_i = α_ij H_j``, an axial tensor of rank 2;
    - ``Piezomagnetic``: a magnetization linear in the stress, ``M_i = Λ_ijk T_jk``, an axial tensor
      of rank 3, symmetric in j and k.

    `MagneticPointGroup.allows_property` answers whether a group has the property. Made from its
    name, ``MagneticTensorProperty("ferromagnetic")``, in any case and with white space around it,
    or from a `TensorProperty`.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is
    neither a `str` nor a `TensorProperty`.

    Printed source: ITC Vol. D, 2nd ed. (2013), the groups that allow the time-odd properties,
    Table 1.5.2.4 (p. 113) for ferromagnetism, Table 1.5.8.1 (p. 139) for the magnetoelectric
    effect, with footnote 3 (p. 140) for the toroidal moment, and Table 1.5.7.1 (p. 135) for
    piezomagnetism.

    Guide: <https://manganite.github.io/symcrys/tensors.html#the-properties-that-a-group-allows>.

    >>> MagneticTensorProperty("ferromagnetic")
    <MagneticTensorProperty.Ferromagnetic: 'ferromagnetic'>
    >>> MagneticTensorProperty(TensorProperty.Piezoelectric)
    <MagneticTensorProperty.Piezoelectric: 'piezoelectric'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Pyroelectric = "pyroelectric"
    Ferroaxial = "ferroaxial"
    Gyrotropic = "gyrotropic"
    Piezoelectric = "piezoelectric"
    Ferrotoroidic = "ferrotoroidic"
    Ferromagnetic = "ferromagnetic"
    Magnetoelectric = "magnetoelectric"
    Piezomagnetic = "piezomagnetic"

    @classmethod
    def _missing_(cls, value: object) -> MagneticTensorProperty:
        # A text other than the one the crate writes, or a member of `TensorProperty`: the member
        # that the crate reads in the text or makes of the property.
        return cls[_native.magnetic_tensor_property_read(value)]

    def spec(self) -> MagneticTensorSpec:
        """What kind of tensor describes the property, and whether time reversal changes its sign: a
        polar vector for ferrotoroidic order, an axial vector for ferromagnetism, an axial tensor of
        rank 2 for the magnetoelectric effect and an axial tensor of rank 3, symmetric in its last
        two indices, for piezomagnetism, all time-odd; those of a `TensorProperty` are time-even.

        >>> MagneticTensorProperty.Ferromagnetic.spec().time_parity()
        <TimeParity.Odd: 'odd'>
        """
        return cast("MagneticTensorSpec", _native.magnetic_tensor_property_spec(self.name))

    def voigt_factors(self) -> list[VoigtFactor] | None:
        """The factors of Voigt's notation of the tensor, one for each contracted pair of indices,
        where they are settled: two for piezomagnetism, ``Λ_i4 = 2Λ_i23``; `None` for the other
        properties.

        The piezoelectric tensor has the factor 2 as the piezoelectric d and 1 as the susceptibility
        of second-harmonic generation, so that the caller chooses; the tensors of the others have
        rank 1 or 2 and are written with their own indices.

        >>> MagneticTensorProperty.Piezomagnetic.voigt_factors()
        [<VoigtFactor.Two: 'Two'>]
        >>> MagneticTensorProperty.Magnetoelectric.voigt_factors() is None
        True
        """
        return cast(
            "list[VoigtFactor] | None",
            _native.magnetic_tensor_property_voigt_factors(self.name),
        )


class TensorKind(_Written, _Read):
    """Whether a property tensor is polar or axial: an axial one changes its sign against a polar
    one under the inversion, a reflection or a rotoinversion.

    An electric polarization is a polar vector, a magnetization an axial one. Made from its name,
    ``TensorKind("axial")``, in any case and with white space around it.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/tensors.html#the-kind-of-a-tensor>.

    >>> TensorKind("axial")
    <TensorKind.Axial: 'axial'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Polar = "polar"
    Axial = "axial"


class TensorRank(_Ordered):
    """The rank of a property tensor, its number of indices, from 0 for a scalar to 4.

    Made from the number, ``TensorRank(3)``, or from the name of a member, ``TensorRank("Three")``;
    ``<`` orders the ranks by the number.

    Raises `InvalidInputError` for a number above 4, `ValueError` for a negative one or an
    array-like, `OverflowError` for one beyond the 64-bit integers, and `TypeError` for any other
    value.

    Guide: <https://manganite.github.io/symcrys/tensors.html#the-kind-of-a-tensor>.

    >>> TensorRank(3)
    <TensorRank.Three: 'Three'>
    >>> TensorRank.Two < TensorRank.Four
    True
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Zero = "Zero"
    One = "One"
    Two = "Two"
    Three = "Three"
    Four = "Four"

    @classmethod
    def _missing_(cls, value: object) -> TensorRank:
        # A number of indices: the rank that the crate makes of it.
        return cls[_native.tensor_rank_read(value)]

    def number(self) -> int:
        """The number of indices, 0 to 4.

        >>> TensorRank.Four.number()
        4
        """
        return _native.tensor_rank_number(self.name)


class IntrinsicSymmetry(_Written, _Read):
    """The symmetry of a property tensor under exchange of its own indices, which it has in every
    crystal.

    Each applies at certain ranks only (`applies_at`). The formula with a V is the Jahn symbol, by
    which tables name the kinds of tensors, here for the rank n:

    - ``General``: none, ``Vⁿ``, at every rank;
    - ``SymmetricFirstPair``: the first two indices can be exchanged, ``[V²]Vⁿ⁻²``, at rank 2 a
      symmetric tensor, such as the strain, at rank 3 ``e_ijk = e_jik``; rank 2 or more;
    - ``SymmetricLastPair``: the last two indices can be exchanged, ``Vⁿ⁻²[V²]``, ``d_ijk = d_ikj``
      at rank 3, as of the piezoelectric tensor and the susceptibility of second-harmonic
      generation; rank 2 or more, at rank 2 the same as the first pair;
    - ``TotallySymmetric``: all indices can be exchanged, ``[Vⁿ]``, as of the susceptibility of
      second-harmonic generation under Kleinman's condition; rank 2 or more;
    - ``Antisymmetric``: the exchange of the two indices changes the sign, ``{V²}``,
      ``t_ij = −t_ji``; rank 2;
    - ``SymmetricPairs``: the indices of the first pair can be exchanged and those of the last, but
      not the pairs, ``[V²][V²]``, as of the photoelastic tensor; rank 4;
    - ``SymmetricPairsExchangeable``: the indices of each pair can be exchanged and the pairs as
      well, ``[[V²][V²]]``, as of the elastic stiffnesses, ``c_ijkl = c_jikl = c_klij``; rank 4.

    Made from its name, ``IntrinsicSymmetry("symmetric last pair")``, in any case and with white
    space around it, its words also joined by ``-``.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/tensors.html#the-kind-of-a-tensor>.

    >>> IntrinsicSymmetry("symmetric pairs exchangeable")
    <IntrinsicSymmetry.SymmetricPairsExchangeable: 'symmetric pairs exchangeable'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    General = "general"
    SymmetricFirstPair = "symmetric first pair"
    SymmetricLastPair = "symmetric last pair"
    TotallySymmetric = "totally symmetric"
    Antisymmetric = "antisymmetric"
    SymmetricPairs = "symmetric pairs"
    SymmetricPairsExchangeable = "symmetric pairs exchangeable"

    def applies_at(self, rank: TensorRank) -> bool:
        """Whether a tensor of the rank `rank`, a `TensorRank`, has the indices that the symmetry
        exchanges: a symmetric pair and total symmetry need rank 2 or more, antisymmetry rank 2, two
        pairs rank 4.

        Raises `TypeError` for a rank that is no `TensorRank`.

        >>> IntrinsicSymmetry.Antisymmetric.applies_at(TensorRank.Two)
        True
        >>> IntrinsicSymmetry.Antisymmetric.applies_at(TensorRank.Three)
        False
        """
        return _native.intrinsic_symmetry_applies_at(self.name, rank)


class TimeParity(_Written, _Read):
    """Whether time reversal leaves a property tensor unchanged, even, or changes its sign, odd.

    Made from its name, ``TimeParity("odd")``, in any case and with white space around it.

    Raises `ParseError` for a text that is none of its names and `TypeError` for a value that is no
    `str`.

    Guide: <https://manganite.github.io/symcrys/tensors.html#the-kind-of-a-tensor>.

    >>> TimeParity("odd")
    <TimeParity.Odd: 'odd'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Even = "even"
    Odd = "odd"


class VoigtFactor(enum.Enum):
    """The factor between a component in Voigt's notation and the component of the tensor, for the
    indices 4, 5 and 6 of a pair: one or two.

    It depends on the quantity. It is two where the component stands for the sum of the two equal
    ones, as for the strain, ``S₄ = 2S₂₃``, the piezoelectric d and the elastic compliances s, one
    where it is the component itself, as for the stress, ``T₄ = T₂₃``, the piezoelectric e, the
    elastic stiffnesses c and the susceptibility of second-harmonic generation. The caller gives one
    per pair of indices, two at rank 4.

    Printed source: ITC Vol. D, 2nd ed. (2013), § 1.1.4.10 (pp. 24–27); for the susceptibility
    § 1.7.2.2.1.3 (p. 185).

    Guide: <https://manganite.github.io/symcrys/tensors.html#voigts-notation>.

    >>> VoigtFactor.Two.factor()
    2.0
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    One = "One"
    Two = "Two"

    def factor(self) -> float:
        """The factor as a number, 1 or 2.

        >>> VoigtFactor.One.factor()
        1.0
        """
        return _native.voigt_factor_factor(self.name)
