"""The restrictions on the parameters of the cell in each setting of the holohedries, of space
and of the plane: the parameters to be determined, the equal ones, the fixed angles and the
angles taken non-acute."""

from symcrys.lattices import CellRestrictions, LatticeSystem, PlaneLatticeSystem


def described(restrictions: CellRestrictions) -> str:
    """The restrictions in one line."""
    parts = [", ".join(str(p) for p in restrictions.parameters)]
    parts += [" = ".join(str(p) for p in equal) for equal in restrictions.equal_parameters]
    parts += [f"{angle} = {degrees:.1f}°" for angle, degrees in restrictions.fixed_angles]
    parts += [f"{angle} ≥ 90.0°" for angle in restrictions.non_acute_angles]
    return "; ".join(parts)


for system in LatticeSystem:
    print(f"{system}, holohedry {system.holohedry()}:")
    for setting in system.holohedry().settings():
        print(f"  {setting}: {described(setting.cell_restrictions())}")
for plane in PlaneLatticeSystem:
    print(f"plane, {plane}, holohedry {plane.holohedry()}:")
    for plane_setting in plane.holohedry().settings():
        print(f"  {plane_setting}: {described(plane_setting.cell_restrictions())}")
