"""The polar axes and the nonpolar directions of some crystal classes, equivalent sets together."""

from symcrys.crystal_classes import CrystalClass

for symbol in ("32", "4mm", "-4", "23", "m", "4/mmm"):
    setting = CrystalClass(symbol).standard_setting()
    print(setting)
    print("  polar axes:", " ".join(map(str, setting.polar_axes())) or "-")
    for equivalent in setting.nonpolar_directions():
        print("  nonpolar:", " ".join(map(str, equivalent)))
