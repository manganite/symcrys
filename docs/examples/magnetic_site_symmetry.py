"""The site symmetry of directions under -3'm' and under the grey group -3m1': the number of
operations that keep each direction, with and without time reversal, and the group they form."""

from symcrys import Uvw
from symcrys.magnetic_point_groups import MagneticPointGroup

for symbol in ["-3'm'", "-3m1'"]:
    group = MagneticPointGroup(symbol)
    print(group)
    setting = group.standard_setting()
    for direction in ["[001]", "[100]", "[120]"]:
        site = setting.site_symmetry(Uvw(direction, dimension=3))
        reversing = sum(op.has_time_reversal() for op in site.group)
        print(
            f"  {direction}: site symmetry {site.point_group().key()}, "
            f"multiplicity {site.multiplicity}; "
            f"{len(site.group)} operations, {reversing} with time reversal"
        )
