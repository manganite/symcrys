"""The point groups of the frieze groups: each a setting of a plane point group, the one whose
operations are the linear parts of the frieze group."""

from symcrys.frieze_groups import FriezeGroup

for group in FriezeGroup:
    point_group = group.standard_setting().point_group()
    operations = " ".join(str(op) for op in point_group.operations())
    print(
        f"{group}: {point_group.key()}, setting {point_group.number()} ({point_group}): "
        f"{operations}"
    )
