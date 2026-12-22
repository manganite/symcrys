"""The operations of P3₁21 (ITA 2006 p. 511) as another program writes them: integer matrices with
translations in floating point, and triplets with rounded decimals. Each list is the whole group."""

from symcrys import AffineGroup, NotWrittenTranslationError, SymOp

THIRD, TWO_THIRDS = 0.3333333333333333, 0.6666666666666666
matrices = [
    ([[1, 0, 0], [0, 1, 0], [0, 0, 1]], [0.0, 0.0, 0.0]),
    ([[0, -1, 0], [1, -1, 0], [0, 0, 1]], [0.0, 0.0, THIRD]),
    ([[-1, 1, 0], [-1, 0, 0], [0, 0, 1]], [0.0, 0.0, TWO_THIRDS]),
    ([[0, 1, 0], [1, 0, 0], [0, 0, -1]], [0.0, 0.0, 0.0]),
    ([[1, -1, 0], [0, -1, 0], [0, 0, -1]], [0.0, 0.0, TWO_THIRDS]),
    ([[-1, 0, 0], [-1, 1, 0], [0, 0, -1]], [0.0, 0.0, THIRD]),
]
triplets = "x,y,z -y,x-y,z+0.333 -x+y,-x,z+0.667 y,x,-z x-y,-y,-z+0.667 -x,-x+y,-z+0.333"
for name, operations in [
    ("matrices", [SymOp.read(linear, translation) for linear, translation in matrices]),
    ("triplets", [SymOp.parse(triplet, affine=True) for triplet in triplets.split()]),
]:
    group = AffineGroup(operations)
    complete = "complete" if group.is_complete() else "not complete"
    print(f"{name}: {'; '.join(str(op) for op in group.reduced_operations())}")
    point_group = group.point_group()
    print(f"  {complete}, point group {point_group.key()}, setting {point_group.setting()}")

for z in [0.33, 0.337]:
    try:
        SymOp.read(matrices[1][0], [0.0, 0.0, z])
    except NotWrittenTranslationError as error:
        print(f"{error.value} is refused")
    else:
        raise AssertionError("the decimal stands for no fraction")
