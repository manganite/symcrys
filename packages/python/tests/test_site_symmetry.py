"""site_symmetry and wyckoff_position through the Python layer decide exactly for uvw and hkl. The
cases are those of siteSymmetryExact.test.ts, whose expected values are derived there in integers:
[1, 0, 10**6] lies in a mirror of 4mm, so its stabiliser has two operations, multiplicity 4."""

from __future__ import annotations

import pytest

import symcrys
from symcrys import magnetic


@pytest.mark.xfail(strict=True, reason="#318: integer input is read with a tolerance")
@pytest.mark.parametrize("field", ["uvw", "hkl"])
def test_an_integer_direction_near_an_axis_has_the_site_symmetry_of_its_mirror(field: str) -> None:
    site = symcrys.site_symmetry("4mm", **{field: [1, 0, 10**6]})
    assert site["multiplicity"] == 4
    assert len(site["operations"]) == 2
    assert symcrys.wyckoff_position("4mm", **{field: [1, 0, 10**6]})["multiplicity"] == 4
    assert magnetic.site_symmetry("4mm", **{field: [1, 0, 10**6]})["multiplicity"] == 4


@pytest.mark.xfail(strict=True, reason="#318: integer input is read with a tolerance")
def test_a_tolerance_with_integer_input_is_not_used() -> None:
    assert symcrys.site_symmetry("4mm", uvw=[1, 0, 1000], tolerance=0.5)["multiplicity"] == 4
