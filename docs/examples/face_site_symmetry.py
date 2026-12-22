"""The site symmetry of faces of 321: the operations that map each onto itself, its multiplicity,
and the point group they form, identified with the basis of its standard setting."""

from symcrys import Hkil
from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("32").standard_setting()
for text in ["(0001)", "(11-20)", "(10-10)"]:
    site = setting.site_symmetry(Hkil(text).to_hkl())
    general = ", general" if site.is_general else ""
    group = " ".join(str(op) for op in site.group)
    print(f"{text}: {group}; multiplicity {site.multiplicity}{general}")
    point_group = site.point_group()
    standard = point_group.setting()
    named = "no setting" if standard is None else f"setting {standard}"
    basis = point_group.change_from_standard().inverse_linear_part()
    a, b, c = (" ".join(str(x) for x in basis[:, j]) for j in range(3))
    print(f"  point group {point_group.key()}, {named}; a = {a}, b = {b}, c = {c}")
