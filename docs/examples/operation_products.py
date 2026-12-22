"""Products of operations, the right one applied first, and the inverse of an operation: the
operations (3) and (5) of the space group P4₂/mnm."""

from symcrys import SymOp

four = SymOp.parse("-y+1/2,x+1/2,z+1/2", affine=True)
two = SymOp.parse("-x+1/2,y+1/2,-z+1/2", affine=True)
print(f"(3) {four}")
print(f"(5) {two}")
print(f"(3)(5): {four.compose(two)}")
print(f"(5)(3): {two.compose(four)}")
print(f"(3)(3): {four.compose(four)}")
inverse = four.inverse()
print(f"the inverse of (3): {inverse}")
print(f"(3) and its inverse: {four.compose(inverse)}")
