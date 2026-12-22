"""The four classifications for the class -3m: its crystal system and crystal family, the lattice
systems on whose lattices it acts with their holohedries, and the axes of each of its settings."""

from symcrys.crystal_classes import CrystalClass

d3d = CrystalClass("-3m")
system = d3d.crystal_system()
print(f"-3m: crystal system {system}, crystal family {system.crystal_family()}")
for lattice in d3d.lattice_systems():
    lattices = ", ".join(str(b) for b in lattice.bravais_lattices())
    print(f"  lattice system {lattice}: {lattices}, holohedry {lattice.holohedry()}")
for setting in d3d.settings():
    print(f"  setting {setting.number()}, {setting.full_symbol()}: {setting.axes()}")
