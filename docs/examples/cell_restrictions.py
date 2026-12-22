"""The restrictions on the parameters of the cell in each setting of the holohedries, of space and
of the plane, by the crystal system and the axes of the setting: the parameters to be determined,
the equal ones, the fixed angles and the angles taken non-acute."""

from symcrys.lattices import CellRestrictions, LatticeSystem, PlaneLatticeSystem


def described(restrictions: CellRestrictions) -> str:
    """The restrictions in one line."""
    parts = [", ".join(str(p) for p in restrictions.parameters)]
    parts += [" = ".join(str(p) for p in equal) for equal in restrictions.equal_parameters]
    parts += [f"{angle} = {degrees:.1f}°" for angle, degrees in restrictions.fixed_angles]
    parts += [f"{angle} ≥ 90.0°" for angle in restrictions.non_acute_angles]
    return "; ".join(parts)


for system in LatticeSystem:
    holohedry = system.holohedry()
    for setting in holohedry.settings():
        axes, unique = setting.axes(), setting.unique_axis()
        frame = ""
        if axes is not None:
            frame = f", {axes}"
        elif unique is not None:
            frame = f", unique axis {unique}"
        restrictions = described(setting.cell_restrictions())
        print(f"{setting} ({holohedry.crystal_system()}{frame}): {restrictions}")
for plane in PlaneLatticeSystem:
    plane_holohedry = plane.holohedry()
    for plane_setting in plane_holohedry.settings():
        restrictions = described(plane_setting.cell_restrictions())
        print(f"plane, {plane_setting} ({plane_holohedry.crystal_system()}): {restrictions}")
