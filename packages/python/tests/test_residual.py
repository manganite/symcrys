"""residual_operations_of through the Python layer: a kept set that is not closed under products is
refused, and the result gives the indices of the kept operations besides the operations, so that a
caller can filter data of their own in step. The cases are those of residualClosure.test.ts and
residualIndices.test.ts, whose expected values are derived there."""

from __future__ import annotations

import math
from typing import Any

import numpy as np
import pytest

import symcrys
from symcrys import magnetic, plane

CUBIC = np.diag([1.0, math.sqrt(1 + 6e-6), math.sqrt(1 + 12e-6)])


@pytest.mark.parametrize(
    "call",
    [
        pytest.param(lambda: symcrys.residual_operations_of(symcrys.operations("m-3m"), CUBIC), id="symcrys"),
        pytest.param(lambda: magnetic.residual_operations_of(magnetic.operations("m-3m1'"), CUBIC), id="magnetic"),
        pytest.param(lambda: plane.residual_operations_of(plane.operations("p4mm"), [[1, 5e-6], [0, 1 + 1e-6]]), id="plane"),
    ],
)
def test_a_kept_set_that_is_not_closed_under_products_is_refused(call: Any) -> None:
    with pytest.raises(symcrys.SymcrysError, match="not closed under products"):
        call()


@pytest.mark.parametrize(
    "module, key, basis",
    [
        pytest.param(symcrys, "4/mmm", np.diag([1.0, 1.0, 1.1]), id="symcrys"),
        pytest.param(magnetic, "4'/m'm'm", np.diag([1.0, 1.0, 1.1]), id="magnetic"),
        pytest.param(plane, "p4mm", np.diag([1.0, 1.2]), id="plane"),
    ],
)
def test_the_result_gives_the_kept_operations_and_their_indices(module: Any, key: str, basis: Any) -> None:
    ops = module.operations(key)
    result = module.residual_operations_of(ops, basis)
    indices = result["indices"]
    assert indices.dtype == np.int64
    assert list(indices) == sorted(indices)
    kept = result["operations"]
    assert type(kept) is type(ops)
    np.testing.assert_array_equal(kept.matrix, ops.matrix[indices])


def test_records_of_the_caller_come_back_with_their_fields() -> None:
    rows = [{"matrix": op["matrix"], "sample_id": f"s{i}"} for i, op in enumerate(symcrys.operations("4/mmm"))]
    result = symcrys.residual_operations_of(rows, np.diag([1.0, 1.0, 1.1]))
    assert len(result["operations"]) == len(result["indices"])
    assert all(r is rows[i] for r, i in zip(result["operations"], result["indices"]))
    assert all("sample_id" in r for r in result["operations"])


def test_a_record_with_the_matrix_alone_is_taken() -> None:
    result = symcrys.residual_operations_of([{"matrix": np.eye(3)}], np.eye(3))
    assert list(result["indices"]) == [0]


def test_a_generator_a_tuple_and_fields_the_library_does_not_read() -> None:
    ops = symcrys.operations("4/mmm")
    cell = np.diag([1.0, 1.0, 1.1])
    expected = list(symcrys.residual_operations_of(ops, cell)["indices"])
    assert list(symcrys.residual_operations_of((dict(op) for op in ops), cell)["indices"]) == expected
    rows = [dict(op, missing=float("nan"), when=np.datetime64("2026-01-01"), z=1j, label=None) for op in ops]
    for given in (rows, tuple(rows)):
        result = symcrys.residual_operations_of(given, cell)
        assert list(result["indices"]) == expected
        assert all(r is rows[i] for r, i in zip(result["operations"], result["indices"]))
