"""The operations of the crystal class -42m, each with its Seitz symbol, and its kind, the n of the
symbol, its sense and its axis or normal."""

from symcrys import OperationKind
from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("-42m").standard_setting()
for op, d in zip(setting.operations(), setting.describe_operations()):
    parts = [f"{d.kind}, n = {d.n}"]
    if d.sense is not None:
        parts.append(f"{d.sense} sense")
    if d.axis is not None:
        name = "normal" if d.kind is OperationKind.Reflection else "axis"
        parts.append(f"{name} {d.axis}")
    print(f"{op}: {d}: {', '.join(parts)}")
