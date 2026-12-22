"""The settings 321 and 312 of the class 32: one crystal system and one coordinate system, with
the twofold axes along the second or along the third set of its symmetry directions."""

from symcrys.crystal_classes import CrystalClass

d3 = CrystalClass("32")
for setting in d3.settings()[:2]:
    axes = setting.axes()
    assert axes is not None, "a setting of 32 has axes"
    print(f"{setting}: {d3.crystal_system()}, {axes}")
    for position in setting.symbol_positions():
        twofold = [str(d.direction()) for d in position.directions if d.rotation() == 2]
        if twofold:
            print(f"  twofold axes along {', '.join(twofold)}: position {position.position}")
