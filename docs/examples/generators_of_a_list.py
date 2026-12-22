"""Two space groups closed from the generators that ITA 2006 selects: P4₂/mnm (p. 469) and, with
its centring translation, Ia-3d (p. 717)."""

from symcrys import AffineGroup, SymOp


def closed(triplets: list[str]) -> AffineGroup:
    """The group that the operations of the triplets generate."""
    return AffineGroup([SymOp.parse(triplet, affine=True) for triplet in triplets])


p42_mnm = closed(["-x,-y,z", "-y+1/2,x+1/2,z+1/2", "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"])
elements = p42_mnm.reduced_operations()
print(f"P4₂/mnm: {len(p42_mnm.operations())} generators, {len(elements)} operations")
for op in elements:
    print(f"  {op}")
ia3d = closed(
    [
        "x+1/2,y+1/2,z+1/2",
        "-x+1/2,-y,z+1/2",
        "-x,y+1/2,-z+1/2",
        "z,x,y",
        "y+3/4,x+1/4,-z+1/4",
        "-x,-y,-z",
    ]
)
elements = ia3d.reduced_operations()
print(f"Ia-3d: {len(ia3d.operations())} generators, {len(elements)} operations")
point_group_map = ia3d.point_group_map()
print(f"  point group {ia3d.point_group().key()}, {len(point_group_map.operations())} operations")
inversion = SymOp.parse("-x,-y,-z")
k = point_group_map.operations().index(inversion)
coset = [str(elements[g]) for g in point_group_map.coset(k)]
print(f"  {inversion} <- {'; '.join(coset)}")
