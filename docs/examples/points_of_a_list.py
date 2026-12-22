"""Points under the space group P4₂/mnm, given by its generators: the site symmetry of points of
its positions 2a, 4d and 4f (ITA 2006 p. 469), with the multiplicity and the point group, and
their orbits."""

from fractions import Fraction

from symcrys import AffineGroup, FractionArray, SymOp


def point(x: FractionArray) -> str:
    """The coordinates of a point, separated by commas."""
    return ",".join(str(c) for c in x)


triplets = ["-x,-y,z", "-y+1/2,x+1/2,z+1/2", "-x+1/2,y+1/2,-z+1/2", "-x,-y,-z"]
group = AffineGroup([SymOp.parse(triplet, affine=True) for triplet in triplets])
for x in [
    [Fraction(0), Fraction(0), Fraction(0)],
    [Fraction(0), Fraction(1, 2), Fraction(1, 4)],
    [Fraction(3, 10), Fraction(3, 10), Fraction(0)],
]:
    site = group.site_symmetry(x)
    print(
        f"{point(site.site)}: multiplicity {site.multiplicity}, "
        f"point group {site.point_group().key()}"
    )
    print(f"  fixed by {'; '.join(str(op) for op in site.group)}")
    print(f"  orbit {'; '.join(point(entry.image) for entry in group.orbit(x))}")
