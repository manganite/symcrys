"""Crystallographic symmetry following the International Tables for Crystallography.

The version of the package, which is that of the crate ``symcrys``, is ``__version__``:

>>> import symcrys
>>> from importlib.metadata import version
>>> symcrys.__version__ == version("symcrys")
True
"""

from symcrys._native import __version__ as __version__

__all__: list[str] = []
