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
    """The kind of an operation with a translation part, as ITA names the symmetry operations
    (ITA 2016 Table 2.1.2.1, p. 145): the identity, a translation, a rotation, a screw rotation,
    the inversion, a rotoinversion, a reflection or a glide reflection. On a line the reflection
    through a point is a reflection; in the plane the inversion is the rotation 2. Its value is
    its name as ITA 2016 § 1.2.1 (pp. 12–13) names the type of isometry, in lower case and with
    its words separated by a space, which the class reads in any case and with any spaces or a
    ``-`` between its words.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``AffineOperationKind``: <https://docs.rs/symcrys/latest/symcrys/enum.AffineOperationKind.html>.

    >>> from symcrys.plane_groups import PlaneGroup
    >>> PlaneGroup.Pg.standard_setting().describe_operations()[1].kind
    <AffineOperationKind.GlideReflection: 'glide reflection'>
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
    """The kind of a symmetry element, named after its defining operation (ITA 2016 Table
    1.2.3.1, pp. 20–21): a mirror, a glide line or plane, a rotation point or axis, a screw axis,
    a rotoinversion axis or a centre of inversion, in this order. Its value is a word of one of
    the printed names of the kind, the same in every dimension (``mirror``, ``inversion
    centre``); the class reads it in any case and with any spaces or a ``-`` between its words,
    and the names of the kind that ITA 2016 Tables 1.2.3.1 (p. 20) and 2.1.2.1 (p. 145) print
    (``mirror plane``, ``mirror line``, ``rotation point``, …), without the adjective of a glide
    plane and the order of an axis.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``SymmetryElementKind``: <https://docs.rs/symcrys/latest/symcrys/enum.SymmetryElementKind.html>.

    >>> SymmetryElementKind.Mirror < SymmetryElementKind.Centre
    True
    >>> str(SymmetryElementKind.Centre)
    'inversion centre'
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
    """The kind of a point operation (ITA 2016 Table 2.1.2.1, p. 145). In the plane an operation
    is the identity, a rotation or a reflection in a line: the inversion of the plane is the
    rotation 2. Its value is its name as ITA 2016 § 1.2.1 (pp. 12–13) names the type of
    isometry, in lower case, which the class reads in any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``OperationKind``: <https://docs.rs/symcrys/latest/symcrys/enum.OperationKind.html>.

    >>> from symcrys import OperationDescription
    >>> OperationDescription("m_001", dimension=3).kind
    <OperationKind.Reflection: 'reflection'>
    >>> str(OperationKind.Rotoinversion)
    'rotoinversion'
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Identity = "identity"
    Inversion = "inversion"
    Rotation = "rotation"
    Rotoinversion = "rotoinversion"
    Reflection = "reflection"


class Sense(_Written, _Read):
    """The sense of a rotation or rotoinversion of order 3, 4 or 6 (ITA 2016 § 1.4.2.1, p. 50):
    ``+`` for a rotation by +360°/n, counter-clockwise seen from the tip of the axis towards the
    origin; for a rotoinversion that of its rotation. In the plane ``+`` turns a towards b. Its
    value is its name, ``positive`` or ``negative``, as ITA 2016 § 1.2.1 (p. 12) names the senses
    of rotation, which the class reads in any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``Sense``: <https://docs.rs/symcrys/latest/symcrys/enum.Sense.html>.

    >>> from symcrys import OperationDescription
    >>> OperationDescription("3-_001", dimension=3).sense
    <Sense.Minus: 'negative'>
    >>> Sense("Positive")
    <Sense.Plus: 'positive'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Plus = "positive"
    Minus = "negative"


