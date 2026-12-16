# ITA Tables 3.6.3.1–3.6.3.2: the operations and general positions of a magnetic space group

Source: _International Tables for Crystallography_, Vol. A, 6th edition (2016), Chapter 3.6 (D. B.
Litvin, "Magnetic subperiodic groups and magnetic space groups"), § 3.6.3, the example of the
magnetic space group 51.14.400 P_2b mma′: Table 3.6.3.1 (the symmetry operations), printed p. 861,
and Table 3.6.3.2 (the general positions), printed p. 862. Transcribed from the printed pages in
this repository, not copied from symcrys.

Transcription conventions: an overbar is a leading minus sign (`-x+1/2` for x̄+1/2, `-u` for ū),
the spaces after the commas of print are left out, and the prime is `'`. A Seitz symbol is written
`{R|t}` with a prime after it where the operation is combined with time reversal, R as in
`vol-a-2016-tables-1.4.2-seitz.md` (`2_{001}`, `m_{100}`, `-1`), the bar inside it escaped as `\|`
in the table. The symbol of an operation is written with its prime and, for a screw rotation, its
vector in parentheses (`2'(1/2,0,0)`); the location as printed. The coordinate triplet is the image
of the point x, y, z and the moment the image of the magnetic moment [u,v,w], both from
Table 3.6.3.2; the other columns from Table 3.6.3.1. The moment of every entry is θ·det(W)·W
applied to [u,v,w], θ = −1 for a primed operation, as checked in the test that reads this file.

## Table 3.6.3.1 and Table 3.6.3.2

| No. | Symbol      | Location  | Seitz symbol             | Coordinate triplet | Moment     |
| --- | ----------- | --------- | ------------------------ | ------------------ | ---------- |
| 1   | 1           |           | {1\|0}                   | x,y,z              | [u,v,w]    |
| 2   | 2           | 1/4,0,z   | {2_{001}\|1/2,0,0}       | -x+1/2,-y,z        | [-u,-v,w]  |
| 3   | 2'          | 0,y,0     | {2_{010}\|0}'            | -x,y,-z            | [u,-v,w]   |
| 4   | 2'(1/2,0,0) | x,0,0     | {2_{100}\|1/2,0,0}'      | x+1/2,-y,-z        | [-u,v,w]   |
| 5   | -1'         | 0,0,0     | {-1\|0}'                 | -x,-y,-z           | [-u,-v,-w] |
| 6   | a'          | x,y,0     | {m_{001}\|1/2,0,0}'      | x+1/2,y,-z         | [u,v,-w]   |
| 7   | m           | x,0,z     | {m_{010}\|0}             | x,-y,z             | [-u,v,-w]  |
| 8   | m           | 1/4,y,z   | {m_{100}\|1/2,0,0}       | -x+1/2,y,z         | [u,-v,-w]  |
