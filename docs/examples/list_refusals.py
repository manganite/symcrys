"""What is refused of a list of operations: a shear, whose powers never end, as a group; and c2mm in
a primitive basis, whose point group is found, as a plane group."""

from symcrys import AffineGroup, ConventionalDefect, NotConventionalError, OrderExceededError, SymOp

try:
    AffineGroup([SymOp.parse("x+y,y", affine=True)])
except OrderExceededError as error:
    print(f"x+y,y: more than {error.bound} operations")
else:
    raise AssertionError("a shear generates an infinite group")

primitive = AffineGroup([SymOp.parse(triplet, affine=True) for triplet in ["-x,-y", "y,x"]])
print(f"-x,-y and y,x: point group {primitive.point_group().key()}")
try:
    primitive.space_group()
except NotConventionalError as error:
    if error.conventional_defect != ConventionalDefect.LinearParts():
        raise
    print("  no plane group: its basis is not that of a conventional cell")
else:
    raise AssertionError("no change of the crate reaches a primitive basis of c2mm")
