"""The class -3m on hexagonal and on rhombohedral axes: the restrictions on the parameters of the
cell of each setting and the symmetry directions along which its symbol reads."""

from symcrys.crystal_classes import CrystalClass

for number in (1, 3):
    setting = CrystalClass("-3m").setting(number)
    restrictions = setting.cell_restrictions()
    axes = setting.axes()
    assert axes is not None, "a setting of -3m has axes"
    print(f"{setting.full_symbol()}, {axes}:")
    print(f"  parameters {', '.join(str(p) for p in restrictions.parameters)}")
    for equal in restrictions.equal_parameters:
        print(f"  {' = '.join(str(p) for p in equal)}")
    for angle, degrees in restrictions.fixed_angles:
        print(f"  {angle} = {degrees:.1f}°")
    for position in setting.symbol_positions():
        directions = ", ".join(str(d.direction()) for d in position.directions)
        assert position.symbol is not None, "each position of -3m has an entry"
        print(f"  position {position.position}, {position.symbol}: {directions}")
