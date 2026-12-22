"""One call and its kinds of errors: the texts of operations are read, and the program reacts to
the kind of each error and to its fields, not to its text."""

import symcrys
from symcrys import NotUnimodularError, ParseError, SymOp

for text in ["x+1/2,-y", "x,w", "x,x", "x+1/99999999999999999999,-y"]:
    try:
        op = SymOp.parse(text, affine=True)
    except ParseError as error:
        print(f"{error.input}: no operation")
    except NotUnimodularError as error:
        print(f"{text}: the determinant is {error.determinant}")
    except symcrys.OverflowError:
        print(f"{text}: a number does not fit")
    else:
        print(f"{text}: the operation {op}")
