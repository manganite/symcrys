"""`CoordinateChange` (`crates/MAPPING.md`, "Changes of coordinates"): the worked examples of
ITA 2016 Chapter 1.5 (pp. 75–90), read from their transcription in
`references/itc/vol-a-2016-1.5-transformations.md`, which `tests/change_reference.rs` holds to the
crate: the inverse pairs, points and the metric. Beside them, the kinds of input of rule N, the
results as arrays that are not writeable, equality and the refusals of the boundary and of the
crate.
"""

from __future__ import annotations

import copy
import math
import pickle
import re
from collections.abc import Callable
from fractions import Fraction
from typing import Any
from pathlib import Path

import numpy as np
import pytest

import symcrys
from symcrys import CoordinateChange, FloatArrayLike, FractionArrayLike

TRANSCRIPTION = (
    Path(__file__).resolve().parents[3] / "references/itc/vol-a-2016-1.5-transformations.md"
)


def sections() -> dict[str, str]:
    """The sections of the transcription by the number of their example (`1`, …, `7`)."""
    text = TRANSCRIPTION.read_text(encoding="utf-8")
    parts = re.split(r"^## (\d+) — .*$", text, flags=re.M)
    return dict(zip(parts[1::2], parts[2::2]))


def field(section: str, name: str) -> str:
    """The value of the line `name: value` of a section."""
    found = re.search(rf"^{re.escape(name)}: (.+?)\s*$", section, re.M)
    assert found is not None, f"the field {name}"
    return found.group(1)


def vector(text: str) -> list[Fraction]:
    """A vector as the transcription writes it, its entries separated by spaces."""
    return [Fraction(x) for x in text.split()]


def matrix(text: str) -> list[list[Fraction]]:
    """A matrix as the transcription writes it, by rows separated by `;`."""
    return [vector(row) for row in text.split(";")]


def rows(section: str, head: list[str]) -> list[list[str]]:
    """The rows of the tables of a section whose head is `head`, as cells."""
    found: list[list[str]] = []
    in_table = False
    for line in section.splitlines():
        if not line.startswith("|"):
            in_table = False
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if cells == head:
            in_table = True
        elif in_table and not set(cells[0]) <= set("-"):
            found.append(cells)
    return found


def entries(array: np.ndarray[Any, Any]) -> Any:
    """The entries of an array as nested lists, as `tolist` gives them."""
    return array.tolist()


def change(section: str) -> CoordinateChange:
    """The change (P, p) of an example."""
    shift = field(section, "p") if "\np: " in section else "0 0 0"
    return CoordinateChange(matrix(field(section, "P")), vector(shift))


def test_the_inverse_pairs_are_those_printed() -> None:
    # Examples 1, 3, 4 and 5: Q = P⁻¹; Example 3, GeTe (pp. 86–87): q = −P⁻¹p.
    examples = sections()
    for number in ("1", "3", "4", "5"):
        section = examples[number]
        c = CoordinateChange.from_linear(matrix(field(section, "P")))
        printed = matrix(field(section, "Q"))
        assert c.inverse_linear_part().tolist() == printed, number
        assert c.inverse().linear_part().tolist() == printed, number
    ge_te = examples["3"]
    assert change(ge_te).inverse().origin_shift().tolist() == vector(field(ge_te, "q"))
    # Table 1.5.1.1 (pp. 77 and 79).
    for _, p, q in rows(examples["7"], ["Transformation", "P", "Q"]):
        assert CoordinateChange.from_linear(matrix(p)).inverse_linear_part().tolist() == matrix(q)


def test_points_change_as_printed() -> None:
    # Examples 1 (p. 83), 3 (GeTe, p. 87) and 4 (p. 89), exact.
    examples = sections()
    for number in ("1", "4"):
        c = change(examples[number])
        for old, new in rows(examples[number], ["Old", "New"]):
            assert c.point(vector(old)).tolist() == vector(new), (number, old)
    ge_te = examples["3"]
    for _, old, new in rows(ge_te, ["Atom", "Old", "New"]):
        assert change(ge_te).point(vector(old)).tolist() == vector(new), old
    # Example 2, zircon (p. 76): the oxygen 0 0.2 0.34 becomes 0 0.45 0.215, in floating point.
    zircon = change(examples["2"])
    old = dict(rows(examples["2"], ["Atom", "Old"]))["O 16h, first"]
    new = dict(rows(examples["2"], ["Atom", "New"]))["O 16h, first"]
    found = zircon.point([float(x) for x in old.split()])
    assert found.dtype == np.float64
    for x, printed in zip(found, new.split()):
        assert math.isclose(x, float(printed), abs_tol=1e-12)


