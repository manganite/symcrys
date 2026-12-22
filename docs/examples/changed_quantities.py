"""Points, a direction, a face and a metric tensor in a new coordinate system: from the cubic cell
of germanium telluride at high temperature to the hexagonal axes of its ferroelectric phase."""

from fractions import Fraction

from symcrys import CoordinateChange, Hkl, Uvw

change = CoordinateChange.parse("1/2(-a+b),1/2(-b+c),a+b+c;-1/4,-1/4,-1/4")
ge = change.point([Fraction(0)] * 3)
print(f"Ge at 0,0,0: {','.join(str(x) for x in ge)}")
te = change.point([Fraction(1, 2)] * 3)
print(f"Te at 1/2,1/2,1/2: {','.join(str(x) for x in te)}")
direction = Uvw(1, 1, 1)
print(f"direction {direction}: {','.join(str(x) for x in change.direction(direction))}")
face = Hkl(1, 1, 1)
print(f"face {face}: {','.join(str(x) for x in change.face(face))}")
# The metric tensor in units of the square of the cubic edge, to two decimals.
cubic = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
metric = change.metric(cubic)
print("metric tensor:")
for i in range(3):
    print(f"  {' '.join(f'{x:.2f}' for x in metric[i, :])}")
