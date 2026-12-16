"""The native module of the package, built with PyO3."""

__all__ = ["version"]

def version() -> str:
    """The version of the package, which is that of the crate ``symcrys``."""
