"""The methods of the layer under the names of the classes that a caller has.

Python names a method in a refusal of its arguments, in a pickle and in ``help()`` by the class
that defines it. The methods that several classes have alike are defined once, in a base private to
the package, and the variants of an enumeration with data in a class of the module that is nested
in its enumeration afterwards; both are named here as the caller calls them.
"""

from __future__ import annotations

import re
from types import FunctionType


def _is_private(name: str) -> bool:
    return name.startswith("_")


def _annotations_of(cls: type, function: FunctionType) -> dict[str, object]:
    """The annotations of `function` as a method of `cls`: the type variable that stands for the
    class of the receiver, which its first argument declares, is the class
    (``list[Setting[_S]]`` is ``list[Setting[CrystalClass]]`` for ``self: _S``)."""
    receiver = function.__code__.co_varnames[0]
    annotations = dict(function.__annotations__)
    variable = re.search(r"\b_[A-Z]\b", str(annotations.pop(receiver, "")))
    if variable is None:
        return annotations
    name = rf"\b{variable.group()}\b"
    return {n: re.sub(name, cls.__name__, str(a)) for n, a in annotations.items()}


def _method_of(cls: type, function: FunctionType) -> FunctionType:
    """The function `function` as a method of the class `cls`, named as one of it."""
    method = FunctionType(
        function.__code__,
        function.__globals__,
        function.__name__,
        function.__defaults__,
        function.__closure__,
    )
    method.__kwdefaults__ = function.__kwdefaults__
    method.__annotations__ = _annotations_of(cls, function)
    method.__doc__ = function.__doc__
    method.__module__ = cls.__module__
    method.__qualname__ = f"{cls.__qualname__}.{function.__name__}"
    return method


class _OwnMethods:
    """A base whose public subclasses have the public methods of their private bases as methods of
    their own, so that Python names them by the class the caller called
    (``CrystalClass.setting_with() got an unexpected keyword argument``)."""

    __slots__ = ()

    def __init_subclass__(cls, **kwargs: object) -> None:
        """Gives a public subclass the methods of its private bases as its own."""
        super().__init_subclass__(**kwargs)
        if _is_private(cls.__name__):
            return
        for base in cls.__mro__[1:]:
            if not _is_private(base.__name__):
                continue
            for name, member in vars(base).items():
                if _is_private(name) or name in vars(cls):
                    continue
                if isinstance(member, FunctionType):
                    setattr(cls, name, _method_of(cls, member))
                elif isinstance(member, classmethod):
                    function = member.__func__
                    assert isinstance(function, FunctionType)
                    setattr(cls, name, classmethod(_method_of(cls, function)))


def _nest(outer: type, variant: type, name: str) -> None:
    """Gives `outer` the class `variant` as its attribute `name`, as a class nested in it, its
    methods (those that ``dataclass`` made included) named as those of the nested class."""
    variant.__name__ = name
    variant.__qualname__ = f"{outer.__qualname__}.{name}"
    for member in vars(variant).values():
        if isinstance(member, FunctionType):
            member.__qualname__ = f"{variant.__qualname__}.{member.__name__}"
    setattr(outer, name, variant)
