"""The base of the classes of the enumerations of the crate whose variants carry data: a class with
one immutable subclass per variant, nested in it, matched with ``match`` by the fields of the
variant (``__match_args__``).
"""

# The rule of these classes: `crates/MAPPING.md`, rule D.

from __future__ import annotations

from types import FunctionType
from typing import ClassVar, TypeVar

_V = TypeVar("_V", bound="_Variant")


def _nest(outer: type, variant: type, name: str) -> None:
    """Gives `outer` the class `variant` as its attribute `name`, as a class nested in it, the
    methods named under the class (by ``dataclass`` as well) under its new name; no other function
    of its dict is its own (``dataclasses._replace`` is one of every dataclass)."""
    defined = f"{variant.__qualname__}."
    variant.__name__ = name
    variant.__qualname__ = f"{outer.__qualname__}.{name}"
    for member in vars(variant).values():
        if isinstance(member, FunctionType) and member.__qualname__.startswith(defined):
            member.__qualname__ = f"{variant.__qualname__}.{member.__name__}"
    setattr(outer, name, variant)


class _Variant:
    """A value of an enumeration of the crate with data: a variant as a class with its fields.
    Two values are equal where they are of one variant with equal fields, as in the crate."""

    __slots__ = ()
    # The fields of a variant, in their order, which its class sets (`dataclass`).
    __match_args__: ClassVar[tuple[str, ...]] = ()

    def __new__(cls: type[_V], *args: object, **kwargs: object) -> _V:
        # A value is one of its variants: the class of the enumeration has none of its own, as the
        # crate's enumeration has none.
        if "__dataclass_fields__" not in vars(cls):
            variants = ", ".join(
                f"{cls.__name__}.{name}"
                for name, value in vars(cls).items()
                if isinstance(value, type) and issubclass(value, cls)
            )
            raise TypeError(f"{cls.__name__} is made as one of its variants: {variants}")
        return super().__new__(cls)

    def __post_init__(self) -> None:
        # The fields are read as the crate reads them where the native module writes the text of
        # the value, which refuses a field of another type or range (`TypeError`, `ValueError`).
        str(self)

    def __eq__(self, other: object) -> bool:
        if type(other) is not type(self):
            return NotImplemented
        return all(getattr(self, f) == getattr(other, f) for f in self.__match_args__)


class _HashedVariant(_Variant):
    """A value of an enumeration of the crate with data that has a hash and no text form."""

    __slots__ = ()

    def __post_init__(self) -> None:
        # The fields are read as the crate reads them where the native module hashes the value,
        # which refuses a field of another type (`TypeError`): the type has no text form.
        hash(self)
