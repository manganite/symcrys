"""The settings of three black-and-white point groups: symbol, full symbol, and the change from
the standard setting."""

from symcrys.magnetic_point_groups import MagneticPointGroup

for symbol in ["2'm'm", "4'/mmm'", "-3'm'"]:
    group = MagneticPointGroup(symbol)
    print(group)
    for setting in group.settings():
        print(
            f"  {setting.number()}: {setting.symbol()}, {setting.full_symbol()}; "
            f"change {setting.change_from_standard()}"
        )
