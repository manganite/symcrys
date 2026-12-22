"""The site symmetry of exact points under a plane group: each operation that fixes the point with
the lattice translation that makes it fix it, the multiplicity, the point group of the site and
the Wyckoff position."""

from fractions import Fraction

from symcrys.plane_groups import PlaneGroup

p4gm = PlaneGroup("p4gm").standard_setting()
for x in [
    [Fraction(0), Fraction(0)],
    [Fraction(1, 2), Fraction(0)],
    [Fraction(1, 4), Fraction(3, 4)],
]:
    site = p4gm.site_symmetry(x)
    position = p4gm.wyckoff_position(x)
    print(
        f"{','.join(str(c) for c in site.site)}: multiplicity {site.multiplicity}, "
        f"point group {site.point_group().key()}, position {position.letter()}"
    )
    for k, t, fixing in zip(site.operations, site.translations, site.group, strict=True):
        print(f"  {p4gm.operations()[k]} with ({t[0]},{t[1]}): {fixing}")
