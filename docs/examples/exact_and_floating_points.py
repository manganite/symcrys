"""The Wyckoff position of a point given in fractions, which decide it exactly, and in
floating-point numbers, which are compared within a tolerance: under the plane group p3, whose
position b is the point 1/3,2/3."""

from fractions import Fraction

from symcrys.plane_groups import PlaneGroup

p3 = PlaneGroup("p3").standard_setting()
for exact in [[Fraction(1, 3), Fraction(2, 3)], [Fraction(333, 1000), Fraction(667, 1000)]]:
    position = p3.wyckoff_position(exact)
    print(f"{','.join(str(x) for x in exact)}: position {position.letter()}")
for floating in [[0.333333, 0.666667], [0.333, 0.667]]:
    position = p3.wyckoff_position(floating)
    site = p3.site_symmetry(floating).site
    print(f"{','.join(f'{x:.6f}' for x in floating)}: position {position.letter()}")
    print(f"  taken as {','.join(f'{x:.10f}' for x in site)}")
