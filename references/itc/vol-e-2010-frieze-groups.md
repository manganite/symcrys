# ITC Vol. E Part 2: the 7 frieze groups

Source: _International Tables for Crystallography_, Vol. E, 2nd edition (2010), Kopský & Litvin
(eds.), whose pages carry the running head "International Tables for Crystallography (2010).
Vol. E". Part 2 (The frieze-group tables), one page per frieze group, printed pp. 32–38 (frieze
group n on p. 31 + n); Chapter 1.2 (Guide to the use of the subperiodic group tables), Table
1.2.1.3 (p. 6), Table 1.2.5.1(c) (p. 8), Table 1.2.6.4 (p. 14) and Table 1.2.17.1 (p. 22).
Transcribed 2026-12-03 from the page images; every entry checked against print, overbars and
fractions included.

For each frieze group: number, symbol, point group, crystal system and Patterson symmetry from the
headline; the blocks "Origin", "Asymmetric unit", "Symmetry operations" with the Seitz symbol
printed below each operation, "Generators selected" and "Positions": multiplicity, Wyckoff letter,
oriented site symmetry and the coordinates, general position first, in the printed order. Not
transcribed: the diagrams, the reflection conditions, the symmetry of special projections and the
sub- and supergroups.

Transcription conventions: the script lattice symbol 𝓅 of a frieze group is written `p`; a minus
sign before a coordinate or letter is an overbar (`-x` for x̄, `(b-a)` for the setting (bā)); `<=`
is ≤; a subscript is written after `_` (`m_x` for mₓ); the spaces the print sets between the
characters of an oriented site-symmetry symbol (`. m .`) are left out (`.m.`), and so are the thin
spaces between the characters of a Hermann–Mauguin symbol, except in "Origin", where they are kept
as spaces between the positions (`at 2 1 g`). A point group printed in bold, a Laue group, carries
the suffix `(L)`. "Generators selected" leaves out the identity (1) and the lattice translation t(1)
that begin every line in print. The frieze groups have one lattice translation, along a; the
coordinates are taken modulo it, not modulo b.

## Table 1.2.1.3: classification of the frieze groups, p. 6

| Two-dimensional crystal system | Crystallographic point groups | No. of frieze-group types | Restrictions on conventional coordinate system |
|---|---|---|---|
| Oblique | 1, 2 (L) | 2 | None |
| Rectangular | m, 2mm (L) | 5 | γ = 90° |

## Table 1.2.5.1(c): Patterson symmetries of the frieze groups, p. 8

| Laue class | Lattice type | Patterson symmetry (with subperiodic group number) |
|---|---|---|
| 2 | p | p211 (F2) |
| 2mm | p | p2mm (F6) |

## Table 1.2.6.4: distinct Hermann–Mauguin symbols for frieze groups in different settings, p. 14

| Frieze group | (ab) | (b-a) |
|---|---|---|
| F1 | pa1 | pb1 |
| F2 | pa211 | pb211 |
| F3 | pa1m1 | pb11m |
| F4 | pa11m | pb1m1 |
| F5 | pa11g | pb1g1 |
| F6 | pa2mm | pb2mm |
| F7 | pa2mg | pb2gm |

The subscript of the lattice symbol names the basis vector of the lattice translations.

## Table 1.2.17.1: frieze-group symbols, columns 1 and 2, p. 22

| Crystal system | Number | Symbol |
|---|---|---|
| Oblique | 1 | p1 |
| Oblique | 2 | p211 |
| Rectangular | 3 | p1m1 |
| Rectangular | 4 | p11m |
| Rectangular | 5 | p11g |
| Rectangular | 6 | p2mm |
| Rectangular | 7 | p2mg |

## 1 — p1, p. 32
Point group: 1  
System: Oblique  
Patterson symmetry: p2  
Origin: arbitrary  
Asymmetric unit: 0 <= x <= 1  
Symmetry operations: (1) 1  
Seitz symbols: (1|0,0)  
Generators selected: none

