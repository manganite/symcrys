"""A lattice direction of a group with translations, a question of its point group: the
operations of the point group that keep the direction, the operations of the group they come
from, and the orbit of the direction."""

from symcrys import Uvw
from symcrys.plane_groups import PlaneGroup

p4gm = PlaneGroup("p4gm").standard_setting()
point_group_map = p4gm.point_group_map()
site = point_group_map.site_symmetry(Uvw(1, 1))
for k in site.operations:
    coset = [str(p4gm.operations()[g]) for g in point_group_map.coset(k)]
    print(f"[11] kept by {point_group_map.operations()[k]} <- {'; '.join(coset)}")
orbit = [str(entry.image) for entry in point_group_map.orbit(Uvw(1, 1))]
print(f"orbit of [11]: {' '.join(orbit)}")
