"""A Cartesian direction near the fourfold axis of 4/mmm and nearer to a mirror plane: the wider
the tolerance, the more special the element it is taken to lie on."""

from symcrys import EPSILON
from symcrys.crystal_classes import CrystalClass

group = CrystalClass("4/mmm").standard_setting().cartesian_group()
direction = [0.02, 0.005, 1.0]
for name, tolerance in [("default", EPSILON), ("0.01", 0.01), ("0.03", 0.03)]:
    site = group.site_symmetry(direction, tolerance=tolerance)
    print(
        f"tolerance {name}: kept by {len(site.operations)} of the operations, "
        f"{site.multiplicity} equivalent directions"
    )
