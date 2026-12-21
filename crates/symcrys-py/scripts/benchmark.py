"""Times calls of the installed package in Python, the groups of a caller first:
``python scripts/benchmark.py``. Each case runs in a process of its own, so that "first" is the
first call after the import, with no result of the crate computed before; "later" is the mean of
the further calls of the case. The input is that of the cases of the npm package
(``crates/symcrys-wasm/scripts/benchmark.mjs``) and of the crate (``benches/timings.rs``, "Groups
of a caller" and "Tensors"): the Cartesian operations of m-3m and m-3m1', exact or each entry
written to six decimals as a caller gives them, and the operations of p6mm; of the tensors those of
the benchmark of symcrys: the tensor forms of m-3m, the properties of m-3m1' and the rotation of
tensors of rank 1 to 4; and the small calls of a setting, repeated many times, where the conversion
at the boundary weighs most beside what the crate computes. A case compares like with like: where
symcrys makes the group of a list on its first call, so does the case, and where it checks a tensor
and a rotation given as arrays, the case makes a `Tensor` and an `OrthogonalMatrix` of them in the
call: a rotation that symcrys checks once for many tensors (``rotate_tensors`` of one rotation)
once, one it checks for each tensor (a rotation per tensor) for each.

  --case N         runs the case N alone, in this process, and writes its times as JSON;
  --runs R         runs each case R times, each in a fresh process, and writes the mean and the
                   range of the runs (default 1);
  --symcrys PYTHON times the same calls of the Python package symcrys 0.17.0 (the TypeScript
                   library in QuickJS), installed in the environment of the interpreter PYTHON,
                   instead of the package, where it has them: both packages are named ``symcrys``,
                   so that the two live in environments of their own.

The numbers depend on the machine and the build (``maturin build --release``): compare runs on one
machine.
"""

from __future__ import annotations

import functools
import importlib
import json
import subprocess
import sys
import time
from collections.abc import Callable
from dataclasses import dataclass
from fractions import Fraction
from typing import Any

import numpy as np

Call = Callable[[], object]
Setup = Callable[[Any], Call]


def six_decimals(matrix: Any) -> Any:
    """A Cartesian matrix with each entry written to six decimals."""
    return np.round(np.asarray(matrix, dtype=float), 6)


def m3m_rounded(package: Any) -> list[Any]:
    """The Cartesian operations of the standard setting of m-3m, each entry written to six
    decimals, as a caller gives them."""
    setting = package.crystal_classes.CrystalClass("m-3m").standard_setting()
    return [package.CartesianOp(six_decimals(op.matrix())) for op in setting.cartesian_operations()]


def held(make: Callable[[], Any], ask: Callable[[Any], object]) -> Call:
    """A call that makes its group on the first call and holds it, as symcrys keeps the group of
    a list it has seen, then asks it."""
    group: list[Any] = []

    def call() -> object:
        if not group:
            group.append(make())
        return ask(group[0])

    return call


def new_directions(ask: Callable[[list[float]], object]) -> Call:
    """A call that asks of another direction each time."""
    shift = [0]

    def call() -> object:
        shift[0] += 1
        return ask([1.0, 2.0, 3.0 + shift[0]])

    return call


@dataclass(frozen=True)
class Case:
    """A case: its label, the number of later calls, and the setups of the call in the package
    and in symcrys 0.17.0 (`None` where it has none), each given the module ``symcrys``."""

    label: str
    n: int
    package: Setup
    symcrys: Setup | None = None


def site_and_orbit(package: Any) -> Call:
    """The site symmetry and the orbit of a new direction each call under m-3m to six decimals."""
    ops = m3m_rounded(package)
    group: list[Any] = []

    def ask(direction: list[float]) -> object:
        if not group:
            group.append(package.CartesianGroup(ops))
        return group[0].site_symmetry(direction), group[0].orbit(direction)

    return new_directions(ask)


def old_site_and_orbit(old: Any) -> Call:
    """The calls of `site_and_orbit` in symcrys."""
    ops = six_decimals(old.operations("m-3m").cartesian)
    return new_directions(lambda d: (old.site_symmetry_of(ops, d), old.orbit_of(ops, d)))


def m3m(package: Any) -> Any:
    """The standard setting of m-3m."""
    return package.crystal_classes.CrystalClass("m-3m").standard_setting()


def p6mm(package: Any) -> Any:
    """The standard setting of p6mm."""
    return package.plane_groups.PlaneGroup("p6mm").standard_setting()


THIRDS = [Fraction(1, 3), Fraction(2, 3)]
"""The point (1/3, 2/3), exact."""