def test_the_metric_changes_as_printed() -> None:
    # Example 3, GeTe (eq. (1.5.2.21), p. 86): G_c = I gives G′_c, in units of a_c².
    ge_te = sections()["3"]
    found = re.search(r"G_c = (.+?) \(times a_c²\) gives G′_c = (.+?) \(times", ge_te)
    assert found is not None
    g, printed = matrix(found.group(1)), matrix(found.group(2))
    metric = change(ge_te).metric([[float(x) for x in row] for row in g])
    assert entries(metric) == [[float(x) for x in row] for row in printed]


def test_then_is_the_product_of_the_changes() -> None:
    # Examples 3 and 5: P = P₁P₂ (eqs. (1.5.2.20), (1.5.3.2)).
    examples = sections()
    for number in ("3", "5"):
        section = examples[number]
        p1 = CoordinateChange.from_linear(matrix(field(section, "P1")))
        p2 = CoordinateChange.from_linear(matrix(field(section, "P2")))
        assert p1.then(p2).linear_part().tolist() == matrix(field(section, "P")), number


def test_read_takes_fractions_written_to_rounding() -> None:
    # The P of Example 1 and the p of Example 2 written in floating point.
    examples = sections()
    p, shift = matrix(field(examples["1"], "P")), vector(field(examples["2"], "p"))
    written = CoordinateChange.read(
        [[float(x) for x in row] for row in p], [float(x) for x in shift]
    )
    assert written == CoordinateChange(p, shift)
    # 2/3 written to rounding, and a tolerance of a caller.
    c = CoordinateChange.read([[0.6666666667]], [0.0], tolerance=1e-6)
    assert c.linear_part().tolist() == [[Fraction(2, 3)]]


def test_the_kinds_of_input_and_the_results() -> None:
    c = CoordinateChange([[2, 0], [0, 1]], [Fraction(1, 2), 0])
    # Exact: `int`, `Fraction`, an array of `int64` or of `object`; floating point: a `float`.
    exact: list[FractionArrayLike] = [
        [1, 1],
        [Fraction(1), 1],
        np.array([1, 1]),
        np.array([Fraction(1), 1], dtype=object),
    ]
    for x in exact:
        result = c.point(x)
        assert result.dtype == object and result.tolist() == [Fraction(1, 4), Fraction(1)]
    floating: list[FloatArrayLike] = [[1.0, 1], np.array([1.0, 1.0]), [np.float64(1), 1]]
    for y in floating:
        found = c.point(y)
        assert found.dtype == np.float64 and entries(found) == [0.25, 1.0]
    # NumPy's integers are integers, though the types of the stubs name `int` only.
    untyped: Any = c
    assert untyped.point([np.int32(1), np.int64(1)]).tolist() == [Fraction(1, 4), Fraction(1)]
    # The results are arrays that are not writeable, of the shape of a vector or a matrix.
    for array in (c.point([1, 1]), c.point([1.0, 1.0]), c.linear_part(), c.metric(np.eye(2))):
        assert not array.flags.writeable
        with pytest.raises(ValueError):
            array[0] = 0
    assert c.linear_part().shape == (2, 2) and c.origin_shift().shape == (2,)


class ArrayLike:
    """An object that NumPy reads as an array (`__array__`), as a series of pandas is."""

    def __init__(self, entries: object) -> None:
        self.entries = entries

    def __array__(self, dtype: object = None, copy: object = None) -> np.ndarray[Any, Any]:
        return np.asarray(self.entries)


