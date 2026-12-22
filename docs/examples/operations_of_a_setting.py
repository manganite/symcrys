"""The operations of a setting in their order, numbered from 1 as in a general position, and the
numbers of its generators: of the crystal class -42m and of the plane group p4gm."""

from symcrys.crystal_classes import CrystalClass
from symcrys.plane_groups import PlaneGroup

for setting in (CrystalClass("-42m").standard_setting(), PlaneGroup("p4gm").standard_setting()):
    print(setting)
    operations = [str(op) for op in setting.operations()]
    for i, text in enumerate(operations):
        print(f"  ({i + 1}) {text}")
    for generator in setting.generators():
        print(f"  generator ({operations.index(str(generator)) + 1})")
