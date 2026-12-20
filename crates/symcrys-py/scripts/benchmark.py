"""Times calls of the installed package in Python, the groups of a caller first:
``python scripts/benchmark.py``. Each case runs in a process of its own, so that "first" is the
first call after the import, with no result of the crate computed before; "later" is the mean of
the further calls of the case. The input is that of the cases of the npm package
(``crates/symcrys-wasm/scripts/benchmark.mjs``) and of the crate (``benches/timings.rs``, "Groups
of a caller"): the Cartesian operations of m-3m, exact or each entry written to six decimals as a
caller gives them, and the operations of p6mm; and the small calls of a setting, repeated many
times, where the conversion at the boundary weighs most beside what the crate computes. A case
compares like with like: where symcrys makes the group of a list on its first call, so does the
case. The tensor cases come with the tensors of the package.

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
    """The Cartesian operations of the default setting of m-3m, each entry written to six
    decimals, as a caller gives them."""
    setting = package.crystal_classes.CrystalClass("m-3m").default_setting()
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
    """The default setting of m-3m."""
    return package.crystal_classes.CrystalClass("m-3m").default_setting()


def p6mm(package: Any) -> Any:
    """The default setting of p6mm."""
    return package.plane_groups.PlaneGroup("p6mm").default_setting()


THIRDS = [Fraction(1, 3), Fraction(2, 3)]
"""The point (1/3, 2/3), exact."""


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
        label = f"{i} {case.label}".ljust(66)
        if not times:
            print(f"{label} —")
        else:
            first = summary([t["first"] for t in times]).rjust(26)
            print(f"{label} first {first}   later {summary([t['later'] for t in times])}")


if __name__ == "__main__":
    main()
