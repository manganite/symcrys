"""The general position of P4₂/mnm typed in from the printed tables, as a group: whether the list is
complete, and its point group; and the same list with one coordinate of (3) mistyped."""

from symcrys import AffineGroup, SymOp

general_position = """
    x,y,z                  -x,-y,z                -y+1/2,x+1/2,z+1/2    y+1/2,-x+1/2,z+1/2
    -x+1/2,y+1/2,-z+1/2    x+1/2,-y+1/2,-z+1/2    y,x,-z                -y,-x,-z
    -x,-y,-z               x,y,-z                 y+1/2,-x+1/2,-z+1/2   -y+1/2,x+1/2,-z+1/2
    x+1/2,-y+1/2,z+1/2     -x+1/2,y+1/2,z+1/2     -y,-x,z               y,x,z
"""
mistyped = general_position.replace("-y+1/2,x+1/2,z+1/2", "-y+1/2,x,z+1/2")
for name, text in [("as printed", general_position), ("mistyped", mistyped)]:
    operations = [SymOp.parse(triplet, affine=True) for triplet in text.split()]
    group = AffineGroup(operations)
    complete = "complete" if group.is_complete() else "not complete"
    print(f"{name}: {len(group.operations())} operations, {complete}")
    print(f"  {len(group.reduced_operations())} operations modulo the lattice")
    point_group = group.point_group()
    print(f"  point group {point_group.key()}, setting {point_group.setting()}")
