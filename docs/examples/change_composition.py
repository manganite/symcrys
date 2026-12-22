"""A change of coordinates composed of three steps, and its inverse: from the cubic cell of
germanium telluride at high temperature to the hexagonal axes of its ferroelectric phase."""

from symcrys import CoordinateChange

# The origin shift, given in the cubic axes.
shift = CoordinateChange.parse("a,b,c;-1/4,-1/4,-1/4")
# The primitive cell of the F-centred cell.
primitive = CoordinateChange.parse("1/2(b+c),1/2(a+c),1/2(a+b)")
# The triple hexagonal cell R₁ of the primitive rhombohedral cell.
hexagonal = CoordinateChange.parse("a-b,b-c,a+b+c")
change = shift.then(primitive).then(hexagonal)
print(f"cubic to hexagonal: {change}")
inverse = change.inverse()
print(f"hexagonal to cubic: {inverse}")
print(f"one, then the other: {change.then(inverse)}")