| Multiplicity | Letter | Site symmetry | Coordinates |
|---|---|---|---|
| 1 | a | 1 | x,y |

## 2 — p211, p. 33
Point group: 2  
System: Oblique  
Patterson symmetry: p211  
Origin: on 2  
Asymmetric unit: 0 <= x <= 1/2  
Symmetry operations: (1) 1; (2) 2 0,0  
Seitz symbols: (1|0,0); (2|0,0)  
Generators selected: (2)

| Multiplicity | Letter | Site symmetry | Coordinates |
|---|---|---|---|
| 2 | c | 1 | x,y; -x,-y |
| 1 | b | 2 | 1/2,0 |
| 1 | a | 2 | 0,0 |

## 3 — p1m1, p. 34
Point group: m  
System: Rectangular  
Patterson symmetry: p2mm  
Origin: on m  
Asymmetric unit: 0 <= x <= 1/2  
Symmetry operations: (1) 1; (2) m 0,y  
Seitz symbols: (1|0,0); (m_x|0,0)  
Generators selected: (2)

| Multiplicity | Letter | Site symmetry | Coordinates |
|---|---|---|---|
| 2 | c | 1 | x,y; -x,y |
| 1 | b | .m. | 1/2,y |
| 1 | a | .m. | 0,y |

## 4 — p11m, p. 35
Point group: m  
System: Rectangular  
Patterson symmetry: p2mm  
Origin: on m  
Asymmetric unit: 0 <= x <= 1; 0 <= y  
Symmetry operations: (1) 1; (2) m x,0  
Seitz symbols: (1|0,0); (m_y|0,0)  
Generators selected: (2)

| Multiplicity | Letter | Site symmetry | Coordinates |
|---|---|---|---|
| 2 | b | 1 | x,y; x,-y |
| 1 | a | ..m | x,0 |

## 5 — p11g, p. 36
Point group: m  
System: Rectangular  
Patterson symmetry: p2mm  
Origin: on g  
Asymmetric unit: 0 <= x <= 1; 0 <= y  
Symmetry operations: (1) 1; (2) g x,0  
Seitz symbols: (1|0,0); (m_y|1/2,0)  
Generators selected: (2)

| Multiplicity | Letter | Site symmetry | Coordinates |
|---|---|---|---|
| 2 | a | 1 | x,y; x+1/2,-y |

## 6 — p2mm, p. 37
Point group: 2mm  
System: Rectangular  
Patterson symmetry: p2mm  
Origin: at 2 m m  
Asymmetric unit: 0 <= x <= 1/2; 0 <= y  
Symmetry operations: (1) 1; (2) 2 0,0; (3) m 0,y; (4) m x,0  
Seitz symbols: (1|0,0); (2|0,0); (m_x|0,0); (m_y|0,0)  
Generators selected: (2); (3)

| Multiplicity | Letter | Site symmetry | Coordinates |
|---|---|---|---|
| 4 | f | 1 | x,y; -x,-y; -x,y; x,-y |
| 2 | e | .m. | 1/2,y; 1/2,-y |
| 2 | d | .m. | 0,y; 0,-y |
| 2 | c | ..m | x,0; -x,0 |
| 1 | b | 2mm | 1/2,0 |
| 1 | a | 2mm | 0,0 |

## 7 — p2mg, p. 38
Point group: 2mm  
System: Rectangular  
Patterson symmetry: p2mm  
Origin: at 2 1 g  
Asymmetric unit: 0 <= x <= 1/4  
Symmetry operations: (1) 1; (2) 2 0,0; (3) m 1/4,y; (4) g x,0  
Seitz symbols: (1|0,0); (2|0,0); (m_x|1/2,0); (m_y|1/2,0)  
Generators selected: (2); (3)

| Multiplicity | Letter | Site symmetry | Coordinates |
|---|---|---|---|
| 4 | c | 1 | x,y; -x,-y; -x+1/2,y; x+1/2,-y |
| 2 | b | .m. | 1/4,y; 3/4,-y |
| 2 | a | 2.. | 0,0; 1/2,0 |
