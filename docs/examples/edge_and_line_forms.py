"""The edge forms of the plane point group 3m in its two settings, and the forms of the point
groups of the line, whose faces are points."""

from symcrys.line_point_groups import LinePointGroup
from symcrys.plane_point_groups import PlanePointGroup

for setting in PlanePointGroup("3m").settings():
    for form in setting.crystal_forms():
        kind = "basic" if form.is_basic() else "limiting"
        print(
            f"{setting}: {form.multiplicity()}{form.letter()} {form.face_symmetry_symbol()}: "
            f"{form.form_type()} {form.miller_indices()} ({kind})"
        )
for group in LinePointGroup:
    for line_form in group.standard_setting().crystal_forms():
        print(
            f"{group}: {line_form.multiplicity()}{line_form.letter()} "
            f"{line_form.face_symmetry_symbol()}: {line_form.form_type()} "
            f"{line_form.miller_indices()}"
        )
