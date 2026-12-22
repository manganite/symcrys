"""The keys of a family in their order, and what the operations of a group decide."""

from symcrys.crystal_classes import CrystalClass

classes = list(CrystalClass)
print(f"{len(classes)} crystal classes: {' '.join(str(c) for c in classes)}")
print(f"centrosymmetric: {' '.join(str(c) for c in classes if c.is_centrosymmetric())}")
print(f"polar: {' '.join(str(c) for c in classes if c.is_polar())}")
print(f"enantiomorphic: {' '.join(str(c) for c in classes if c.is_enantiomorphic())}")
c3v = CrystalClass("3m")
print(f"{c3v}: Schoenflies {c3v.schoenflies_symbol()}, Laue class {c3v.laue_class()}")
