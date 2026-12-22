"""The point group of a group with translations as the map (W, w) ↦ W: the linear part of each
operation, and the operations of the group that each operation of the point group comes from."""

from symcrys.plane_groups import PlaneGroup

p4gm = PlaneGroup("p4gm").standard_setting()
point_group_map = p4gm.point_group_map()
print(f"{p4gm} onto {p4gm.point_group()}:")
for op, k in zip(p4gm.operations(), point_group_map.correspondence(), strict=True):
    print(f"  {op} -> {point_group_map.operations()[k]}")
c2mm = PlaneGroup("c2mm").standard_setting()
point_group_map = c2mm.point_group_map()
print(f"{c2mm} onto {c2mm.point_group()}:")
for k, w in enumerate(point_group_map.operations()):
    coset = [str(c2mm.operations()[g]) for g in point_group_map.coset(k)]
    print(f"  {w} <- {'; '.join(coset)}")
