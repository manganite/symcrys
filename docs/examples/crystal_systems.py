"""The crystal systems of space and of the plane, each with its classes, its crystal family and the
lattice systems on whose lattices its classes act."""

from symcrys.crystal_classes import CrystalClass, CrystalSystem
from symcrys.plane_point_groups import PlaneCrystalSystem, PlanePointGroup

for system in CrystalSystem:
    classes = ", ".join(str(c) for c in CrystalClass if c.crystal_system() == system)
    family = system.crystal_family()
    lattices = ", ".join(str(lattice) for lattice in system.lattice_systems())
    print(f"{system}: {classes}; crystal family {family} ({family.symbol()}); ", end="")
    print(f"lattice systems {lattices}")
for plane in PlaneCrystalSystem:
    groups = ", ".join(str(g) for g in PlanePointGroup if g.crystal_system() == plane)
    plane_family = plane.crystal_family()
    lattices = ", ".join(str(lattice) for lattice in plane.lattice_systems())
    print(f"plane, {plane}: {groups}; crystal family {plane_family} ", end="")
    print(f"({plane_family.symbol()}); ", end="")
    print(f"lattice systems {lattices}")
