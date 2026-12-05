# Conventions

The conventions of the crate: keys, symbols, settings, frames, orders, tolerances and the names of
tensors and their properties, each with its print anchor. They are decided in this repository
(`GUIDE.md` §2) and worded as what holds; where print states no rule, the rule is the crate's and
says so. How a result is computed is in the rustdoc of its item, which cites the section here
that fixes its convention. Where the code does not follow a convention yet, the plan of the work
lists it (`GUIDE.md` §7).

## Sources

| Families                                                    | Print source                                                                 |
| ----------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Point groups, plane groups, space groups                    | ITA, 6th ed. (2016); the space-group tables in the 5th ed. (2006), Part 7     |
| Frieze, rod and layer groups                                | ITC Vol. E, 2nd ed. (2010)                                                   |
| Magnetic point groups                                       | ITC Vol. D, 2nd ed. (2013), Ch. 1.5                                          |
| Property tensors                                            | ITC Vol. D, 2nd ed. (2013), Part 1                                           |
| Magnetic groups of every family                             | ITA 2016 Ch. 3.6, pp. 852–865                                                |
| Tables of magnetic groups with translations; 1D groups      | D. B. Litvin, _Magnetic Group Tables_ (2013); _Magnetic Space Groups_ (2007) |

ITA means Vol. A, 6th edition (2016), unless the 5th edition (2006) is named.

## Keys

- **Crystal classes.** The 32 classes in the order of ITA Table 3.2.3.2 (pp. 745–769), each keyed
  by the short Hermann–Mauguin symbol of its default setting without the `1` that fixes an
  orientation (`32`, `-3m`), as ITC Vol. D Table 1.5.2.3 (pp. 111–112) writes the classes. In
  text an overbar is `-` before its digit (`-6m2`, `m-3m`).
- **Magnetic point groups.** The 122 groups of types I, II and III (ITC Vol. D Table 1.2.6.12,
  p. 66), in the order white, grey, black-and-white. A white group has the key of its class; a
  grey group the key of its class followed by `1'` (`321'`; ITC Vol. D eq. (1.5.2.1), p. 110); a
  black-and-white group the short symbol of ITC Vol. D Table 1.5.2.3, in the order of that table,
  a prime written `'`.
- **Which group a key names** depends on the family it is read in (`GUIDE.md` §5): `32` read as a
  magnetic point group is the white group, and a crystal without magnetic order has the grey group
  `321'` ("Tensors" below).
- **Plane groups** are keyed by the 17 short symbols of ITA Chapter 2.2 (pp. 176–192), in its
  order, the lattice letter lower case (`p2mg`, `c2mm`). **Plane point groups** are keyed by the
  10 symbols of ITA Table 3.2.1.1 (p. 720), in its order (`1`, `2`, `m`, `2mm`, `4`, `4mm`, `3`,
  `3m`, `6`, `6mm`). A plane group's symbol begins with its lattice letter, so the two sets do not
  overlap.
- **Frieze groups** are keyed by the 7 symbols of ITC Vol. E Part 2 (pp. 32–38), in its order.
- **Names of the variants** of a key type: `GUIDE.md` §10.

## Symbols