TURN = [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.64, 0.6]]
"""The rotation of the benchmark of symcrys."""

TENSOR_4 = [float(np.sin(i + 1)) for i in range(81)]
"""A tensor of rank 4 without intrinsic symmetry."""

ELASTIC = {"rank": 4, "kind": "polar", "intrinsic": "symmetric-pairs-exchangeable"}
"""The specification of the elastic tensor in symcrys."""


def general(rank: int) -> dict[str, object]:
    """The specification of a polar tensor of the rank without intrinsic symmetry in symcrys."""
    return {"rank": rank, "kind": "polar", "intrinsic": "none"}


def tensors_of_rank(rank: int) -> list[list[float]]:
    """The 1000 tensors of the rank of the cases of many tensors, as symcrys has them."""
    return [[float(np.sin(i + j)) for j in range(3**rank)] for i in range(1000)]


def spec_of(package: Any, rank: int, intrinsic: str) -> Any:
    """The `TensorSpec` of a polar tensor of the rank and intrinsic symmetry in the package."""
    return package.TensorSpec(
        package.TensorRank(rank), package.TensorKind.Polar, package.IntrinsicSymmetry[intrinsic]
    )


def rounded(package: Any, key: Any) -> list[Any]:
    """The Cartesian operations of the standard setting of a key of the package, each entry written
    to six decimals, with their time reversal."""
    ops = key.standard_setting().cartesian_operations()
    return [
        package.CartesianOp(six_decimals(op.matrix()))
        if op.time_reversal() is None
        else package.CartesianOp(six_decimals(op.matrix()), time_reversal=op.time_reversal())
        for op in ops
    ]


def m3m1p(package: Any) -> Any:
    """The key m-3m1' of the package."""
    return package.magnetic_point_groups.MagneticPointGroup("m-3m1'")


def moved(matrix: Any, d: float) -> Any:
    """A Cartesian matrix with its diagonal moved by `d`."""
    return np.asarray(matrix, dtype=float) + d * np.eye(3)


def fresh_lists(move: Callable[[Any, float], Any]) -> Callable[[list[Any]], list[Any]]:
    """A list of operations the group of which neither package has seen: on each call one entry
    is moved by a different amount far below the tolerance, so that the closure and the
    projection run each time (symcrys keeps the group of a list it has seen)."""
    shift = [0]

    def fresh(ops: list[Any]) -> list[Any]:
        shift[0] += 1
        return [move(op, shift[0] * 1e-12) if i == 1 else op for i, op in enumerate(ops)]

    return fresh


def moved_op(package: Any) -> Callable[[Any, float], Any]:
    """The operation of the package with its diagonal moved, its time reversal kept."""

    def move(op: Any, d: float) -> Any:
        if op.time_reversal() is None:
            return package.CartesianOp(moved(op.matrix(), d))
        return package.CartesianOp(moved(op.matrix(), d), time_reversal=op.time_reversal())

    return move


def old_rounded(ops: Any) -> list[dict[str, object]]:
    """The operations of symcrys, each entry written to six decimals, with their time reversal."""
    reversals = getattr(ops, "time_reversal", [False] * len(ops.cartesian))
    return [
        {"cartesian": six_decimals(c), "time_reversal": bool(t)}
        for c, t in zip(ops.cartesian, reversals, strict=True)
    ]


def old_moved(op: dict[str, object], d: float) -> dict[str, object]:
    """The operation of symcrys with its diagonal moved."""
    return {**op, "cartesian": moved(op["cartesian"], d)}


def magnetic(old: Any) -> Any:
    """The module of the magnetic point groups of symcrys."""
    return importlib.import_module("symcrys.magnetic")


def rotations_per_tensor(package: Any, rank: int) -> Call:
    """The tensors of the rank, each turned by an operation of m-3m given as an array and checked
    in the call, as symcrys checks it."""
    spec = spec_of(package, rank, "General")
    ops = m3m(package).cartesian_operations()
    turns = [ops[i % 48].matrix() for i in range(1000)]
    tensors = tensors_of_rank(rank)
    return lambda: [
        package.Tensor(spec, t).rotated(package.OrthogonalMatrix(r)).components()
        for t, r in zip(tensors, turns, strict=True)
    ]


def one_rotation(package: Any, rank: int) -> Call:
    """The tensors of the rank, all turned by one rotation, checked once in the call."""
    spec = spec_of(package, rank, "General")
    tensors = tensors_of_rank(rank)

    def call() -> object:
        turn = package.OrthogonalMatrix(TURN)
        return [package.Tensor(spec, t).rotated(turn).components() for t in tensors]

    return call


