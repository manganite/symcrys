"""Tolerances of points on both sides of what is taken: above 0 and below 1/2."""

from symcrys import InvalidToleranceError
from symcrys.plane_groups import PlaneGroup

p3 = PlaneGroup("p3").standard_setting()
for tolerance in [0.49, 0.5, 0.0, -0.1]:
    try:
        letter = p3.wyckoff_position([0.3, 0.6], tolerance=tolerance).letter()
    except InvalidToleranceError as error:
        print(f"{error.value:.2f}: refused, for {error.kind} above 0 and below {error.bound:.2f}")
    else:
        print(f"{tolerance:.2f}: position {letter}")
