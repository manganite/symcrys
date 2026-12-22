"""A group with translations built from its lattice, its centring translations and its selected
generators: the generators, the number of operations and the point group of their linear parts."""

from collections.abc import Sequence

from symcrys import AffineOp, FractionArray
from symcrys.frieze_groups import FriezeGroup
from symcrys.plane_groups import PlaneGroup


def listed(operations: Sequence[AffineOp]) -> str:
    """The operations, separated by semicolons."""
    return "; ".join(str(op) for op in operations)


def point(translation: FractionArray) -> str:
    """The coordinates of a translation, separated by commas."""
    return ",".join(str(x) for x in translation)


for symbol in ["p4gm", "c2mm"]:
    group = PlaneGroup(symbol)
    setting = group.standard_setting()
    centring = [point(t) for t in group.centring_translations()]
    print(f"{setting}, lattice {group.bravais_lattice()}:")
    if centring:
        print(f"  centring translations: {'; '.join(centring)}")
    print(f"  generators: {listed(setting.generators())}")
    print(f"  {len(setting.operations())} operations modulo the lattice")
    print(f"  point group {setting.point_group()}")
p11g = FriezeGroup("p11g").standard_setting()
print(f"{p11g}:")
print(f"  generators: {listed(p11g.generators())}")
print(f"  {len(p11g.operations())} operations modulo the lattice")
print(f"  point group {p11g.point_group()}")
