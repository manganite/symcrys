"""Operations as another program writes them, integer matrices with translations in decimals: the
operations (2) and (4) of P3₁21 (ITA 2006 p. 511), read as fractions, and the group they generate."""

from symcrys import AffineGroup, CoordinateChange, SymOp

identity = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
operations = []
for linear, translation in [
    ([[0, -1, 0], [1, -1, 0], [0, 0, 1]], [0.0, 0.0, 0.3333333333]),
    ([[0, 1, 0], [1, 0, 0], [0, 0, -1]], [0.0, 0.0, 0.0]),
]:
    # A shift of the origin is read as fractions, and any other number refused.
    fractions = CoordinateChange.read(identity, translation).origin_shift()
    operations.append(SymOp(linear, fractions))
group = AffineGroup(operations)
print(f"read: {'; '.join(str(op) for op in operations)}")
print(f"generated: {'; '.join(str(op) for op in group.reduced_operations())}")
print(f"point group {group.point_group().key()}")
