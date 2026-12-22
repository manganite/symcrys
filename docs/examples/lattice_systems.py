"""The lattice systems of space and of the plane, each with its Bravais lattices and its holohedry,
and which Bravais lattices are centred."""

from symcrys.lattices import LatticeSystem, PlaneLatticeSystem

for system in LatticeSystem:
    lattices = ", ".join(
        f"{lattice}{' (centred)' if lattice.is_centred() else ''}"
        for lattice in system.bravais_lattices()
    )
    print(f"{system}: {lattices}; holohedry {system.holohedry()}")
for plane in PlaneLatticeSystem:
    lattices = ", ".join(
        f"{lattice}{' (centred)' if lattice.is_centred() else ''}"
        for lattice in plane.bravais_lattices()
    )
    print(f"plane, {plane}: {lattices}; holohedry {plane.holohedry()}")
