"""Numbers that cannot be represented (``GUIDE.md``, "Correctness and tests"), through the layer.

A result beyond the range of a double is a SymcrysError, never ``nan`` (the ``null`` that JSON
makes of an infinity); a result that a double holds is given. Expected values by hand, as in
``representable.test.ts``: √2·1.7e308 and 1e400 exceed the largest double; an angle does not
depend on the scale of the vectors; an orthorhombic cell keeps the 8 operations of mmm.
"""

from __future__ import annotations

import math

import numpy as np
import pytest

import symcrys
from symcrys import SymcrysError, magnetic, plane

R45 = np.array([[math.sqrt(0.5), -math.sqrt(0.5), 0], [math.sqrt(0.5), math.sqrt(0.5), 0], [0, 0, 1]])


@pytest.mark.xfail(strict=True, reason="#313: a tensor rotated beyond the range becomes nan")
@pytest.mark.parametrize("module", [symcrys, magnetic])
def test_a_rotated_tensor_beyond_the_range_is_refused(module: object) -> None:
    with pytest.raises(SymcrysError):
        module.rotate_tensor([1.7e308, 1.7e308, 0], R45, "pyroelectric")  # type: ignore[attr-defined]
    with pytest.raises(SymcrysError):
        module.rotate_tensors([[1.7e308, 1.7e308, 0]], R45, "pyroelectric")  # type: ignore[attr-defined]


@pytest.mark.xfail(strict=True, reason="#313: a metric tensor beyond the range becomes nan")
def test_a_metric_tensor_beyond_the_range_is_refused() -> None:
    with pytest.raises(SymcrysError):
        symcrys.metric_tensor(np.diag([1e200, 1, 1e-200]))
    with pytest.raises(SymcrysError):
        plane.metric_tensor(np.diag([1e200, 1e-200]))


@pytest.mark.xfail(strict=True, reason="#313: the products of tiny or huge vectors underflow or overflow")
@pytest.mark.parametrize("s", [1e200, 1e-200, 1e-320])
def test_an_angle_does_not_depend_on_the_scale_of_the_vectors(s: float) -> None:
    angle = symcrys.angle_between_directions(np.eye(3), [s, 0, 0], [s, 2 * s, 0])
    assert angle == pytest.approx(math.degrees(math.atan(2)), rel=1e-14)


@pytest.mark.xfail(strict=True, reason="#313: the metric of a cell with mixed scales overflows")
def test_an_orthorhombic_cell_with_mixed_scales_keeps_mmm() -> None:
    kept = symcrys.residual_operations_of(symcrys.operations("mmm"), np.diag([1e200, 1, 1e-200]))
    assert len(kept) == 8
