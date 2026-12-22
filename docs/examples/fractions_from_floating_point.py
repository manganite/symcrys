"""Which floating-point numbers are read as fractions: origin shifts on the line, on both sides of
the distance 10⁻⁹ and of the denominator 1000, and a third rounded to three decimals."""

from symcrys import CoordinateChange, NotWrittenFractionError

for text in ["0.375", "0.333", "0.3", "0.333333333", "0.33333333", "0.001", "0.000999000999"]:
    try:
        change = CoordinateChange.read([[1.0]], [float(text)])
    except NotWrittenFractionError:
        print(f"{text} is refused")
    else:
        print(f"{text} is {change.origin_shift()[0]}")
