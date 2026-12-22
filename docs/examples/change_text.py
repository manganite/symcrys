"""The text of a change of coordinates (P, p), in the concise notation and in other spellings, its
matrix P and its origin shift p, and the same change made from the two."""

from symcrys import CoordinateChange

change = CoordinateChange.parse("(a - b, a + b, 2c; 0, 0, 1/2)")
print(change)
linear = change.linear_part()
for i in range(3):
    print(f"  P: {' '.join(str(x) for x in linear[i, :])}")
print(f"  p: {' '.join(str(x) for x in change.origin_shift())}")
made = CoordinateChange(linear, change.origin_shift())
assert made == change
print(f"made from P and p: {made}")
for text in ["b, c, a", "1/2a+1/2b,-1/2a+1/2b,c", "(b, a, c̄)"]:
    print(f"{text} is {CoordinateChange.parse(text)}")
