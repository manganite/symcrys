"""The asymmetric units of two plane groups and of a frieze group: the inequalities
(a,b)·(x,y) ≤ c that bound each, and the vertices and unbounded directions of the region."""

from symcrys import AsymmetricUnit
from symcrys.frieze_groups import FriezeGroup
from symcrys.plane_groups import PlaneGroup


def show(unit: AsymmetricUnit) -> None:
    """The inequalities, the vertices and, for an unbounded unit, the directions."""
    for inequality in unit.inequalities():
        a, b = inequality.coefficients
        print(f"  ({a},{b})·(x,y) <= {inequality.bound}")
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
