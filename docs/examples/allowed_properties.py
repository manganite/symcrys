"""The properties that the crystal class 32 and the magnetic groups of the class -3m allow, and
the number of the magnetic point groups that allow each time-odd property."""

from symcrys import MagneticTensorProperty, TimeParity
from symcrys.crystal_classes import CrystalClass
from symcrys.magnetic_point_groups import MagneticPointGroup

quartz = CrystalClass("32")
print(f"{quartz}: {', '.join(str(p) for p in quartz.allowed_properties())}")
for symbol in ["-3m1'", "-3m", "-3m'", "-3'm'", "-3'm"]:
    group = MagneticPointGroup(symbol)
    print(f"{group}: {', '.join(str(p) for p in group.allowed_properties()) or 'none'}")
for magnetic in MagneticTensorProperty:
    if magnetic.spec().time_parity() is TimeParity.Even:
        continue
    count = sum(group.allows_property(magnetic) for group in MagneticPointGroup)
    print(f"{magnetic}: {count} groups")
