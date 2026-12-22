"""The form of the piezoelectric tensor under 321: its independent components, each with the
components it fixes and their coefficients, and the number of its relations."""

from itertools import product

from symcrys import TensorProperty
from symcrys.crystal_classes import CrystalClass

# The letters of the indices of each component of rank 3, in the order of a row of the form.
letters = ["".join(indices) for indices in product("xyz", repeat=3)]
setting = CrystalClass("32").standard_setting()
form = setting.tensor_form(TensorProperty.Piezoelectric.spec())
print(f"{setting}: {len(form.basis())} independent components")
for k, indices in enumerate(form.parameters()):
    name = "".join("xyz"[i] for i in indices)
    row = [float(form.basis()[k, component]) for component in range(27)]
    terms = [f"{letters[c]} {row[c]:.0f}" for c in range(27) if row[c] != 0]
    print(f"  {name}: {', '.join(terms)}")
print(f"{len(form.relations())} relations")
