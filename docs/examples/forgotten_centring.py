"""The general position of c2mm (ITA 2016 p. 184) typed in as it is printed, without its centring
translation, and with it: both lists make a group, but the first one is p2mm."""

from symcrys import AffineGroup, SymOp

printed = ["x,y", "-x,-y", "-x,y", "x,-y"]
for name, triplets in [("without", printed), ("with", [*printed, "x+1/2,y+1/2"])]:
    group = AffineGroup([SymOp.parse(triplet, affine=True) for triplet in triplets])
    complete = "complete" if group.is_complete() else "not complete"
    print(f"{name} the centring translation: {len(triplets)} operations, {complete}")
    print(f"  {len(group.reduced_operations())} operations of {group.space_group().key()}")