def old_one_rotation(old: Any, rank: int) -> Call:
    """The calls of `one_rotation` in symcrys, which checks the rotation once."""
    tensors = tensors_of_rank(rank)
    return lambda: old.rotate_tensors(tensors, TURN, general(rank))


def old_rotations_per_tensor(old: Any, rank: int) -> Call:
    """The calls of `rotations_per_tensor` in symcrys, which checks each rotation."""
    tensors = tensors_of_rank(rank)
    turns = [old.operations("m-3m").cartesian[i % 48] for i in range(1000)]
    return lambda: old.rotate_tensors(tensors, turns, general(rank))


def tensor_cases() -> list[Case]:
    """The cases of the tensors, those of the benchmark of symcrys."""
    cases = [
        Case(
            "tensor_form of a setting, m-3m, rank 4 (elastic)",
            20,
            lambda p: (lambda spec: lambda: m3m(p).tensor_form(spec))(
                spec_of(p, 4, "SymmetricPairsExchangeable")
            ),
            lambda o: lambda: o.tensor_form("m-3m", ELASTIC),
        ),
        Case(
            "tensor_form of m-3m to six decimals, piezoelectric, the group made on the first call",
            20,
            lambda p: (
                lambda ops, spec: held(lambda: p.CartesianGroup(ops), lambda g: g.tensor_form(spec))
            )(m3m_rounded(p), p.TensorProperty.Piezoelectric.spec()),
            lambda o: (lambda ops: lambda: o.tensor_form_of(ops, "piezoelectric"))(
                six_decimals(o.operations("m-3m").cartesian)
            ),
        ),
        Case(
            "tensor_form of m-3m to six decimals, rank 4, the group made on the first call",
            20,
            lambda p: (
                lambda ops, spec: held(lambda: p.CartesianGroup(ops), lambda g: g.tensor_form(spec))
            )(m3m_rounded(p), spec_of(p, 4, "SymmetricPairsExchangeable")),
            lambda o: (lambda ops: lambda: o.tensor_form_of(ops, ELASTIC))(
                six_decimals(o.operations("m-3m").cartesian)
            ),
        ),
        Case(
            "CartesianGroup + tensor_form, m-3m to six decimals, piezoelectric, a new list each "
            "call",
            5,
            lambda p: (
                lambda ops, spec, fresh: lambda: p.CartesianGroup(fresh(ops)).tensor_form(spec)
            )(m3m_rounded(p), p.TensorProperty.Piezoelectric.spec(), fresh_lists(moved_op(p))),
            lambda o: (
                lambda ops, fresh: lambda: o.tensor_form_of(fresh(ops), "piezoelectric")
            )(old_rounded(o.operations("m-3m")), fresh_lists(old_moved)),
        ),
        Case(
            "CartesianGroup + allowed_properties, m-3m1' to six decimals, a new list each call",
            5,
            lambda p: (
                lambda ops, fresh: lambda: p.CartesianGroup(fresh(ops)).allowed_properties()
            )(rounded(p, m3m1p(p)), fresh_lists(moved_op(p))),
            lambda o: (
                lambda mag, fresh: (
                    lambda ops: lambda: mag.allowed_properties_of(fresh(ops))
                )(old_rounded(mag.operations("m-3m1'")))
            )(magnetic(o), fresh_lists(old_moved)),
        ),
        Case(
            "allowed_properties of m-3m1' to six decimals, the group made on the first call",
            20,
            lambda p: (
                lambda ops: held(lambda: p.CartesianGroup(ops), lambda g: g.allowed_properties())
            )(rounded(p, m3m1p(p))),
            lambda o: (
                lambda mag: (lambda ops: lambda: mag.allowed_properties_of(ops))(
                    old_rounded(mag.operations("m-3m1'"))
                )
            )(magnetic(o)),
        ),
        # A tensor and a rotation given as arrays, each checked on every call.
        Case(
            "Tensor + OrthogonalMatrix + rotated, rank 4",
            2000,
            lambda p: (
                lambda spec: lambda: p.Tensor(spec, TENSOR_4)
                .rotated(p.OrthogonalMatrix(TURN))
                .components()
            )(spec_of(p, 4, "General")),
            lambda o: lambda: o.rotate_tensor(TENSOR_4, TURN, general(4)),
        ),
        Case(
            "Tensor + OrthogonalMatrix + rotated, rank 1, a loop over 1000 tensors",
            20,
            lambda p: (
                lambda spec, vectors: lambda: [
                    p.Tensor(spec, v).rotated(p.OrthogonalMatrix(TURN)).components()
                    for v in vectors
                ]
            )(
                p.TensorProperty.Pyroelectric.spec(),
                [[float(np.sin(i)), float(np.cos(i)), 1.0] for i in range(1000)],
            ),
            lambda o: (
                lambda vectors: lambda: [o.rotate_tensor(v, TURN, "pyroelectric") for v in vectors]
            )([[float(np.sin(i)), float(np.cos(i)), 1.0] for i in range(1000)]),
        ),
    ]
    for rank in (1, 2, 3, 4):
        cases += [
            Case(
                f"Tensor + rotated, rank {rank}, 1000 tensors, one rotation",
                5,
                functools.partial(one_rotation, rank=rank),
                functools.partial(old_one_rotation, rank=rank),
            ),
            Case(
                f"Tensor + rotated, rank {rank}, 1000 tensors, 1000 rotations",
                5,
                functools.partial(rotations_per_tensor, rank=rank),
                functools.partial(old_rotations_per_tensor, rank=rank),
            ),
        ]
    return cases


