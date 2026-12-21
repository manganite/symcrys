"""The settings of a group in their order, the standard setting first: their numbers, their short
and full symbols, and the axes or the unique axis that tell them apart."""

from symcrys.crystal_classes import CrystalClass
from symcrys.plane_point_groups import PlanePointGroup

for setting in CrystalClass("-3m").settings():
    axes = setting.axes()
    assert axes is not None
    # The axes are printed by the name of their member until the axial system has a text form.
    print(
        f"-3m, setting {setting.number()}{' (standard)' if setting.is_standard() else ''}: "
        f"{setting.symbol()}, full symbol {setting.full_symbol()}, {axes.name.lower()} axes"
    )
for setting in CrystalClass("2/m").settings():
    axis = setting.unique_axis()
    assert axis is not None
    print(
        f"2/m, setting {setting.number()}: {setting.symbol()}, full symbol {setting.full_symbol()}, "
        f"unique axis {axis.letter()}"
    )
for plane in PlanePointGroup("3m").settings():
    print(f"plane 3m, setting {plane.number()}: {plane.symbol()}")
