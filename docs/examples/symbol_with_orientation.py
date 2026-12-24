"""The symbol 31m read as a crystal class, which has no orientation, and as a setting, which has:
the setting each gives, and the independent components of the piezoelectric tensor in it."""

from symcrys import Setting, TensorProperty
from symcrys.crystal_classes import CrystalClass


def components(setting: Setting[CrystalClass]) -> str:
    """The independent components of the piezoelectric tensor by the letters of their indices."""
    form = setting.tensor_form(TensorProperty.Piezoelectric.spec())
    return " ".join("".join("xyz"[i] for i in indices) for indices in form.parameters())


crystal_class = CrystalClass("31m")
standard = crystal_class.standard_setting()
print(f"as a class: {crystal_class}, standard setting {standard}")
print(f"  {components(standard)}")
setting = Setting(CrystalClass, "31m")
print(f"as a setting: {setting}")
print(f"  {components(setting)}")