def plane(old: Any) -> Any:
    """The module of the plane groups of symcrys."""
    return importlib.import_module("symcrys.plane")


CASES = [
    Case(
        "CartesianGroup + point_group, m-3m to six decimals",
        20,
        lambda p: (lambda ops: lambda: p.CartesianGroup(ops).point_group())(m3m_rounded(p)),
        lambda o: (lambda ops: lambda: o.point_group_of(ops))(
            six_decimals(o.operations("m-3m").cartesian)
        ),
    ),
    Case(
        "CartesianGroup, m-3m to six decimals",
        20,
        lambda p: (lambda ops: lambda: p.CartesianGroup(ops))(m3m_rounded(p)),
    ),
    Case(
        "point_group of a CartesianGroup held, m-3m",
        20,
        lambda p: (lambda g: lambda: g.point_group())(p.CartesianGroup(m3m_rounded(p))),
    ),
    Case(
        "site_symmetry + orbit of m-3m, a new direction each call",
        200,
        site_and_orbit,
        old_site_and_orbit,
    ),
    # The operations computed before the clock starts, as symcrys computes its own; the group of
    # the caller's list made on the first call.
    Case(
        "site_symmetry of m-3m, [110], the group made on the first call",
        200,
        lambda p: (
            lambda ops: held(
                lambda: p.CartesianGroup(ops), lambda g: g.site_symmetry([1.0, 1.0, 0.0])
            )
        )(m3m(p).cartesian_operations()),
        lambda o: (lambda ops: lambda: o.site_symmetry_of(ops, [1.0, 1.0, 0.0]))(
            o.operations("m-3m")
        ),
    ),
    Case(
        "orbit of m-3m, [110], the group made on the first call",
        200,
        lambda p: (
            lambda ops: held(lambda: p.CartesianGroup(ops), lambda g: g.orbit([1.0, 1.0, 0.0]))
        )(m3m(p).cartesian_operations()),
        lambda o: (lambda ops: lambda: o.orbit_of(ops, [1.0, 1.0, 0.0]))(o.operations("m-3m")),
    ),
    Case(
        "AffineGroup + space_group, p6mm",
        20,
        lambda p: (lambda ops: lambda: p.AffineGroup(ops).space_group())(p6mm(p).operations()),
        lambda o: (lambda pl: (lambda ops: lambda: pl.plane_group_of(ops))(pl.operations("p6mm")))(
            plane(o)
        ),
    ),
    Case(
        # The Cartesian group of a setting, made before the clock starts: the questions alone.
        "site_symmetry of the Cartesian group of a setting, m-3m, [110]",
        200,
        lambda p: (lambda g: lambda: g.site_symmetry([1.0, 1.0, 0.0]))(m3m(p).cartesian_group()),
    ),
    Case(
        "orbit of the Cartesian group of a setting, m-3m, [110]",
        200,
        lambda p: (lambda g: lambda: g.orbit([1.0, 1.0, 0.0]))(m3m(p).cartesian_group()),
    ),
    *tensor_cases(),
    # The small calls of a setting. The package returns more than symcrys in the site symmetries:
    # the site-symmetry group and the lattice translations of its operations besides their
    # indices.
    Case(
        "operations of a setting, m-3m",
        5000,
        lambda p: lambda: m3m(p).operations(),
        lambda o: lambda: o.operations("m-3m"),
    ),
    Case(
        "site_symmetry of a setting, m-3m, [111]",
        20000,
        lambda p: lambda: m3m(p).site_symmetry(p.Uvw(1, 1, 1)),
        lambda o: lambda: o.site_symmetry("m-3m", uvw=[1, 1, 1]),
    ),
    Case(
        "orbit of a setting, m-3m, (123)",
        5000,
        lambda p: lambda: m3m(p).orbit(p.Hkl(1, 2, 3)),
        lambda o: lambda: o.orbit("m-3m", hkl=[1, 2, 3]),
    ),
    Case(
        "crystal_forms of a setting, m-3m",
        2000,
        lambda p: lambda: m3m(p).crystal_forms(),
        lambda o: lambda: o.crystal_forms("m-3m"),
    ),
    Case(
        "wyckoff_positions of a setting, p6mm",
        5000,
        lambda p: lambda: p6mm(p).wyckoff_positions(),
        lambda o: (lambda pl: lambda: pl.wyckoff_positions("p6mm"))(plane(o)),
    ),
    Case(
        "symmetry_elements of a setting, p6mm",
        5000,
        lambda p: lambda: p6mm(p).symmetry_elements(),
        lambda o: (lambda pl: lambda: pl.symmetry_elements("p6mm"))(plane(o)),
    ),
    Case(
        "site_symmetry of a setting, p6mm, (1/3, 2/3) in floating point",
        5000,
        lambda p: lambda: p6mm(p).site_symmetry([1 / 3, 2 / 3]),
        lambda o: (lambda pl: lambda: pl.site_symmetry("p6mm", point=[1 / 3, 2 / 3]))(plane(o)),
    ),
    Case(
        "orbit of a setting, p6mm, (1/3, 2/3) in floating point",
        5000,
        lambda p: lambda: p6mm(p).orbit([1 / 3, 2 / 3]),
        lambda o: (lambda pl: lambda: pl.orbit("p6mm", point=[1 / 3, 2 / 3]))(plane(o)),
    ),
    # The same point exact, its fractions made before the clock starts, as Python makes a
    # `Fraction` far more slowly than a `float`.
    Case(
        "site_symmetry of a setting, p6mm, (1/3, 2/3) exact",
        5000,
        lambda p: (lambda x: lambda: p6mm(p).site_symmetry(x))(THIRDS),
    ),
    Case(
        "orbit of a setting, p6mm, (1/3, 2/3) exact",
        5000,
        lambda p: (lambda x: lambda: p6mm(p).orbit(x))(THIRDS),
    ),
]


