"""The spellings of a symbol that a key is read from, and a symbol of no group of the family."""

from symcrys import ParseError
from symcrys.crystal_classes import CrystalClass

# The short and the full symbol, the printed cubic spelling, the overbar as a minus sign, as a
# combining overline and in LaTeX, and the Schoenflies symbol.
for text in ["m-3m", "4/m -3 2/m", "m3m", "m−3m", "m3̅m", "m\\bar{3}m", "Oh"]:
    print(f"{text} reads as {CrystalClass(text)}")
try:
    CrystalClass("5m")
except ParseError as error:
    print(f"refused: {error.input}")
else:
    raise AssertionError("5m is refused as a text of no crystal class")
