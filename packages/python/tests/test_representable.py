"""Numbers that cannot be represented (``GUIDE.md``, "Correctness and tests"), through the layer.

A result beyond the range of a double is a SymcrysError, not ``nan``, the ``null`` that JSON
makes of an infinity. The cases are those of ``representable.test.ts`` in which the TypeScript
library gives an infinity; their numbers (√2·1.7e308, 2e308, 1e400) exceed the largest double.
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


@pytest.mark.xfail(strict=True, reason="#313: a Voigt component beyond the range becomes nan")
def test_a_voigt_component_beyond_the_range_is_refused() -> None:
    spec = {"rank": 2, "kind": "polar", "intrinsic": "symmetric-last-pair"}
    with pytest.raises(SymcrysError):
        symcrys.to_voigt([0, 1e308, 0, 1e308, 0, 0, 0, 0, 0], spec, factors=[2])


@pytest.mark.xfail(strict=True, reason="#313: a metric tensor beyond the range becomes nan")
def test_a_metric_tensor_beyond_the_range_is_refused() -> None:
    with pytest.raises(SymcrysError):
        symcrys.metric_tensor(np.diag([1e200, 1, 1e-200]))
    with pytest.raises(SymcrysError):
        plane.metric_tensor(np.diag([1e200, 1e-200]))
