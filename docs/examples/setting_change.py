"""The change of coordinates from the standard setting to a setting: its basis vectors in the
basis of the standard setting, its origin, and the operations it carries over."""

from symcrys.crystal_classes import CrystalClass

d3 = CrystalClass("32")
for setting in d3.settings()[1:]:
    change = setting.change_from_standard()
    linear = change.linear_part()
    print(f"{setting}:")
    for name, j in [("a'", 0), ("b'", 1), ("c'", 2)]:
        print(f"  {name} = {' '.join(str(x) for x in linear[:, j])}")
    print(f"  origin {' '.join(str(x) for x in change.origin_shift())}")
    standard = d3.standard_setting().operations()
    carried = [op.transformed(change) for op in standard]
    found = sum(1 for op in carried if op in setting.operations())
    print(f"  {found} of {len(standard)} operations of the standard setting carried over")
