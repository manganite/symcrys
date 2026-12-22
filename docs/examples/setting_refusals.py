"""What selects no setting: a number the group does not have, a choice that does not apply to it,
and a symbol of none of its settings."""

from symcrys import InvalidInputError, ParseError, UnknownSettingError
from symcrys.crystal_classes import CrystalClass
from symcrys.lattices import AxialSystem

try:
    CrystalClass("2/m").setting(4)
except UnknownSettingError as error:
    print(f"no setting {error.number}: the group has {error.count}")
else:
    raise AssertionError("2/m has no setting 4")
try:
    CrystalClass("m-3m").setting_with(axes=AxialSystem.Hexagonal)
except InvalidInputError as error:
    print(f"refused: {error.reason}")
else:
    raise AssertionError("m-3m has no choice of axes")
try:
    CrystalClass("32").setting_with(symbol="3m1")
except ParseError as error:
    print(f"no setting {error.input}: {error.expected}")
else:
    raise AssertionError("3m1 names no setting of 32")