def test_every_array_like_and_every_numeric_scalar_of_numpy_is_read() -> None:
    # Any object that NumPy reads as an array, by the types of its entries.
    c = CoordinateChange([[2, 0], [0, 1]], [Fraction(1, 2), 0])
    untyped: Any = c
    assert untyped.point(ArrayLike([1, 1])).tolist() == [Fraction(1, 4), Fraction(1)]
    assert entries(untyped.point(ArrayLike([1.0, 1.0]))) == [0.25, 1.0]
    assert CoordinateChange(ArrayLike([[2, 0], [0, 1]]), ArrayLike([0, 0])) == c.then(  # type: ignore[arg-type]
        CoordinateChange.identity(2)
    ).then(CoordinateChange([[1, 0], [0, 1]], [Fraction(-1, 4), 0]))
    # NumPy's scalars of every precision: its integers as `int`, its floats as `float`, read
    # exactly where Python converts them exactly; an array of `float32` alike.
    for x in ([np.int8(1), np.uint16(1)], [np.float32(1.0), np.float16(1.0)]):
        assert entries(untyped.point(x)) in ([Fraction(1, 4), Fraction(1)], [0.25, 1.0])
    assert entries(untyped.point(np.array([1.0, 1.0], dtype=np.float32))) == [0.25, 1.0]
    tolerance: Any = np.float32(1e-3)
    assert CoordinateChange.read([[1.0]], [0.0], tolerance=tolerance) == (
        CoordinateChange.identity(1)
    )


def test_a_change_is_pickled_and_copied() -> None:
    a = CoordinateChange([[0, -1], [1, 0]], [Fraction(1, 2), 0])
    for b in (pickle.loads(pickle.dumps(a)), copy.copy(a), copy.deepcopy(a)):
        assert type(b) is CoordinateChange and b == a


def test_equality_and_text() -> None:
    a = CoordinateChange([[0, -1], [1, 0]], [Fraction(1, 2), 0])
    assert a == CoordinateChange([[0, -1], [1, 0]], [Fraction(1, 2), 0])
    assert a != CoordinateChange([[0, -1], [1, 0]], [0, 0])
    # Changes of different dimensions are never equal; a change is no other value.
    assert CoordinateChange.identity(2) != CoordinateChange.identity(3)
    assert CoordinateChange.identity(1) != [[1]]
    # No hash: the crate's change has none.
    untyped: Any = a
    with pytest.raises(TypeError):
        hash(untyped)
    assert repr(a) == (
        "CoordinateChange(linear=[[Fraction(0, 1), Fraction(-1, 1)], [Fraction(1, 1), "
        "Fraction(0, 1)]], shift=[Fraction(1, 2), Fraction(0, 1)])"
    )
    assert eval(repr(a), {"CoordinateChange": CoordinateChange, "Fraction": Fraction}) == a


def test_the_concise_notation_of_p_83_is_read_and_written_as_printed() -> None:
    # Example 8, ITA 2016 eq. (1.5.1.8), p. 83: (a − b, a + b, 2c; 0, 0, 1/2) stands for P and p.
    section = sections()["8"]
    expression = field(section, "Expression")
    printed = change(section)
    assert CoordinateChange.parse(expression) == printed
    assert CoordinateChange.parse(expression.replace("-", "−")) == printed
    # The crate writes it without its parentheses and spaces.
    assert str(printed) == expression.strip("()").replace(" ", "")


def test_the_text_form_is_read_back_in_the_dimension_of_the_text() -> None:
    assert str(CoordinateChange.identity(1)) == "a;0"
    assert str(CoordinateChange.identity(2)) == "a,b;0,0"
    assert str(CoordinateChange.identity(3)) == "a,b,c;0,0,0"
    third = Fraction(1, 3)
    q = CoordinateChange.from_linear(
        [[2 * third, -third, -third], [third, third, -2 * third], [third, third, third]]
    )
    assert str(q) == "1/3(2a+b+c),1/3(-a+b+c),1/3(-a-2b+c);0,0,0"
    for c in (
        q,
        q.inverse(),
        CoordinateChange([[0, -1], [1, 0]], [Fraction(1, 2), 0]),
        CoordinateChange([[Fraction(2, 3)]], [Fraction(-1, 4)]),
        CoordinateChange([[Fraction(1, 2**62)]], [Fraction(2**62)]),
    ):
        assert CoordinateChange.parse(str(c)) == c
    # The spellings of print: parentheses, spaces, overbars, fractions on the terms or after
    # the vector, and no shift for the shift 0.
    assert CoordinateChange.parse("(b, a, c̅)") == CoordinateChange.from_linear(
        [[0, 1, 0], [1, 0, 0], [0, 0, -1]]
    )
    half = Fraction(1, 2)
    assert CoordinateChange.parse("1/2a+b,(a+b)/2") == CoordinateChange.from_linear(
        [[half, half], [1, half]]
    )


