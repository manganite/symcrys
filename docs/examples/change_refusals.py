"""What is refused: a P whose columns are no basis, a cell whose lattice an operation does not
keep, and an origin shift of a point operation."""

from symcrys import (
    CoordinateChange,
    InvalidInputError,
    NotChangeOfBasisError,
    SingularError,
    SymOp,
)

try:
    CoordinateChange.parse("a,b,a+b")
except SingularError:
    print("a,b,a+b: linearly dependent")
else:
    raise AssertionError("a, b and a+b are no basis")
doubled = CoordinateChange.parse("2a,b,c")
four = SymOp.parse("-y,x,z", affine=True)
try:
    four.transformed(doubled)
except InvalidInputError:
    print(f"{four}: no operation of the lattice 2a,b,c")
else:
    raise AssertionError("a fourfold rotation carries b onto -a")
shift = CoordinateChange.parse("a,b,c;1/2,0,0")
two = SymOp.parse("-x,-y,z")
try:
    two.transformed(shift)
except NotChangeOfBasisError:
    print(f"{two}: a point operation keeps 0,0,0")
else:
    raise AssertionError("a point operation keeps its origin")
affine = SymOp.parse("-x,-y,z", affine=True)
print(f"{affine} with a translation part: {affine.transformed(shift)}")