class TensorProperty(_Written, _Read):
    """A property of a crystal class that is the question whether a time-even tensor is allowed:
    pyroelectricity, ferroaxiality, gyrotropy (optical activity) and piezoelectricity; the classes
    that allow them: ITA 2016 Table 3.2.2.1, p. 738. Its value is the crate's text, which
    the class reads in any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``TensorProperty``: <https://docs.rs/symcrys/latest/symcrys/enum.TensorProperty.html>.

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
        """The specification of the tensor of the property: the pyroelectric vector polar, the
        ferroaxial vector axial, the gyration tensor axial of rank 2 symmetric in its pair, the
        piezoelectric tensor polar of rank 3 symmetric in its last pair.

        >>> TensorProperty.Pyroelectric.spec()
        TensorSpec(<TensorRank.One: 'One'>, <TensorKind.Polar: 'polar'>, <IntrinsicSymmetry.General: 'general'>)
        """
        return cast("TensorSpec", _native.tensor_property_spec(self.name))


class MagneticTensorProperty(_Written, _Read):
    """A property of a magnetic point group that is the question whether a tensor is allowed: the
    four of `TensorProperty`, time-even, and the time-odd ferrotoroidicity, ferromagnetism, the
    linear magnetoelectric effect and piezomagnetism (ITC Vol. D § 1.5, pp. 105–149). Its value is
    the crate's text; the class makes the member from it, in any case, and from a member of
    `TensorProperty`, the same property.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is neither a `str` nor a member of `TensorProperty`.

    The crate's ``MagneticTensorProperty``: <https://docs.rs/symcrys/latest/symcrys/enum.MagneticTensorProperty.html>.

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
        """The specification of the tensor of the property, with its time parity: the toroidal
        moment polar and time-odd, the magnetization axial and time-odd, the magnetoelectric
        tensor axial of rank 2 and time-odd, the piezomagnetic tensor axial of rank 3, symmetric in
        its last pair and time-odd; those of `TensorProperty` time-even.

        >>> MagneticTensorProperty.Ferromagnetic.spec().time_parity()
        <TimeParity.Odd: 'odd'>
        """
        return cast("MagneticTensorSpec", _native.magnetic_tensor_property_spec(self.name))

    def voigt_factors(self) -> list[VoigtFactor] | None:
        """The factors of Voigt's notation of the tensor of the property where ITC names them,
        one per contracted index pair: ``Λ_i4 = 2Λ_i23`` of piezomagnetism (eq. (1.5.7.4),
        p. 134); `None` for the others.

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
    """The kind of a property tensor: polar, or axial, which changes sign under an improper
    operation (ITC Vol. D § 1.1.4.5.3.3, p. 14). Its value is the crate's text, which
    the class reads in any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``TensorKind``: <https://docs.rs/symcrys/latest/symcrys/enum.TensorKind.html>.

    >>> TensorKind("axial")
    <TensorKind.Axial: 'axial'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Polar = "polar"
    Axial = "axial"


class TensorRank(_Ordered):
    """The rank of a property tensor, its number of indices, 0 to 4, ordered by it. Its value is
    the name of its member; the class makes the member from its number of indices, an `int`.

    Raises `InvalidInputError` for a number beyond the ranks, `ValueError` for a negative one,
    `OverflowError` for one beyond the 64-bit integers, and `TypeError` for a value that is no
    `int`.

    The crate's ``TensorRank``: <https://docs.rs/symcrys/latest/symcrys/enum.TensorRank.html>.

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
        """The number of indices.

        >>> TensorRank.Four.number()
        4
        """
        return _native.tensor_rank_number(self.name)


class IntrinsicSymmetry(_Written, _Read):
    """The intrinsic symmetry of a property tensor, the permutations of its indices that leave it
    unchanged: none, the first or the last pair symmetric, all indices, the first pair
    antisymmetric, both pairs symmetric, and both pairs symmetric and exchangeable. Its value is
    the crate's text, which the class reads in any case and with any spaces or a ``-`` between its
    words.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``IntrinsicSymmetry``: <https://docs.rs/symcrys/latest/symcrys/enum.IntrinsicSymmetry.html>.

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
        """Whether the intrinsic symmetry applies at the rank `rank`, a member of `TensorRank`:
        whether a tensor of that rank has the indices it permutes.

        Raises `TypeError` for a rank that is no member of `TensorRank`.

        >>> IntrinsicSymmetry.Antisymmetric.applies_at(TensorRank.Two)
        True
        >>> IntrinsicSymmetry.Antisymmetric.applies_at(TensorRank.Three)
        False
        """
        return _native.intrinsic_symmetry_applies_at(self.name, rank)


class TimeParity(_Written, _Read):
    """The time parity of a property tensor of a magnetic point group: even, or odd, which changes
    sign under time reversal. Its value is the crate's text, which the class reads in any case.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``TimeParity``: <https://docs.rs/symcrys/latest/symcrys/enum.TimeParity.html>.

    >>> TimeParity("odd")
    <TimeParity.Odd: 'odd'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Even = "even"
    Odd = "odd"


class VoigtFactor(enum.Enum):
    """The factor of the components of a contracted index 4, 5 or 6 in Voigt's notation (ITC
    Vol. D § 1.1.4.10, pp. 24–27): two where ITC defines the component as the sum of the two
    symmetric ones (the strain, the piezoelectric d), one where it is the component itself (the
    stress, the piezoelectric e). Its value is the name of its member.

    The crate's ``VoigtFactor``: <https://docs.rs/symcrys/latest/symcrys/enum.VoigtFactor.html>.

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