def test_a_text_that_is_no_change_is_refused_with_the_errors_of_the_crate() -> None:
    with pytest.raises(symcrys.ParseError) as raised:
        CoordinateChange.parse("a+1/2,b")
    assert str(raised.value) == (
        'CoordinateChange.parse: "a+1/2,b" is not a change of coordinates: the new basis vectors, '
        "one for each of a, b, each a sum of terms in them with integers or fractions as "
        "coefficients, or a fraction before such a sum in parentheses, separated by commas where "
        "there are several, then a semicolon and the origin shift, a fraction for each, such as "
        "1/2(a+b),b;0,1/2; a+1/2 has a constant term, which a basis vector does not have: the "
        "origin shift follows the semicolon"
    )
    # A text read in no dimension is refused in that of its basis vectors, or in three.
    with pytest.raises(symcrys.ParseError, match="one for each of a, b, c,"):
        CoordinateChange.parse("a,b,c,a")
    with pytest.raises(symcrys.ParseError, match="one for each of a,"):
        CoordinateChange.parse("x;0")
    with pytest.raises(symcrys.SingularError) as singular:
        CoordinateChange.parse("a+b,2a+2b;0,0")
    assert singular.value.operation == "CoordinateChange.parse"
    with pytest.raises(symcrys.OverflowError):
        CoordinateChange.parse("9223372036854775808a")
    with pytest.raises(TypeError, match="CoordinateChange.parse: text must be a str, not int"):
        CoordinateChange.parse(1)  # type: ignore[arg-type]


def test_the_boundary_refuses_input_of_another_type_or_shape() -> None:
    # Untyped, so that the calls may pass what the types of the stubs refuse.
    change: Any = CoordinateChange
    c: Any = CoordinateChange.identity(2)
    point = "CoordinateChange.point: "
    cases: list[tuple[type[Exception], str, Callable[[], object]]] = [
        # A wrong shape: a number where a vector or a matrix is asked, a sequence where a number
        # is asked, an array of another number of dimensions.
        (
            ValueError,
            "CoordinateChange: linear is a number, where a matrix is asked",
            lambda: change(5, [0]),
        ),
        (
            ValueError,
            "CoordinateChange: linear is an array of 1 dimension, where a matrix has 2 dimensions",
            lambda: change(np.array([1, 0]), [0, 0]),
        ),
        (
            ValueError,
            "CoordinateChange: linear is an array of 3 dimensions, where a matrix has 2 "
            "dimensions",
            lambda: change(np.zeros((2, 2, 2), dtype=np.int64), [0, 0]),
        ),
        (
            ValueError,
            "CoordinateChange: row 0 of linear is a number, where a row is asked",
            lambda: change([1, 0], [0, 0]),
        ),
        (
            ValueError,
            point + "entry 0 of x is a sequence or an array, where a number is asked",
            lambda: c.point([[1, 0], [0, 1]]),
        ),
        (
            ValueError,
            point + "x is an array of 0 dimensions, where a vector has 1 dimension",
            lambda: c.point(np.array(1)),
        ),
        # A wrong type names the types that the argument takes.
        (
            TypeError,
            "CoordinateChange.identity: dimension must be an int, not str",
            lambda: change.identity("2"),
        ),
        (
            TypeError,
            "CoordinateChange.read: tolerance must be a float or an int, not str",
            lambda: change.read([[1.0]], [0.0], tolerance="x"),
        ),
        (
            TypeError,
            "CoordinateChange.read: entry 0 of row 0 of linear must be a float or an int, not "
            "fractions.Fraction",
            lambda: change.read([[Fraction(1, 2)]], [0.0]),
        ),
        (
            TypeError,
            point + "entry 0 of x must be an int, a Fraction or a float, not complex",
            lambda: c.point([1j, 0]),
        ),
        (
            TypeError,
            "CoordinateChange: linear must be a matrix, a sequence or an array, not str",
            lambda: change("ab", [0]),
        ),
        (
            TypeError,
            "CoordinateChange: entry 0 of row 0 of linear must be an int or a Fraction, not float",
            lambda: change([[1.5]], [0]),
        ),
        (
            TypeError,
            point + "entry 0 of x must be an int, a Fraction or a float, not bool",
            lambda: c.point([True, 1]),
        ),
        (
            TypeError,
            point + "entry 0 of x must be an int, a Fraction or a float, not numpy.bool",
            lambda: c.point([np.True_, 1]),
        ),
        (
            TypeError,
            point + "x holds Fraction and float entries: pass exact entries (int, Fraction) or "
            "floating-point ones (float, int)",
            lambda: c.point([Fraction(1, 2), 0.5]),
        ),
        (
            TypeError,
            "CoordinateChange.read: tolerance must be a float or an int, not NoneType",
            lambda: change.read([[1.0]], [0.0], tolerance=None),
        ),
        (
            TypeError,
            "CoordinateChange.read: tolerance must be a float or an int, not fractions.Fraction",
            lambda: change.read([[1.0]], [0.0], tolerance=Fraction(1, 2)),
        ),
        (
            TypeError,
            "CoordinateChange.identity: dimension must be an int, not float",
            lambda: change.identity(2.0),
        ),
        (
            TypeError,
            "CoordinateChange.then: next must be a CoordinateChange, not int",
            lambda: c.then(1),
        ),
        (
            ValueError,
            "CoordinateChange: row 1 of linear has 1 entry, where linear has 2 rows: pass a square "
            "matrix",
            lambda: change([[1, 0], [0]], [0, 0]),
        ),
        (
            ValueError,
            "CoordinateChange: shift has 3 entries, where the change of coordinates is of dimension 2",
            lambda: change([[1, 0], [0, 1]], [0, 0, 0]),
        ),
        (
            ValueError,
            "CoordinateChange: linear has 4 rows, where the crate takes the dimensions 1, 2 and 3",
            lambda: change(np.eye(4, dtype=np.int64), [0] * 4),
        ),
        (
            ValueError,
            "CoordinateChange.from_linear: linear has 0 rows, where the crate takes the dimensions "
            "1, 2 and 3",
            lambda: change.from_linear([]),
        ),
        (
            ValueError,
            "CoordinateChange.identity: dimension is 0, where the crate takes the dimensions 1, 2 "
            "and 3",
            lambda: change.identity(0),
        ),
        (
            ValueError,
            "CoordinateChange.identity: dimension is -1, below every count and index",
            lambda: change.identity(-1),
        ),
        (
            ValueError,
            point + "x has 1 entry, where the change of coordinates is of dimension 2",
            lambda: c.point([1]),
        ),
        (
            ValueError,
            "CoordinateChange.metric: g has 3 rows, where the change of coordinates is of "
            "dimension 2",
            lambda: c.metric(np.eye(3)),
        ),
        (
            ValueError,
            "CoordinateChange.then: next is of dimension 3, where this change is of dimension 2",
            lambda: c.then(change.identity(3)),
        ),
    ]
    for error, message, call in cases:
        with pytest.raises(error) as raised:
            call()
        assert type(raised.value) is error
        assert str(raised.value) == message


