"""The text of a setting, read back as the same setting: a qualifier only where the full symbol
alone names another setting."""

from symcrys import Setting
from symcrys.crystal_classes import CrystalClass
from symcrys.magnetic_point_groups import MagneticPointGroup

for text in ["3 2, rhombohedral axes", "321", "-3 2/m", "−3m, Rhombohedral  Axes"]:
    setting = Setting(CrystalClass, text)
    print(f"{text}: setting {setting.number()} of {setting.key()}, written {setting}")

classes = [s for c in CrystalClass for s in c.settings()]
assert all(Setting(CrystalClass, str(s)) == s for s in classes)
print(f"{len(classes)} settings of the crystal classes read back from their texts")
magnetic = [s for g in MagneticPointGroup for s in g.settings()]
assert all(Setting(MagneticPointGroup, str(s)) == s for s in magnetic)
print(f"{len(magnetic)} settings of the magnetic point groups read back from their texts")
