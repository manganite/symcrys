"""A symmetry operation read from its text, its linear part W and its translation part w, and the
same operation made from the two."""

from symcrys import SymOp

# The screw rotation 3₁ about c, with hexagonal axes.
screw = SymOp.parse("-y,x-y,z+1/3", affine=True)
print(screw)
linear = screw.linear_part()
for i in range(3):
    print(f"  W: {' '.join(str(x) for x in linear[i, :])}")
print(f"  w: {' '.join(str(x) for x in screw.translation_part())}")
made = SymOp(linear, screw.translation_part())
assert made == screw
print(f"made from W and w: {made}")
print(f"the identity: {SymOp.identity(3, affine=True)}")