def test_integers_and_fractions_beyond_the_crate_are_an_overflow() -> None:
    # Rule N: an integer beyond −2⁶³ to 2⁶³ − 1, and a fraction with a part of 2⁶³ or more, are
    # refused as the crate's overflow, named by the function as the caller called it.
    # A part of a fraction is named as it is read, also where a subclass gives it.
    at = "CoordinateChange: entry 0 of row 0 of linear is "
    integers = "the integers that the crate holds: pass an integer within them"
    fractions = (
        "beyond the fractions that the crate holds, whose numerator and denominator lie below "
        "2⁶³ in magnitude"
    )
    parts = (
        "beyond −(2⁶³ − 1) to 2⁶³ − 1, the numerators and denominators of the fractions that the "
        "crate holds: pass a fraction whose parts lie within them"
    )
    cases: list[tuple[list[list[int | Fraction]], str]] = [
        ([[2**63]], f"{at}9223372036854775808, beyond −2⁶³ to 2⁶³ − 1, {integers}"),
        ([[-(2**63) - 1]], f"{at}-9223372036854775809, beyond −2⁶³ to 2⁶³ − 1, {integers}"),
        (
            [[-(2**63)]],
            f"{at}-9223372036854775808, {fractions}: pass an integer of smaller magnitude",
        ),
        (
            [[Fraction(1, 2**63)]],
            "CoordinateChange: the denominator of entry 0 of row 0 of linear is "
            f"9223372036854775808, {parts}",
        ),
        (
            [[Fraction(-(2**63), 3)]],
            "CoordinateChange: the numerator of entry 0 of row 0 of linear is "
            f"-9223372036854775808, {parts}",
        ),
        (
            [[HugeNumerator(1, 2)]],
            "CoordinateChange: the numerator of entry 0 of row 0 of linear is "
            f"1180591620717411303424, {parts}",
        ),
    ]
    for linear, message in cases:
        with pytest.raises(symcrys.OverflowError) as raised:
            CoordinateChange(linear, [0])
        assert str(raised.value) == message
        assert raised.value.operation == "CoordinateChange"
        assert isinstance(raised.value, OverflowError) and isinstance(raised.value, ValueError)
    # The largest integer of the crate is read.
    assert CoordinateChange([[2**63 - 1]], [0]).linear_part().tolist() == [[2**63 - 1]]


