"""The crystal forms of 321 by Wyckoff position: multiplicity and letter, oriented face symmetry,
type and the Miller indices of the first face, the basic form of each position first."""

from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("32").standard_setting()
for form in setting.crystal_forms():
    kind = "basic" if form.is_basic() else "limiting"
    print(
        f"{form.multiplicity()}{form.letter()} {form.face_symmetry_symbol()}: "
        f"{form.form_type()} {form.miller_indices()} ({kind})"
    )
