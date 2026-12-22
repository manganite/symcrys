"""The symmetry elements of -3m1, the Laue class of 32: each with its kind, its n, its axis (of a
mirror its normal), its location through the origin, and the inversion point of the
rotoinversion axis."""

from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("-3m").standard_setting()
print(f"{setting}:")
for element in setting.symmetry_elements():
    axis = "-" if element.axis is None else str(element.axis)
    point = element.inversion_point
    at = "" if point is None else f", inversion point {' '.join(str(x) for x in point)}"
    print(f"  {element.kind} {element.n}, axis {axis}, at {element.location}{at}")
