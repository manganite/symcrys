"""Operations of a magnetic space group read from the text that ITA prints, with and without time
reversal, a product of two of them, and a text that does not state the time reversal."""

from symcrys import ParseError, SymOp

screw = SymOp.parse("x+1/2,-y,-z [-u,v,w]", affine=True, magnetic=True)
rotation = SymOp.parse("-x,y,-z [u,-v,w]", affine=True, magnetic=True)
mirror = SymOp.parse("x,-y,z [-u,v,-w]", affine=True, magnetic=True)
for operation in [screw, rotation, mirror]:
    reversal = "with" if operation.has_time_reversal() else "without"
    print(f"{operation}: {reversal} time reversal")
print(f"product: {rotation.compose(mirror)}")
try:
    SymOp.parse("-x,y,-z", affine=True, magnetic=True)
except ParseError as error:
    print(f"not read: {error.input}; expected {error.expected}")
else:
    raise AssertionError("-x,y,-z does not state its time reversal")
