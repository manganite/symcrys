"""The Patterson symmetry of each plane group and each frieze group: the symmorphic group of its
lattice whose point group is its Laue class."""

from symcrys.frieze_groups import FriezeGroup
from symcrys.plane_groups import PlaneGroup

plane = [f"{g} {g.patterson_symmetry()}" for g in PlaneGroup]
print(f"plane groups: {', '.join(plane)}")
frieze = [f"{g} {g.patterson_symmetry()}" for g in FriezeGroup]
print(f"frieze groups: {', '.join(frieze)}")
