"""The enumerations of the generic results of the crate (``crates/MAPPING.md``, rule E): the kinds
and senses of the descriptions of operations, the kinds of the symmetry elements and the tensor
properties. The package exports them at its root.
"""

from __future__ import annotations

import enum

from symcrys._enumerations import _Ordered, _Read, _Written

__all__ = [
    "AffineOperationKind",
    "OperationKind",
    "Sense",
    "SymmetryElementKind",
    "TensorProperty",
]


class AffineOperationKind(enum.Enum):
    """The kind of an operation with a translation part, as ITA names the symmetry operations
    (ITA 2016 Table 2.1.2.1, p. 145): the identity, a translation, a rotation, a screw rotation,
    the inversion, a rotoinversion, a reflection or a glide reflection. On a line the reflection
    through a point is a reflection; in the plane the inversion is the rotation 2.

    The crate's ``AffineOperationKind``: <https://docs.rs/symcrys/latest/symcrys/enum.AffineOperationKind.html>.

    >>> from symcrys.plane_groups import PlaneGroup
    >>> PlaneGroup.Pg.default_setting().describe_operations()[1].kind
    <AffineOperationKind.GlideReflection: 'GlideReflection'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Identity = "Identity"
    Translation = "Translation"
    Rotation = "Rotation"
    ScrewRotation = "ScrewRotation"
    Inversion = "Inversion"
    Rotoinversion = "Rotoinversion"
    Reflection = "Reflection"
    GlideReflection = "GlideReflection"


class SymmetryElementKind(_Ordered):
    """The kind of a symmetry element, named after its defining operation (ITA 2016 Table
    1.2.3.1, pp. 20–21): a mirror, a glide line or plane, a rotation point or axis, a screw axis,
    a rotoinversion axis or a centre of inversion, in this order.

    The crate's ``SymmetryElementKind``: <https://docs.rs/symcrys/latest/symcrys/enum.SymmetryElementKind.html>.

    >>> SymmetryElementKind.Mirror < SymmetryElementKind.Centre
    True
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Mirror = "Mirror"
    Glide = "Glide"
    Rotation = "Rotation"
    Screw = "Screw"
    Rotoinversion = "Rotoinversion"
    Centre = "Centre"


class OperationKind(enum.Enum):
    """The kind of a point operation (ITA 2016 Table 2.1.2.1, p. 145). In the plane an operation
    is the identity, a rotation or a reflection in a line: the inversion of the plane is the
    rotation 2.

    The crate's ``OperationKind``: <https://docs.rs/symcrys/latest/symcrys/enum.OperationKind.html>.

    >>> from symcrys import OperationDescription
    >>> OperationDescription("m_001", dimension=3).kind
    <OperationKind.Reflection: 'Reflection'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Identity = "Identity"
    Inversion = "Inversion"
    Rotation = "Rotation"
    Rotoinversion = "Rotoinversion"
    Reflection = "Reflection"


class Sense(enum.Enum):
    """The sense of a rotation or rotoinversion of order 3, 4 or 6 (ITA 2016 § 1.4.2.1, p. 50):
    ``+`` for a rotation by +360°/n, counter-clockwise seen from the tip of the axis towards the
    origin; for a rotoinversion that of its rotation. In the plane ``+`` turns a towards b.

    The crate's ``Sense``: <https://docs.rs/symcrys/latest/symcrys/enum.Sense.html>.

    >>> from symcrys import OperationDescription
    >>> OperationDescription("3-_001", dimension=3).sense
    <Sense.Minus: 'Minus'>
    """

    _value_: str

    # The members, written by scripts/members.py from crates/members.txt.
    Plus = "Plus"
    Minus = "Minus"


class TensorProperty(_Written, _Read):
    """A property of a crystal class that is the question whether a time-even tensor is allowed:
    pyroelectricity, ferroaxiality, gyrotropy (optical activity) and piezoelectricity; the classes
    that allow them: ITA 2016 Table 3.2.2.1, p. 738. Its value is the crate's text.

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