- **Short and full symbols** of a setting are written from its operations, one position per set
  of symmetry directions of ITA Table 2.1.3.1 (p. 151; positions of the symbol: ITA § 2.1.3.4,
  p. 151). A direction without symmetry has `1` (ITA 5th ed. § 2.2.4.1 (iv), p. 18). The full
  symbol separates its positions by spaces (`2/m 2/m 2/m`, `1 2/m 1`, `p 2 m g`); a monoclinic
  full symbol names the unique axis by its position (ITA § 2.1.3.15, p. 171). Trigonal settings
  with hexagonal axes keep the `1` (`321`, `312`), the setting with rhombohedral axes has none
  (`32`). The full symbol of a plane point group is its symbol with the positions spaced (`3 m 1`,
  `2 m m`): ITA prints no other ("The full Hermann–Mauguin symbol, if different, is given below
  the short symbol", Ch. 3.2, p. 721; Table 3.2.3.1, pp. 742–744, gives none).
- **Schoenflies symbols** as ITA Table 3.2.3.2 prints them, subscripts inline (`C3v`, `D2d`):
  `C3i` for `-3`. They are vocabulary, one per class, and name no orientation.
- **Shubnikov symbols** as ITC Vol. D Table 1.5.2.3 prints them; a grey group as Shubnikov and
  Belov, _Colored Symmetry_ (1964), pp. 113–114, write it (`3:2·1̲`).
- **Reading** is tolerant (`GUIDE.md` §5): every spelling of print and the Schoenflies symbols
  (`C3i` and `S6` alike) are read; the short symbols of International Tables (1952) still in use
  for the plane groups are vocabulary.

## Settings

A setting is one orientation of a group in the basis of its conventional cell that ITC prints
(`GUIDE.md` §2), numbered from 1; setting 1 is the ITC default. It is selected by its ITC symbol,
with its index as a second handle; a symbol several settings share names the default.

| Groups                                   | Settings, in the order of their indices                                                       |
| ---------------------------------------- | ------------------------------------------------------------------------------------------- |
| `2`, `m`, `2/m`                          | unique axis b, c, a                                                                           |
| `mm2`                                    | `mm2`, `2mm`, `m2m`                                                                           |
| `-42m`                                   | `-42m`, `-4m2`                                                                                |
| `-6m2`                                   | `-6m2`, `-62m`                                                                                |
| `3`, `-3`                                | hexagonal axes, rhombohedral axes                                                             |
| `32`, `3m`, `-3m`                        | `321`, `312` (`3m1`, `31m`; `-3m1`, `-31m`), rhombohedral axes                                |
| every other class                        | one                                                                                           |
| white and grey groups                    | those of their class                                                                          |
| black-and-white groups                   | below                                                                                         |
| plane point group `3m`                   | `3m1`, `31m` (ITA Ch. 3.2, p. 721, item (d))                                                 |
| plane point group `m`                    | `m` of ITA; `m` with the reflection x,ȳ ("Frieze groups")                                   |
| every other plane point group, plane and frieze group | one                                                                              |

- The settings ITA Table 3.2.3.2 does not print (`2mm`, `m2m`, monoclinic unique axis a) are the
  printed ones in the bases `cab` and `bca` of ITA Table 1.5.4.4 (pp. 97–98).
- **Generators** are ITA's selected generators of the symmorphic space group of each class in its
  setting, ITA 5th ed. (2006) Part 7 (P1 to Pm-3m; R3, R-3, R32, R3m and R-3m for rhombohedral
  axes), in their order.
- **Black-and-white groups.** The default is the setting of the class in which the short symbol
  of ITC Vol. D Table 1.5.2.3, read along the symmetry directions of ITA Table 2.1.3.1, describes
  the group. The further settings: unique axis b, c and a for a monoclinic group; for an
  orthorhombic one the distinct images of the default under the six orientations of ITA Table
  1.5.4.4 (p. 98), in its column order (the six of `2'm'm`); for a tetragonal one the default
  turned by 45° about c, for a trigonal or hexagonal one by 30°, where the two differ; for a
  trigonal one, last, the default with rhombohedral axes. Each group is given by its class
  setting and the time reversal of each of its generators (`GUIDE.md` §3).

## Operations and their order

- **Order.** From the identity, each generator g extends the group H built so far by the cosets
  gH, g²H, … until a power of g lies in H (ITA § 1.4.3, p. 60, Table 1.4.3.2; § 2.1.3.11 (iv),
  p. 162). This gives the numbering of the general positions of ITA Table 3.2.3.2 for every
  setting it prints, and of Chapter 2.2 for every plane group.
- **Centred plane groups** (`cm`, `c2mm`) list the (0,0)+ set, then the same sequence with the
  centring (1/2, 1/2) added, as ITA prints the (1/2,1/2)+ set.
- **Magnetic point groups.** Operation k of a white or black-and-white group is operation k of its
  class setting, with its time reversal; a grey group lists the operations of its class, then the
  same ones combined with time reversal.
- **Matrices** W act on the coordinates of a point or a lattice direction in the basis of the
  setting: x ↦ Wx + w. A face (hkl) is carried onto W⁻ᵀ(hkl), since Miller indices are
  coordinates in the reciprocal basis.

## Cartesian frame

- **Settings of the catalogue.** x ∥ a, y ∥ b, z ∥ c, but for hexagonal axes x ∥ a, z ∥ c and b
  at 120° from a in the plane z = 0, the cell of edges a = c = 1; rhombohedral axes are the
  obverse ones of that hexagonal cell (ITA Table 1.5.1.1, p. 78): a_R = (2a + b + c)/3,
  b_R = (−a + b + c)/3, c_R = (−a − 2b + c)/3. The Cartesian operations are R = B·W·B⁻¹ with B the
  basis of the setting in this frame. The operations of a monoclinic or triclinic class are taken
  with a, b, c along x, y, z.
- **The cell of a crystal** from its parameters: a along x, b in the xy plane with y > 0, c
  towards +z, so that z ∥ c*. A cell of the plane: a along x, b at the angle γ from it with
  y > 0. Where a setting has a frame of its own (above), the two agree.
- **The reciprocal basis** has a_i · a*_j = δ_ij, without a factor 2π. The angle of two planes is
  that of their normals.
- **An application** whose frame differs converts in the application (`GUIDE.md` §2).

## Axes of operations

- **Operations of a setting.** The axis of a rotation or rotoinversion, and the normal of a
  reflection, carry the sign of its Seitz symbol (ITA § 1.4.2, Tables 1.4.2.1–1.4.2.5,
  pp. 52–53); the sense of a rotation of order 3 or more refers to that axis. In the plane the
  normal of a reflection line is the shortest integer vector along the image of W − I with its
  first non-zero component positive, which gives every printed Seitz symbol of the plane (`m10`,
  `m12`, `m1-1`; Tables 1.4.2.4, 1.4.2.5, p. 53). In a hexagonal basis it is no perpendicular to
  the line: the line along [10] has the normal [12].
- **Cartesian operations of a caller.** Without a lattice there is no Seitz symbol; the axis is a
  unit vector whose first component of magnitude at least the tolerance (at least `EPSILON`), in
  the order x, y, z, is positive, and the sense refers to it. This rule is the crate's.

## Indices

- **Hexagonal axes.** Planes and directions have three indices (hkl), [uvw]. Four indices are
  (hkil) with i = −(h + k), and [UVTW] with U = (2u − v)/3, V = (2v − u)/3, T = −(U + V), W = w,
  scaled to the smallest integers, and back u = U − T, v = V − T, w = W, reduced (Frank,
  _Acta Cryst._ **18**, 862 (1965), Eqs. (18)–(22), p. 864; ITA gives the four indices of planes
  only, Ch. 2.1, p. 165). The faces of the Wyckoff positions and crystal forms of a setting with
  hexagonal axes are written with four indices, as ITA Table 3.2.3.2 prints them.
- **The zone axis** of two planes is the cross product h₁ × h₂, reduced (zone law
  hu + kv + lw = 0); its sign follows the order of the planes.

## Changes of coordinates

- A change (P, p) as ITA § 1.5.1.3 (p. 83) defines it: (a′, b′, c′) = (a, b, c)·P, the new origin
  at p in the old coordinates. Points x′ = P⁻¹(x − p), directions P⁻¹[uvw], Miller indices
  (hkl)P, the metric PᵀGP, operations W′ = P⁻¹WP, w′ = P⁻¹(w + (W − I)p) (§ 1.5.2, pp. 83–85).
  det P may be negative.
- **Cells of a lattice** are named as ITA Table 1.5.1.1 (pp. 77–80) names them; the Bravais
  lattices by their symbols (ITA Table 1.3.4.1, p. 39; the plane: Table 2.1.1.1, p. 143). The
  first cell of each kind is convention data, as ITA defines it; the others follow by rules
  (rustdoc of `cell_transformation`). The three monoclinic cells of an `hR` lattice with one
  centring, C₁–C₃ and A₁–A₃, are numbered by their unique axis, not as cell choices: they are equally centred, their unique axes the three
  twofold axes of the lattice (ITA Figs. 1.5.1.9, 1.5.1.10, p. 80), where a cell choice of a
  monoclinic lattice keeps the unique axis and changes the centring.

## Fractions written to rounding

A number given in floating point is the fraction it is written to rounding when it lies within
10⁻⁹ of a fraction with a denominator of at most 1000 (2/3 written to ten digits is 2/3).

## Tolerances

Every comparison of numbers of a caller takes a tolerance of the kind of object it compares, in
the metric of that kind; two objects count as equal when they differ by less than the tolerance.
A tolerance is finite, above 0 and below the bound of its kind. The default is `EPSILON` = 10⁻⁵:
operations rounded to six decimals pass with it in any orientation.

| Kind            | Metric                                                        | Bound | Reason of the bound                                                                          |
| --------------- | ------------------------------------------------------------- | ----- | -------------------------------------------------------------------------------------------- |
| `Operations`    | per matrix entry                                              | 0.1   | two operations of a crystallographic point group differ by at least √2/3 ≈ 0.47 in an entry |
| `Directions`    | Euclidean distance of the unit vector to the symmetry element | 1     | two unit vectors are at most 2 apart                                                         |
| `Points`        | per coordinate in the lattice basis, modulo the lattice       | 1/2   | two points modulo the lattice are at most 1/2 apart per coordinate                           |
| `Metric`        | per entry of RᵀR − 1 for R = B·W·B⁻¹ ("Metric of a cell")     | 1     |                                                                                              |
| `IndexSymmetry` | per component of a tensor, relative to its largest component  | 1     |                                                                                              |

- **A caller's Cartesian operations** are checked for orthogonality, closed into a group within
  the tolerance, and replaced by the exact group nearest to them, which every analysis of them
  uses (site symmetry, orbits, identification, tensor forms).
- **Points of the plane** are compared per coordinate modulo the lattice: of a plane group
  modulo ℤ², of a frieze group x modulo 1 and y as it is.

## Metric of a cell

The operations of a list that keep the metric of a cell are those whose integer matrix W has
WᵀGW = G within the tolerance, measured in the Cartesian frame: the largest entry of |RᵀR − 1| for
R = B·W·B⁻¹, so that neither the unit of the lengths nor the basis in which the cell is given
matters. Where a basis is given with a group (the Wyckoff distances of the plane), every operation
of the group must keep its metric in this measure.

## Site symmetry and Wyckoff positions of the point groups

- **Wyckoff positions for directions** as ITA Table 3.2.3.2 (pp. 745–769) prints them (§ 3.2.1.2.2,
  p. 722: the directions whose site symmetries are conjugate): the general position first, then
  the letters downwards. The point at the origin (letter o) is not a direction and is left out.
- **Letters** run by multiplicity, then by the number of free parameters. Print states no rule
  beyond these (the letter "is merely a coding scheme", ITA § 2.1.3.11 (ii), p. 162;
  § 3.2.1.2.3, p. 727); where they do not decide, the order is convention data (`LETTER_ORDER`).
- **First representatives.** The first coordinate triplet of a position is the element of its
  orbit first by the rule of the crate: by the reduced echelon form, the smallest greatest
  coefficient, then the fewest negative coefficients, the fewest non-zero ones, the earliest
  pivots, the greatest coefficients in reading order; the first face likewise, with hexagonal or
  rhombohedral axes by the smallest greatest coefficient, then the greatest coefficients in
  reading order. Where ITA prints another element, the choice is convention data
  (`FIRST_POINT_EXCEPTIONS`, `FIRST_FACE_EXCEPTIONS`).
- **Settings ITA does not print** (`2mm`, `m2m`, monoclinic unique axis a) have the positions of
  the setting they are derived from carried into their frame, each with the letter it has there.
- **A Cartesian direction** within a tolerance lies on the most special symmetry element of the
  group nearer to it than the tolerance (the fixed space of the most operations: a rotation axis,
  a mirror plane, the whole space), of equally special ones the nearest; its site symmetry and
  orbit are those of the direction set onto it, and its Wyckoff position is the one whose site
  symmetry is conjugate to it.

## Crystal forms

- **Kinds.** The 47 kinds of crystal forms of ITA Table 3.2.1.3 (pp. 724–726) are vocabulary: a
  key, the first of the usual English names in lower case with its words joined by `-`
  (`pedion`, `tetragonal-prism`, `rhomb-dodecahedron`), the names, the number of faces and the
  eigensymmetry. The eigensymmetry is the crystal class it is, written as its key (`-6m2` where
  ITA prints `-62m`), and `∞m`, `∞/mm` for the pedion and the pinacoid. Where the number of faces
  and the eigensymmetry do not tell two kinds apart, the geometry each name states does (the
  rotation about the normal of a mirror through a face; for the cubic forms on (hhl) the
  condition |h| < |l| or |h| > |l|).
- **Forms of a class** as ITA Table 3.2.3.2 prints them: by Wyckoff position; for each its basic
  form (for the cubic faces (hhl) two, |h| < |l| first), then its limiting forms (§ 3.2.1.2.2,
  p. 723). ITA states no order of the limiting forms; the crate's: more free indices first, then
  the faces parallel to c, then by the letter of their position in the holohedry, descending.
  Where ITA departs from it (32: the trigonal dipyramid before the rhombohedron) and where ITA
  prints another first face of a limiting form than the rule of the first faces gives (32, 3m and
  -3m with rhombohedral axes), the choice is convention data (`LIMITING_ORDER`,
  `FIRST_LIMITING_FACES`).
- **Edge forms of the plane point groups** as ITA Table 3.2.3.1 (pp. 742–744) prints them: the
  positions are those of the symmorphic plane group of the setting that consist of lines through
  the origin, with their letters counted from a; the first edge of a special position is, of the
  edges fixed by the stabiliser of one of its directions, the one with h ≥ 0, k ≥ 0 and the
  greatest h (`1,0` before `0,1`), a rule of the crate; the ten kinds, from `single-edge` to
  `dihexagon`, are vocabulary.

## Point group of a list of operations

- **The setting** of a caller's Cartesian group is the setting of the catalogue whose operations,
  in the frame of "Cartesian frame", it equals within the tolerance; a group in another
  orientation has none. `1` and `-1` have no orientation and always setting 1.
- **The plane point group** of a caller's operations of the plane is the one their linear parts
  form, with the setting whose matrices they are, in any basis of the lattice.
- **The plane group** of a caller's operations is read in a conventional cell of their lattice
  (ITA Table 2.1.1.1, p. 143), independently of the origin, from the point group, the centring and,
  per direction of mirror lines, whether a reflection is among the operations or only glide
  reflections. Its setting is given where the operations are those of the catalogue modulo ℤ²;
  the change from the catalogue onto them has P the identity or, for a rectangular group with its
  axes exchanged, the quarter turn (a′, b′) = (b, −a), and p the least origin in [0, 1)², by x,
  then by y, of those that P admits. The choice of P and p is the crate's.

## Plane groups

- **Wyckoff positions** as ITA Chapter 2.2 prints them. The letters run by multiplicity (ITA
  § 1.4.4.2, p. 63), then points before lines; among points by the point of the orbit lowest by x,
  then y (coordinates in [0, 1)); among lines by the least key of a line over the orbit: the free
  parameter (x before y), the direction (fewer non-zero components, smaller components, fewer
  minus signs), the constant. ITA states no rule beyond the multiplicity (its letters follow the
  order of its data file, § 2.1.4, p. 173); this rule, the crate's, gives its letters.
- **First representatives.** Of a point position the point of the orbit lowest by y, then x, its
  coordinates in (−1/2, 1/2]; of a line position the least line of the orbit by the key above,
  written with the parameter named after the first non-zero component of its direction (`x,-x`,
  `1/2,y`, `x,x+1/2`). ITA typed its first representatives by hand (§ 2.1.4, p. 173); the two of
  `c2mm` it chose otherwise are convention data (`0,1/2` and `1/4,1/4`). The further coordinates
  are the images of the first under the operations of the (0,0)+ set in their order, an image
  left out that repeats one before it modulo the lattice and the centring (§ 2.1.3.11 (iv),
  p. 162).
- **Oriented site-symmetry symbols** are read along the symmetry directions of ITA Table 2.1.3.1
  (p. 151) by ITA's rule (§ 2.1.3.12, p. 163).
- **Symmetry elements** as ITA describes them: each once modulo the lattice and the centring,
  every rotation point in [0, 1)² with the highest n of a rotation about it (ITA Table 2.1.2.1,
  p. 145), every mirror and glide line located by the point where it meets y = 0 (x = 0 for a line
  along a), of its translates the one with that point in [0, 1) nearest to 0; a glide line carries
  the glide vector s·d along its direction d with 0 < s < 1. In a box they are all the translates
  that meet it, boundary included. The order of the list: rotation points by descending n, then by
  y and x; lines by direction, then by the coordinate of their point that is not 0, mirror before
  glide. Locations and the order are the crate's.
- **The asymmetric unit** is ITA's printed block "Asymmetric unit" as convention data: its
  inequalities in printed order, each with integer coefficients without a common factor.

## Points of the plane

- **A point in floating point** is set onto the most special Wyckoff position (the smallest
  multiplicity) within the tolerance, of those of equal multiplicity the nearest, and of those
  equally near the one whose point it is set onto is least, modulo the lattice, by x, then by y;
  its site symmetry and orbit are those of the point set there, so that the three answers agree.
  The tie rule is the crate's; print does not settle it. A caller's group sets the point onto its
  most special symmetry element (a rotation point or a mirror line) by the same rule.
- **Setting onto an element** without a basis is one projection: onto a rotation point its
  coordinates; onto a line parallel to an axis its fixed coordinate, the other one the caller's;
  onto another line both coordinates move by the same amount.
- **Wyckoff distances** give, for every position in ITA's order, the nearest point of its point
  set (its coordinates with every centring and lattice translation) and the distance to it, per
  coordinate modulo the lattice without a basis and Euclidean in the metric of a basis with one;
  of points equally near the least, by x, then by y, a rule of the crate.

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
  points per period a. The rules of "Plane groups" and "Points of the plane" hold with y kept as
  it is: points in floating point are set onto the most special Wyckoff position within the
  tolerance, of those of equal multiplicity the nearest, and of those equally near the one whose
  point it is set onto is least, by x, then by y.
- **Wyckoff distances** are measured as in the plane: per coordinate, to a point the larger of the
  two coordinate differences and to a line the amount by which both coordinates move at once onto
  it (along an axis, the one that moves), x modulo 1 and y as it is; in a basis (a, b), which the
  operations of the group must keep, Euclidean in its metric; of points equally near, the least, by
  x, then by y.

## Tensors

- **Kind of a tensor.** A rank from 0 to 4; polar (transforms with R) or axial (with det(R)·R);
  for a magnetic point group time-even or time-odd (the terms of ITC Vol. D: a time-odd tensor
  changes sign under an operation combined with time reversal); and its index symmetry, the symmetry under
  permutations of its own indices, named by what it is, with its Jahn symbol as Gallego et al.
  (_Acta Cryst._ A75, 438 (2019), pp. 439–440) write it. Their names in text: `polar`, `axial`;
  `even`, `odd`; `none`, `symmetric-first-pair`, `symmetric-last-pair` (rank 2 or more; at rank 2
  both a symmetric tensor), `symmetric-pairs` (rank 4, both pairs symmetric, not interchangeable),
  `symmetric-pairs-exchangeable` (rank 4, the pairs interchangeable too), `antisymmetric`
  (rank 2), `totally-symmetric` (rank 2 or more). The crystal classes take time-even tensors only.
- **Components** are numbered by the flat index i₁·3ⁿ⁻¹ + … + iₙ with x, y, z = 0, 1, 2, the first
  index varying slowest (xyz of rank 3 is 5).
- **A form** is the space of allowed tensors as the rows of a basis in reduced row echelon form,
  one row per free parameter. The parameter of a row is its pivot, the lowest component that is
  independent of those before it. This rule is the crate's: the tables of ITC Vol. D name the
  components of a form by other criteria, sometimes others for the same space (Λ₂₂ where the rule
  gives xxy); the space, the number of parameters and every relation between components are the
  same. A form is Cartesian, so it depends on the setting.
- **Numbers.** An entry of a form within 10⁻⁹ of a multiple of 1/12 is that multiple, so that the
  forms of the point groups in their settings come out exact. A pivot of a form of the catalogue
  is at least 10⁻⁷; for a caller's operations the pivot threshold starts at ten times their
  deviation from the group made exact (at least 10⁻⁷) and is lowered tenfold, then raised to
  10⁻², until the pivots are as many as the invariant tensors have dimensions.
- **Voigt's notation** as ITC Vol. D § 1.1.4.10 (pp. 24–27) defines it: a symmetric pair ij
  becomes α = 1 … 6 for 11, 22, 33, 23, 31, 12 (eq. (1.1.4.6)). ITC fixes the factor of the
  components α = 4, 5, 6 per quantity, 2 (the strain, d, Λ, s, Q) or 1 (the stress, e, c, p), so
  the caller gives one factor per pair. A named property gives ITC's factors where they are
  unique: the piezomagnetic Λ `[2]` (eq. (1.5.7.4), p. 134); the piezoelectric tensor has none,
  since it is also the susceptibility of second-harmonic generation, which ITC contracts without
  the factor 2 (§ 1.7.2.2.1.3, p. 185, eq. (1.7.2.41)).
- **Time reversal.** A grey group contains time reversal, so its time-odd tensors vanish and its
  time-even forms are those of its class: it is the group of a crystal without magnetic order. A
  white group has no operation with time reversal, so its time-odd forms equal its time-even
  ones: it is a group of a magnetically ordered crystal, as the black-and-white groups are (Birss,
  _Symmetry and Magnetism_ (1966), pp. 84, 102; Litvin, _Acta Cryst._ A**64**, 419 (2008), p. 419;
  Paufler, _Physikalische Kristallographie_ (1986), § 4.3.2, pp. 60–62).

### Named properties

A property that a group has if and only if a tensor of a certain kind does not vanish is named
(`GUIDE.md` §5). The crystal classes have the four time-even properties, the magnetic point groups
all eight, in this order; the rustdoc of each cites the print source of its definition and of the
groups that have it:

| Name              | Tensor                                 | Property                                             |
| ----------------- | -------------------------------------- | ---------------------------------------------------- |
| `pyroelectric`    | rank 1, polar, even                    | spontaneous polarization                             |
| `ferroaxial`      | rank 1, axial, even                    | the axial toroidal moment                            |
| `piezoelectric`   | rank 3, polar, even, symmetric in j, k | P_i = d_ijk T_jk                                     |
| `gyrotropic`      | rank 2, axial, even, symmetric         | optical activity: the gyration tensor g_ij           |
| `ferromagnetic`   | rank 1, axial, odd                     | spontaneous magnetization (also ferri-, weak ferro-) |
| `ferrotoroidic`   | rank 1, polar, odd                     | spontaneous toroidal moment                          |
| `magnetoelectric` | rank 2, axial, odd                     | linear magnetoelectric effect, P_i = α_ij H_j        |
| `piezomagnetic`   | rank 3, axial, odd, symmetric in j, k  | M_i = Λ_ijk T_jk                                     |

- **Names** follow the terms of print: ITC Vol. D for the time-odd properties and for
  `gyrotropic` (ITA Table 3.2.2.1 titles the same classes "optical activity"), ITA and ITC Vol. D
  for `pyroelectric` and `piezoelectric`. `ferroaxial`, not a term of ITC, is the name of Hlinka,
  Privratska, Ondrejkovic & Janovec, _Phys. Rev. Lett._ **116**, 177602 (2016); Gallego et al.
  (2019, p. 440) call the vector the axial toroidal moment. "axial" alone already names a kind of
  tensor. Each kind of tensor has one name: second-harmonic generation has the tensor of
  `piezoelectric`.
- **Order.** The time-even properties first, those of the crystal classes, then the time-odd
  ones; within each, the order of the table. The index symmetries are listed in the order of
  "Tensors" above. These orders are the crate's.

## Magnetic groups

- **Point groups** carry the symbols of ITC Vol. D Table 1.5.2.3 (pp. 111–112).
- **Groups with translations.** ITA 2016 Ch. 3.6 gives the Opechowski–Guccione symbols, built on
  the family group F (§ 3.6.2.2.4, pp. 854–855), and compares the Belov–Neronova–Smirnova symbols,
  built on the unitary subgroup D for the groups of type IV (§ 3.6.4). The crate has no family of
  magnetic groups with translations and no convention for their symbols.
