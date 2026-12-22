"""The text of an operation: read as print writes it, with overbars and spaces, or with its terms
in another order, and written in one form; a translation is refused in a point operation."""

from symcrys import ParseError, SymOp

for text in ["x̄+1/2, ȳ, z+1/2", "1/2-x,-y,1/2+z"]:
    screw = SymOp.parse(text, affine=True)
    print(f"{text} is {screw}")
three = SymOp.parse("z, x̄, ȳ")
print(f"z, x̄, ȳ is {three}")
reflection = SymOp.parse("y,x")
print(f"in the plane: {reflection}")
try:
    SymOp.parse("-x,-y,z+1/2")
except ParseError as error:
    print(f"{error.input}: no point operation")
else:
    raise AssertionError("a point operation has no translation")
