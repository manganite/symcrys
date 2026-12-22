"""The methods that several public classes have alike, as methods of each.

They are defined once, in a base private to the package. Python names a method in a refusal of its
arguments, in a pickle and in ``help()`` by the class that defines it, so each public class has a
copy of its own (``CrystalClass.setting_with() got an unexpected keyword argument``).
"""

from __future__ import annotations

from types import FunctionType
from typing import TypeVar

_C = TypeVar("_C", bound=type)


def _own_methods(cls: _C) -> _C:
    """Gives the public class `cls` the public methods of its private bases as its own."""
    for base in cls.__mro__[1:]:
        for name, member in vars(base).items() if base.__name__.startswith("_") else ():
            if name.startswith("_") or name in vars(cls):
                continue
            f = member.__func__ if isinstance(member, classmethod) else member
            # A property or a static method would keep the name of the base.
            assert isinstance(f, FunctionType) and not isinstance(member, staticmethod), name
            own = FunctionType(f.__code__, f.__globals__, name, f.__defaults__, f.__closure__)
            own.__kwdefaults__, own.__annotations__ = f.__kwdefaults__, dict(f.__annotations__)
            own.__doc__, own.__module__ = f.__doc__, cls.__module__
            own.__qualname__ = f"{cls.__qualname__}.{name}"
            setattr(cls, name, classmethod(own) if isinstance(member, classmethod) else own)
    return cls
