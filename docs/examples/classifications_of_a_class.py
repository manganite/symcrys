"""The class -3m in the four classifications: its crystal system and crystal family, the lattice
systems on whose lattices it acts with their holohedries, and the axes of each of its settings."""

from symcrys.crystal_classes import CrystalClass

d3d = CrystalClass("-3m")
system = d3d.crystal_system()
print(f"-3m: crystal system {system}, crystal family {system.crystal_family()}")
for lattice in d3d.lattice_systems():
    lattices = ", ".join(str(b) for b in lattice.bravais_lattices())
    print(f"  lattice system {lattice}: {lattices}, holohedry {lattice.holohedry()}")
for setting in d3d.settings():
    axes = setting.axes()
    assert axes is not None, "a setting of -3m has axes"
    print(f"  setting {setting.number()}, {setting.full_symbol()}: {axes}")
