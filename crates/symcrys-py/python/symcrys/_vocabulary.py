"""The enumerations of the generic results of the crate that a point group gives
(``crates/MAPPING.md``, rule E): the kinds and senses of the descriptions of operations and the
tensor properties. The package exports them at its root.
"""

from __future__ import annotations

import enum

from symcrys._enumerations import _Read, _Written

__all__ = ["OperationKind", "Sense", "TensorProperty"]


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
