"""The types of the crystal forms of 321: their names, their number of faces and their
eigensymmetry, the symmetry of a form as a polyhedron of its own."""

from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("32").standard_setting()
for form in setting.crystal_forms():
    form_type = form.form_type()
    print(
        f"{form_type}: {' or '.join(form_type.names())}, {form_type.faces()} faces, "
        f"eigensymmetry {form_type.eigensymmetry()}"
    )
