"""The orbits of two faces of 321, each face of an orbit with the operations that map the given
face onto it: a face of the general position and one of the twofold axes."""

from symcrys import Hkil
from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("32").standard_setting()
for text in ["(10-11)", "(11-20)"]:
    orbit = setting.orbit(Hkil(text).to_hkl())
    print(f"{text}: {len(orbit)} faces")
    for entry in orbit:
        operations = " ".join(str(setting.operations()[k]) for k in entry.operations)
        print(f"  {entry.image.to_hkil()} by {operations}")
