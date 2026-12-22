"""Exact numbers: the image of a point of fractions, in lowest terms, and an image whose fraction
does not fit, which is refused and not rounded."""

from fractions import Fraction

import symcrys
from symcrys import SymOp

glide = SymOp.parse("-x+1/2,y+1/2", affine=True)
image = glide.point([Fraction(1, 3), Fraction(2, 14)])
print(f"{glide} maps 1/3,2/14 to {','.join(str(x) for x in image)}")
print(f"numerator {image[1].numerator}, denominator {image[1].denominator}")
# The denominators 2⁴⁰ and 2⁴⁰ − 1 have no common factor: that of the sum is their product.
shift = SymOp.parse("x+1/1099511627776", affine=True)
try:
    shift.point([Fraction(1, 1099511627775)])
except symcrys.OverflowError:
    print("denominators 2^40 and 2^40-1: the sum does not fit")
else:
    raise AssertionError("the denominator of the sum is about 2^80")
