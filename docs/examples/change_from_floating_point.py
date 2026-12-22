"""A change of coordinates read from floating-point numbers, exact once it is read, and a matrix
whose entries are no fractions of such a change."""

from symcrys import CoordinateChange, NotRationalError

# The primitive rhombohedral cell of a triple hexagonal cell, to six decimals,
# and an origin shift of 1/3 along c, to nine.
linear = [
    [0.666667, -0.333333, -0.333333],
    [0.333333, 0.333333, -0.666667],
    [0.333333, 0.333333, 0.333333],
]
print(CoordinateChange.read(linear, [0.0, 0.0, 0.333333333]))
# A rotation by 60° in Cartesian coordinates, with sin 60° as an entry.
rotation = [[0.5, -0.866025, 0.0], [0.866025, 0.5, 0.0], [0.0, 0.0, 1.0]]
try:
    CoordinateChange.read(rotation, [0.0, 0.0, 0.0])
except NotRationalError as error:
    print(f"refused: no fraction of a denominator up to {error.largest_denominator}")
else:
    raise AssertionError("sin 60° is no fraction")
