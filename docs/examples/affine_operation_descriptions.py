"""What operations with a translation part are: the kind, the Seitz symbol of the linear part, the
location of the symmetry element, and the screw or glide vector or the inversion point. The
operations are seven of the space group P4₂/mnm and a translation."""

from symcrys import SymOp

for text in [
    "-x,-y,z",
    "-y+1/2,x+1/2,z+1/2",
    "-x+1/2,y+1/2,-z+1/2",
    "-x,-y,-z",
    "y+1/2,-x+1/2,-z+1/2",
    "x+1/2,-y+1/2,z+1/2",
    "y,x,z",
    "x+1,y,z",
]:
    op = SymOp.parse(text, affine=True)
    d = op.describe()
    print(f"{op}: {d.kind}, linear part {d.linear}")
    if d.location is not None:
        print(f"  at {d.location}")
    if d.intrinsic_translation is not None:
        print(f"  screw or glide vector {','.join(str(x) for x in d.intrinsic_translation)}")
    if d.inversion_point is not None:
        print(f"  inversion point {','.join(str(x) for x in d.inversion_point)}")
    if d.translation is not None:
        print(f"  translation vector {','.join(str(x) for x in d.translation)}")
