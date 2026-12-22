"""The family group and the unitary subgroup of each magnetic group of the class -3m, and the map
of two operations of the grey group onto its family group."""

from symcrys.crystal_classes import CrystalClass
from symcrys.magnetic_point_groups import MagneticPointGroup

crystal_class = CrystalClass("-3m")
for group in MagneticPointGroup:
    if group.crystal_class() is not crystal_class:
        continue
    setting = group.standard_setting()
    subgroup = setting.unitary_subgroup().key()
    print(
        f"{group}: family group {setting.family_group_map().setting()}, "
        f"unitary subgroup {subgroup} of order {subgroup.order()}"
    )
grey = MagneticPointGroup.grey(crystal_class).standard_setting()
family_map = grey.family_group_map()
for k in [1, 13]:
    image = family_map.setting().operations()[family_map.correspondence()[k]]
    print(f"{grey.operations()[k]} onto {image}")