class HugeNumerator(Fraction):
    """A `Fraction` whose numerator is 2⁷⁰, whatever the parts it holds."""

    @property
    def numerator(self) -> int:
        return 2**70


class Index:
    """An object whose `__index__` gives `value`: an integer where `value` is an `int`."""

    def __init__(self, value: Any) -> None:
        self.value = value

    def __index__(self) -> int:
        return self.value  # type: ignore[no-any-return]


class IndexDenominator(Fraction):
    """A `Fraction` whose denominator is an object whose `__index__` gives a `float`."""

    @property
    def denominator(self) -> Index:  # type: ignore[override]
        return Index(2.5)


class FloatNumerator(Fraction):
    """A `Fraction` whose numerator is a `float`."""

    @property
    def numerator(self) -> float:  # type: ignore[override]
        return 1.0


class FloatDenominator(Fraction):
    """A `Fraction` whose denominator is a `float`."""

    @property
    def denominator(self) -> float:  # type: ignore[override]
        return 2.0


class BoolDenominator(Fraction):
    """A `Fraction` whose denominator is a `bool`."""

    @property
    def denominator(self) -> bool:
        return True


class NumpyBoolDenominator(Fraction):
    """A `Fraction` whose denominator is a boolean of NumPy."""

    @property
    def denominator(self) -> np.bool_:  # type: ignore[override]
        return np.True_


class NumpyIntDenominator(Fraction):
    """A `Fraction` whose denominator is an integer of NumPy."""

    @property
    def denominator(self) -> np.int64:  # type: ignore[override]
        return np.int64(2)


def test_a_fraction_whose_part_is_no_integer_is_of_the_wrong_type() -> None:
    # Rule X: the package reads the parts of a `Fraction` as a subclass gives them, each an integer
    # as the package reads every integer (an `int`, or what Python reads as one; a `bool`, also
    # NumPy's, is no number). A part of another type is a `TypeError` that names the part.
    index = f"{Index.__module__}.Index"
    cases: list[tuple[str, Callable[[], object]]] = [
        (
            f"CoordinateChange: the denominator of entry 0 of shift must be an int, not {index}",
            lambda: CoordinateChange([[1]], [IndexDenominator(1, 2)]),
        ),
        (
            "CoordinateChange: the numerator of entry 0 of shift must be an int, not float",
            lambda: CoordinateChange([[1]], [FloatNumerator(1, 2)]),
        ),
        (
            "CoordinateChange: the denominator of entry 0 of shift must be an int, not float",
            lambda: CoordinateChange([[1]], [FloatDenominator(1, 2)]),
        ),
        (
            "CoordinateChange: the denominator of entry 0 of row 0 of linear must be an int, not "
            "float",
            lambda: CoordinateChange([[FloatDenominator(1, 2)]], [0]),
        ),
        (
            "CoordinateChange: the denominator of entry 0 of shift must be an int, not bool",
            lambda: CoordinateChange([[1]], [BoolDenominator(1, 2)]),
        ),
        (
            "CoordinateChange: the denominator of entry 0 of shift must be an int, not "
            "numpy.bool",
            lambda: CoordinateChange([[1]], [NumpyBoolDenominator(1, 2)]),
        ),
    ]
    for message, call in cases:
        with pytest.raises(TypeError) as raised:
            call()
        assert type(raised.value) is TypeError
        assert str(raised.value) == message
    # An integer of NumPy is an integer.
    read = CoordinateChange([[1]], [NumpyIntDenominator(1, 2)])
    assert read.origin_shift().tolist() == [Fraction(1, 2)]


