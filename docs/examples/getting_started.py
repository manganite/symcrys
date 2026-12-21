"""A crystal class read from its symbol, its order, and a site symmetry in its standard setting."""

from symcrys import Uvw
from symcrys.crystal_classes import CrystalClass

crystal_class = CrystalClass("m-3m")
print(f"{crystal_class}: order {crystal_class.order()}")
setting = crystal_class.standard_setting()
site = setting.site_symmetry(Uvw(1, 1, 0))
print(f"multiplicity of [110]: {site.multiplicity}")
