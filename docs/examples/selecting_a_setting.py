"""A setting selected by its number, by its symbol, by its axes or unique axis, or as the standard
setting."""

from symcrys.crystal_classes import CrystalClass
from symcrys.lattices import AxialSystem, UniqueAxis
from symcrys.plane_point_groups import PlanePointGroup

d3 = CrystalClass("32")
print(f"standard setting: {d3.standard_setting()}")
print(f"setting 2: {d3.setting(2)}")
print(f"symbol 312: {d3.setting_with(symbol='312')}")
print(f"rhombohedral axes: {d3.setting_with(axes=AxialSystem.Rhombohedral)}")
# A symbol that several settings share names the standard setting.
print(f"symbol 32: {d3.setting_with(symbol='32')}")
print(f"symbol 32, rhombohedral axes: {d3.setting_with(symbol='32', axes=AxialSystem.Rhombohedral)}")
print(f"2/m, unique axis c: {CrystalClass('2/m').setting_with(unique_axis=UniqueAxis.C)}")
print(f"plane 3m, symbol 31m: {PlanePointGroup('3m').setting_with(symbol='31m')}")