def test_an_object_whose_index_gives_no_int_is_of_the_wrong_type() -> None:
    # An object is an integer where its `__index__` gives an `int` that is no `bool`, as Python's
    # `operator.index` reads it; otherwise it is of the wrong type, as an entry and as a part of a
    # `Fraction` (above).
    change: Any = CoordinateChange
    index = f"{Index.__module__}.Index"
    for value in (2.5, True):
        with pytest.raises(TypeError) as raised:
            change([[Index(value)]], [0])
        assert type(raised.value) is TypeError
        assert str(raised.value) == (
            "CoordinateChange: entry 0 of row 0 of linear must be an int or a Fraction, not "
            f"{index}"
        )
    assert change([[Index(2)]], [0]).linear_part().tolist() == [[2]]


def test_a_fraction_where_none_is_taken_is_of_the_wrong_type_whatever_its_parts() -> None:
    # A `Fraction` where a float or an int is asked is of the wrong type, also where a part lies
    # beyond the crate.
    change: Any = CoordinateChange
    read = "CoordinateChange.read: "
    cases: list[tuple[str, Callable[[], object]]] = [
        (
            read + "entry 0 of row 0 of linear must be a float or an int, not fractions.Fraction",
            lambda: change.read([[Fraction(1, 2**63)]], [0.0]),
        ),
        (
            read + "tolerance must be a float or an int, not fractions.Fraction",
            lambda: change.read([[1.0]], [0.0], tolerance=Fraction(1, 2**63)),
        ),
        (
            "CoordinateChange.identity: dimension must be an int, not fractions.Fraction",
            lambda: change.identity(Fraction(1, 2**63)),
        ),
    ]
    for message, call in cases:
        with pytest.raises(TypeError) as raised:
            call()
        assert type(raised.value) is TypeError
        assert str(raised.value) == message


def test_the_refusals_of_the_crate_are_its_errors() -> None:
    with pytest.raises(symcrys.SingularError) as singular:
        CoordinateChange([[1, 2], [2, 4]], [0, 0])
    assert singular.value.operation == "CoordinateChange"
    assert str(singular.value).startswith("CoordinateChange: ")
    with pytest.raises(symcrys.NotRationalError) as not_rational:
        CoordinateChange.read([[0.123456]], [0.0])
    assert (not_rational.value.entry, not_rational.value.tolerance) == (0.123456, symcrys.EPSILON)
    assert not_rational.value.largest_denominator == 46
    with pytest.raises(symcrys.NotWrittenFractionError) as not_written:
        CoordinateChange.read([[1.0]], [0.123456])
    assert (not_written.value.component, not_written.value.value) == (0, 0.123456)
    # A third rounded to three decimals: one within the tolerance in P, refused as a shift.
    assert CoordinateChange.read([[0.333]], [0.0], tolerance=1e-3).linear_part() == Fraction(1, 3)
    with pytest.raises(symcrys.NotRationalError, match="may be 1/3, rounded, or 333/1000"):
        CoordinateChange.read([[0.333]], [0.0])
    with pytest.raises(symcrys.NotWrittenFractionError, match="may be 1/3, rounded, or 333/1000"):
        CoordinateChange.read([[1.0]], [0.333])
    # The shift of a text as a decimal, by the same rule.
    assert str(CoordinateChange.parse("a,b;0.25,0.3333333333")) == "a,b;1/4,1/3"
    with pytest.raises(symcrys.ParseError, match="0.667 may be 2/3, rounded, or 667/1000"):
        CoordinateChange.parse("a,b;0,0.667")
    with pytest.raises(symcrys.NotFiniteError) as not_finite:
        CoordinateChange.read([[math.inf]], [0.0])
    assert not_finite.value.operation == "CoordinateChange.read"
    with pytest.raises(symcrys.InvalidToleranceError) as invalid:
        CoordinateChange.read([[1.0]], [0.0], tolerance=1.0)
    assert (invalid.value.value, invalid.value.kind) == (1.0, "operations")
    assert invalid.value.bound == symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND
    with pytest.raises(symcrys.OutOfRangeError) as out_of_range:
        CoordinateChange([[Fraction(1, 2)]], [0]).point([1.5e308])
    assert out_of_range.value.operation == "CoordinateChange.point"
    # q = −Qp = −3·2⁶² does not fit.
    with pytest.raises(symcrys.OverflowError) as overflow:
        CoordinateChange([[Fraction(1, 2**62)]], [3]).inverse()
    assert overflow.value.operation == "CoordinateChange.inverse"
    assert str(overflow.value).startswith("CoordinateChange.inverse: ")
