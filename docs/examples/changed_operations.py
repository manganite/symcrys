"""Operations in another coordinate system: two of P12₁/c1 become those of P112₁/a, with c as the
unique axis, and two of I4₁/amd in origin choice 1 become those in origin choice 2."""

from symcrys import CoordinateChange, SymOp

axes = CoordinateChange.parse("c,a,b")
print(f"P12₁/c1 to P112₁/a, {axes}:")
for text in ["-x,y+1/2,-z+1/2", "x,-y+1/2,z+1/2"]:
    op = SymOp.parse(text, affine=True)
    print(f"  {op} becomes {op.transformed(axes)}")
origin = CoordinateChange.parse("a,b,c;0,-1/4,1/8")
print(f"I4₁/amd, origin choice 1 to 2, {origin}:")
for text in ["-y,x+1/2,z+1/4", "-x,-y+1/2,-z+1/4"]:
    op = SymOp.parse(text, affine=True)
    print(f"  {op} becomes {op.transformed(origin)}")
