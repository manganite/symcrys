"""The positions of the full symbol of a setting along its symmetry directions, with the highest
rotation about each direction: the twofold axes of 321 and of 312."""

from symcrys.crystal_classes import CrystalClass

for setting in CrystalClass("32").settings()[:2]:
    print(f"{setting}:")
    for position in setting.symbol_positions():
        directions = ", ".join(
            f"{d.direction()} rotation {d.rotation() or 1}" for d in position.directions
        )
        print(f"  {position.position}: {position.symbol or '-'}; {directions}")
