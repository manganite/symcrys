"""The form of the linear magnetoelectric tensor under each magnetic group of the class -3m: each
independent component with the components it fixes and their coefficients."""

from itertools import product

from symcrys import MagneticTensorProperty
from symcrys.magnetic_point_groups import MagneticPointGroup

letters = ["".join(indices) for indices in product("xyz", repeat=2)]
spec = MagneticTensorProperty.Magnetoelectric.spec()
for symbol in ["-3m1'", "-3m", "-3m'", "-3'm'", "-3'm"]:
    group = MagneticPointGroup(symbol)
    form = group.standard_setting().tensor_form(spec)
    if not form.parameters():
        print(f"{group}: the tensor vanishes")
        continue
    print(group)
    for k, indices in enumerate(form.parameters()):
        name = "".join("xyz"[i] for i in indices)
        row = [float(form.basis()[k, component]) for component in range(9)]
        terms = [f"{letters[c]} {row[c]:.0f}" for c in range(9) if row[c] != 0]
        print(f"  {name}: {', '.join(terms)}")
