"""The operations of a setting of a point group in their order, and its generators, each written
as the coordinate triplet of the general position: the class 32 of quartz in its setting 321."""

from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("32").standard_setting()
print(f"{setting}:")
for k, op in enumerate(setting.operations()):
    print(f"  ({k + 1}) {op}")
print(f"generators: {' '.join(str(op) for op in setting.generators())}")
