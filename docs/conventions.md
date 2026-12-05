# Conventions

The conventions of the crate: frames, settings, symbols, keys and tolerances, each with its print
anchor. They are decided in this repository (`GUIDE.md` §2) and worded as what holds. A convention
the crate takes over from its predecessor symcrys is restated here, anchored in print; until it is,
symcrys's `docs/conventions.md` at the version of `tests/pins/SOURCE.md` holds for its
crystallographic content.

## Sources

| Families                                                    | Print source                                                                 |
| ----------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Point groups, plane groups, space groups                    | ITA, 6th ed. (2016); the space-group tables in the 5th ed. (2006), Part 7     |
| Frieze, rod and layer groups                                | ITC Vol. E, 2nd ed. (2010)                                                   |
| Magnetic point groups, property tensors                     | ITC Vol. D, 2nd ed. (2013), Ch. 1.5 and Part 1                               |
| Magnetic groups with translations; groups of one dimension | D. B. Litvin, _Magnetic Space Groups_ (2007), following the format of ITC    |

## Frieze groups

ITC Vol. E, 2nd ed. (2010), Part 2, pp. 32–38. One setting per group, (ab): the lattice
translations are ℤa, a along x. The symbols, origins, Wyckoff positions and asymmetric units are
those printed there.

- **Point group.** The point group of a frieze group is a plane point group (Vol. E Table 1.2.1.3,
  p. 6: 1, 2, m, 2mm) in the setting whose operations are its linear parts. The plane point group
  `m` has, besides its setting of ITA with the reflection x̄,y (that of `p1m1`, Vol. E p. 34), a
  setting with the reflection x,ȳ, that of `p11m` and `p11g` (pp. 35–36). The linear parts of
  `p2mm` and `p2mg` (pp. 37–38) are the setting of `2mm` of ITA.
- **Points.** A point is taken modulo ℤa: x modulo 1, y as it is, and a multiplicity counts the
  points per period a.
- **Points in floating point** are set onto the most special Wyckoff position within the tolerance,
  of those of equal multiplicity the nearest, and of those equally near the one whose point it is
  set onto is least, by x, then by y; the tolerance is taken per coordinate in units of a and b, the
  distance along a modulo 1 and along b as it is.
- **Wyckoff distances** are measured as in the plane: per coordinate, to a point the larger of the
  two coordinate differences and to a line the amount by which both coordinates move at once onto
  it (along an axis, the one that moves), x modulo 1 and y as it is; in a basis (a, b), which the
  operations of the group must keep, Euclidean in its metric; of points equally near, the least, by
  x, then by y.

## Magnetic groups

- **Point groups** carry the symbols of ITC Vol. D Table 1.5.2.3 (pp. 111–112).
- **Groups with translations.** Two notations exist for the groups of type IV, the
  Opechowski–Guccione symbols (built on the family group F; Litvin 2007, § 1.3.2) and the
  Belov–Neronova–Smirnova symbols (built on the unitary subgroup D; Litvin 2007, § 1.5). The choice
  is made before the first family of magnetic groups with translations is added.
