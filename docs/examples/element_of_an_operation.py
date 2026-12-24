"""The symmetry element of the plane group cm to which an operation of it belongs: of the elements
through a point of the operation's location the one with the same normal."""

from symcrys import SymOp
from symcrys.plane_groups import PlaneGroup

cm = PlaneGroup("cm").standard_setting()
for text in ["-x,y+1", "-x+1/2,y+1/2", "-x+1/2,y+3/2"]:
    op = SymOp.parse(text, affine=True)
    d = op.describe()
    print(f"{op}: by itself a {d.kind}")
    if d.intrinsic_translation is not None:
        print(f"  with the vector {','.join(str(x) for x in d.intrinsic_translation)}")
    if d.location is not None:
        point = d.location.constant
        for e in cm.symmetry_elements_in(point, point):
            if e.axis == d.linear.axis:
                print(f"  belongs to the {e.kind} at {e.location}")
