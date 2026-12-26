"""The asymmetric units of two plane groups and of a frieze group: the conditions of each with
their inequalities (m,n)·(x,y) ≤ c, and the vertices and unbounded directions of the region."""

from symcrys import AsymmetricUnit
from symcrys.frieze_groups import FriezeGroup
from symcrys.plane_groups import PlaneGroup


def show(unit: AsymmetricUnit) -> None:
    """The conditions with their inequalities, the vertices and, for an unbounded unit, the directions."""
    for condition in unit.conditions():
        inequalities = []
        for inequality in condition.inequalities():
            a, b = inequality.coefficients
            inequalities.append(f"({a},{b})·(x,y) ≤ {inequality.bound}")
        print(f"  {condition}: {', '.join(inequalities)}")
    vertices = [",".join(str(c) for c in v) for v in unit.vertices()]
    print(f"  vertices {'; '.join(vertices)}")
    if unit.directions():
        directions = [",".join(str(c) for c in d) for d in unit.directions()]
        print(f"  directions {'; '.join(directions)}")


for symbol in ["p4gm", "p6mm"]:
    setting = PlaneGroup(symbol).standard_setting()
    print(f"{setting}:")
    show(setting.asymmetric_unit())
p11m = FriezeGroup("p11m").standard_setting()
print(f"frieze group {p11m}:")
show(p11m.asymmetric_unit())
