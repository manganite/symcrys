"""The elastic constants of quartz, class 32, by classes: those that are equal or opposite, and the
one that others determine, with the pairs of indices in Voigt's notation."""

from symcrys import ComponentClass, IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec
from symcrys.crystal_classes import CrystalClass


def name(component: list[int]) -> str:
    """The name of a component, such as c14 for xxyz."""
    pairs = [(component[0], component[1]), (component[2], component[3])]
    a, b = sorted(i + 1 if i == j else 9 - (i + 1) - (j + 1) for i, j in pairs)
    return f"c{a}{b}"


def members(one: ComponentClass) -> list[str]:
    """The names of the components of a class with their signs, each once."""
    signed = zip(one.components(), one.factors())
    return list(dict.fromkeys(("-" if factor < 0 else "") + name(c) for c, factor in signed))


elastic = TensorSpec(
    TensorRank.Four, TensorKind.Polar, IntrinsicSymmetry.SymmetricPairsExchangeable
)
quartz = CrystalClass("32").standard_setting()
classes = quartz.tensor_form(elastic).component_classes()
for one in classes:
    line = " = ".join(members(one))
    if not one.is_independent():
        terms = [f"{x:+.1f} {name(classes[of].components()[0])}" for of, x in one.terms()]
        line = f"{line} = {' '.join(terms)}"
    print(line)
