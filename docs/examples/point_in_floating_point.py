"""A point in floating point under a plane group: within the default tolerance it lies in the
general position; within a wider one it is set onto the special position it lies near, and its
site symmetry, Wyckoff position and orbit are those of the point there."""

from symcrys import FloatArray
from symcrys.plane_groups import PlaneGroup


def point(x: FloatArray) -> str:
    """The coordinates of a point to four decimals, separated by commas."""
    return ",".join(f"{c:.4f}" for c in x)


p4gm = PlaneGroup("p4gm").standard_setting()
x = [0.2501, 0.7499]
site = p4gm.site_symmetry(x)
position = p4gm.wyckoff_position(x)
print(
    f"default tolerance: {point(site.site)}, multiplicity {site.multiplicity}, "
    f"position {position.letter()}"
)
site = p4gm.site_symmetry(x, tolerance=1e-3)
position = p4gm.wyckoff_position(x, tolerance=1e-3)
print(
    f"tolerance 1e-3: {point(site.site)}, multiplicity {site.multiplicity}, "
    f"position {position.letter()}"
)
orbit = [point(entry.image) for entry in p4gm.orbit(x, tolerance=1e-3)]
print(f"  orbit {'; '.join(orbit)}")
