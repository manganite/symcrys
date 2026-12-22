"""The magnetic point group of the magnetic space group P_2bmma' of ITA, given by its operations,
with the translation that is combined with time reversal and, wrongly, without it; and the
properties that each of the two groups allows."""

from symcrys import CartesianGroup, CartesianOp, SymOp

first_set = [
    "x,y,z [u,v,w]",
    "-x+1/2,-y,z [-u,-v,w]",
    "-x,y,-z [u,-v,w]",
    "x+1/2,-y,-z [-u,v,w]",
    "-x,-y,-z [-u,-v,-w]",
    "x+1/2,y,-z [u,v,-w]",
    "x,-y,z [-u,v,-w]",
    "-x+1/2,y,z [u,-v,-w]",
]
cases = {
    "without the anti-translation": first_set,
    "with the anti-translation": [*first_set, "x,y+1,z [-u,-v,-w]"],
}
for name, texts in cases.items():
    # The point group of the linear parts, each with its time reversal. The axes of the group are
    # orthogonal, so that its integer matrices are Cartesian ones.
    operations = [SymOp.parse(text, affine=True, magnetic=True) for text in texts]
    linear = [CartesianOp(op.linear_part(), time_reversal=op.time_reversal()) for op in operations]
    identified = CartesianGroup(linear).point_group()
    assert identified is not None, "the point group is one of the catalogue"
    group = identified.key()
    names = ", ".join(str(p) for p in group.allowed_properties()) or "none"
    print(f"{name}: {group}, {names}")
