"""The images of a point, of a direction and of a face under the screw rotation 3₁ about c, with
hexagonal axes."""

from fractions import Fraction

from symcrys import Hkl, SymOp, Uvw

screw = SymOp.parse("-y,x-y,z+1/3", affine=True)
image = screw.point([Fraction(1, 2), Fraction(0), Fraction(0)])
print(f"point 1/2,0,0 to {','.join(str(x) for x in image)}")
direction = Uvw(1, 0, 0)
print(f"direction {direction} to {screw.direction(direction)}")
face = Hkl(1, 0, 0)
print(f"face {face} to {screw.face(face)}")