def option(name: str) -> str | None:
    """The value of the option `name`, or `None`."""
    if name not in sys.argv:
        return None
    return sys.argv[sys.argv.index(name) + 1]


def timed(index: int, old: bool) -> dict[str, float] | None:
    """Times the case `index` in this process: the first call, then the mean of `n` further
    calls, in milliseconds; `None` where symcrys (`old`) has no such call."""
    case = CASES[index]
    setup = case.symcrys if old else case.package
    if setup is None:
        return None
    call = setup(importlib.import_module("symcrys"))
    t = time.perf_counter()
    call()
    first = time.perf_counter() - t
    t = time.perf_counter()
    for _ in range(case.n):
        call()
    later = (time.perf_counter() - t) / case.n
    return {"first": first * 1000, "later": later * 1000}


def summary(values: list[float]) -> str:
    """The mean and the range of times in milliseconds, as text of milliseconds, or of
    microseconds below 0.1 ms."""
    mean = sum(values) / len(values)
    scale, unit, digits = (1000, "µs", 2) if mean < 0.1 else (1, "ms", 3 if mean < 1 else 2)

    def text(x: float) -> str:
        return f"{x * scale:.{digits}f}"

    spread = f" ({text(min(values))}–{text(max(values))})" if len(values) > 1 else ""
    return f"{text(mean)} {unit}{spread}"


def main() -> None:
    interpreter = option("--symcrys")
    index = option("--case")
    if index is not None:
        print(json.dumps(timed(int(index), "--old" in sys.argv)))
        return
    runs = int(option("--runs") or 1)
    width = max(len(f"{i} {c.label}") for i, c in enumerate(CASES)) + 2
    for i, case in enumerate(CASES):
        times: list[dict[str, float]] = []
        for _ in range(runs):
            command = [interpreter or sys.executable, __file__, "--case", str(i)]
            if interpreter is not None:
                command.append("--old")
            child = subprocess.run(command, capture_output=True, text=True, check=False)
            if child.returncode != 0:
                raise SystemExit(f"case {i}: {child.stderr}")
            result = json.loads(child.stdout)
            if result is not None:
                times.append(result)
        label = f"{i} {case.label}".ljust(width)
        if not times:
            print(f"{label} —")
        else:
            first = summary([t["first"] for t in times]).rjust(26)
            print(f"{label} first {first}   later {summary([t['later'] for t in times])}")


if __name__ == "__main__":
    main()
