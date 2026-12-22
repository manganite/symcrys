"""Operations from decimals: a threefold screw rotation from a text and from a matrix with a
translation in floating point, and a translation that no decimal gives."""

from symcrys import NotWrittenTranslationError, SymOp

print(SymOp.parse("-y,x-y,z+0.333", affine=True))
linear = [[0, -1, 0], [1, -1, 0], [0, 0, 1]]
print(SymOp.read(linear, [0.0, 0.0, 0.3333333333333333]))
try:
    SymOp.read(linear, [0.0, 0.0, 0.1])
except NotWrittenTranslationError as error:
    print(f"component {error.component}: {error.value} is refused")
print(SymOp.parse("-y,x-y,z+1/10", affine=True))
