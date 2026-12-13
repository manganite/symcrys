# The groups of one dimension: the 2 point groups and the 2 line groups

Sources:

- _International Tables for Crystallography_, Vol. A, 6th edition (2016), § 2.1.3.16
  (Crystallographic groups in one dimension), printed p. 172.
- D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3 - 1D (One-Dimensional Magnetic Space Group
  Tables), the pages of the groups F of the families 1 and 2, printed "TABLE 3 - 1D -1" (`p1`,
  No. 1.1.1) and "TABLE 3 - 1D -4" (`pm`, No. 2.1.4).

Transcribed 2026-12-07 from the page images; every entry checked against print, overbars and
fractions included. Not transcribed: the diagrams. The magnetic groups of the families (Nos.
1.2.2, 1.3.3, 2.2.5, 2.3.6, 2.4.7) are in `magnetic-space-groups-2007-magnetic-line-groups.md`.

Transcription conventions: the script lattice symbol 𝓅 is written `p`; a minus sign before a
coordinate is an overbar (`-x` for x̄); `<=` is ≤; Litvin's magnetic moment `[u]` after each
coordinate is left out.

## ITA 2016 § 2.1.3.16, p. 172

One crystal family, one crystal system and one Bravais lattice; "No name or common symbol is
required for any of them". Every lattice is primitive, `p`.

Point groups: `1`, `m` (≡ `-1`).

Line groups (one-dimensional space groups): `p1`, `pm` (≡ `p-1`).

- `p1`: one general position, x. Origin arbitrary.
- `pm`: general position x, -x; two special positions, 0 and 1/2, each with site symmetry `m`
  (≡ `-1`). Origin at a reflection point.

## 1.1.1 — p1

Point group: 1
Origin: arbitrary
Asymmetric unit: 0 <= z <= 1 (printed with z)

Symmetry operations:

| No. | Symbol | Operation |
|-----|--------|-----------|
| 1   | 1      | (1\|0,0,0), printed with three components |

Generators selected: (1); t(1)

Positions:

| Multiplicity | Letter | Site symmetry | Coordinates |
|--------------|--------|---------------|-------------|
| 1            | a      | 1             | x           |

## 2.1.4 — pm

Point group: m
Origin: on mirror m
Asymmetric unit: 0 <= x <= 1/2

Symmetry operations:

| No. | Symbol | Operation |
|-----|--------|-----------|
| 1   | 1      | (1\|0)    |
| 2   | m 0    | (m\|0)    |

Generators selected: (1); t(1); (2)

Positions:

| Multiplicity | Letter | Site symmetry | Coordinates |
|--------------|--------|---------------|-------------|
| 2            | c      | 1             | x, -x       |
| 1            | b      | m             | 1/2         |
| 1            | a      | m             | 0           |
