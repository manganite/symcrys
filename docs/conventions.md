# Conventions

Crystallography leaves choices open: which axes a cell has, how a symbol is written, where an origin
lies. This page states the choices of symcrys: the standard it follows, what holds in it, and where
it differs from the standard or goes further. It is an overview. The complete rules, with their
places in the literature or a note that a rule is one of symcrys, are kept with the source code, in
[`docs/process/conventions.md`](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md),
which decides where the two differ.

## The standard

symcrys follows the _International Tables for Crystallography_, in every family of groups and
without an option to choose another convention. What they print, symcrys gives as printed, but for
what is named [below](#where-symcrys-differs-or-goes-further): symbols, settings, the order of the
operations, Wyckoff letters, the choice of the origin.

| Volume                                                 | What symcrys takes from it                                                  |
| ------------------------------------------------------ | --------------------------------------------------------------------------- |
| A, _Space-group symmetry_ (2016)                       | point groups, plane groups, settings, crystal forms, changes of coordinates |
| A, 5th edition (2006)                                  | the generators of the crystal classes, from the tables of the space groups  |
| A1, _Symmetry relations_ (2006)                        | how a change of coordinates is written                                      |
| B, _Reciprocal space_ (2008)                           | the Cartesian axes of a cell                                                |
| C, _Mathematical, physical and chemical tables_ (2006) | the reciprocal basis, zones and angles                                      |
| D, _Physical properties of crystals_ (2013)            | magnetic point groups, property tensors, Voigt's notation                   |
| E, _Subperiodic groups_ (2010)                         | frieze groups                                                               |

Volume A names the groups of one dimension but has no tables of them. There symcrys follows D. B.
Litvin, _Magnetic Space Groups_ (2007), as it does for the components of magnetic moments, in the
plane and on the line too.

## What holds

<!-- The elements `span` before the headings are further addresses of the sections: the
documentation of published packages links them. -->

<span id="keys"></span><span id="symbols"></span>

### Groups and symbols

- **Names of groups.** A group is named by its short Hermann–Mauguin symbol in its family: `-3m` is
  a crystal class, `p2mg` a plane group, `p2mm` a plane group or a frieze group. The same symbol in
  two families names two groups, so a group is always asked of its family. The lattice letter of a
  group of the plane or of a frieze group is a small letter.
- **Magnetic point groups.** All 122 are there: 32 white groups with the symbol of their class
  (`32`), 32 grey groups with `1'` after it (`321'`), and 58 black-and-white groups with primes
  (`4'mm'`). A crystal without magnetic order has a grey group, not a white one.
- **Characters.** The overbar is written `-` before its digit (`-3m`), the prime `'`.
- **Full symbols** have one entry for each set of symmetry directions, with spaces between them:
  `2/m 2/m 2/m`, `3 2 1`, `1 2/m 1`. The entry `1` says that there is no symmetry along the
  directions of a set. Where only the first entry says something, the others are left out (`4`,
  `6/m`), but not in the monoclinic system and in the frieze group `p211` (`p 2 1 1`). A cubic
  symbol leaves out a last `1` (`2 3`).
- **Other notations.** Schoenflies symbols are read and written, Shubnikov symbols only written.

### Classifications

Four classifications are kept apart, since for the trigonal groups they do not agree:

| Classification                 | It classifies         | For the class `-3m`                                      |
| ------------------------------ | --------------------- | -------------------------------------------------------- |
| Crystal system                 | groups                | trigonal                                                 |
| Lattice system                 | lattices              | the class acts on hexagonal and on rhombohedral lattices |
| Crystal family                 | both together         | hexagonal                                                |
| Conventional coordinate system | the axes of a setting | hexagonal or rhombohedral axes                           |

The first three are the same in every setting. The restrictions on a cell, the symmetry directions
of a symbol and the Cartesian axes follow the coordinate system.

The conventional cell of a rhombohedral lattice `hR` is the triple hexagonal cell in obverse
setting.

### Settings

A setting describes a group on given axes and with a given origin. Each group has the settings whose
symbols the International Tables print, numbered from 1; for some of them symcrys derives the
operations ([below](#beyond-the-international-tables)). Setting 1 is the standard setting. A setting
is chosen by its symbol; a symbol that several settings share means the standard setting.

| Groups                                                                     | Settings, in their order          |
| -------------------------------------------------------------------------- | --------------------------------- |
| `2`, `m`, `2/m`                                                            | unique axis b, c, a               |
| `mm2`                                                                      | `mm2`, `2mm`, `m2m`               |
| `-42m`                                                                     | `-42m`, `-4m2`                    |
| `-6m2`                                                                     | `-6m2`, `-62m`                    |
| `3`, `-3`                                                                  | hexagonal axes, rhombohedral axes |
| `32` (and `3m`, `-3m` alike)                                               | `321`, `312`, rhombohedral axes   |
| plane point group `3m`                                                     | `3m1`, `31m`                      |
| plane point group `m`                                                      | `m`, `11m`                        |
| every other crystal class, plane point group, plane group and frieze group | one                               |

A white or grey magnetic group has the settings of its class. A black-and-white group has a setting
for each orientation in which its symbol reads differently, such as `4'mm'` and `4'm'm`, and where
it is trigonal one with rhombohedral axes.

Where the symbol does not tell the axes, the text of a setting adds them after a comma: `3 2,
rhombohedral axes`.

<span id="axes-of-operations"></span><span id="text-form-of-operations"></span><span id="operations-and-their-order"></span>

### Operations

- **What a matrix does.** An operation (W, w) carries the point x to Wx + w. The matrix acts on the
  column of coordinates in the basis of the setting. A face (hkl) is carried by the inverse
  transposed matrix.
- **Text.** An operation is written as the coordinates of the image of x, y, z: `-x+y,-x,z+1/3`. In
  a magnetic group the image of the magnetic moment follows: `-x,y,-z [u,-v,w]`.
- **Order.** The operations of a setting have the order in which the International Tables number
  them. Indices into the list count from 0. A grey group lists the operations of its class first,
  then the same ones with time reversal, and a centred group first those without the centring.
- **Axis and sense.** The axis of a rotation and the normal of a reflection point to the side that
  the Seitz symbol of the International Tables names; the sense of a rotation, positive or negative,
  refers to it. In the plane a positive rotation turns a towards b.
- **Translation part.** It is an exact fraction and is not reduced modulo the lattice.

<span id="text-form-of-changes-of-coordinates"></span>

### Changes of coordinates

A change (P, p) gives the new basis vectors as the columns of P, (a′, b′, c′) = (a, b, c) P, and the
new origin at p, in the old coordinates. It acts on

| Object            | In the new coordinates             |
| ----------------- | ---------------------------------- |
| a point x         | P⁻¹(x − p)                         |
| a direction [uvw] | P⁻¹[uvw]                           |
| a face (hkl)      | (hkl) P                            |
| a metric tensor G | Pᵀ G P                             |
| an operation      | W′ = P⁻¹WP, w′ = P⁻¹(w + (W − 1)p) |

It is written with the basis first and the origin after a semicolon: `a-b,a+b,2c;0,0,1/2`. Other
programs may write the inverse change or the origin first.

<span id="cartesian-frame"></span>

### Cartesian axes and the reciprocal lattice

Tensors and Cartesian matrices refer to right-handed orthonormal axes x, y, z.

| Given                            | Axes                                                                       |
| -------------------------------- | -------------------------------------------------------------------------- |
| a setting                        | x along a, y along b, z along c                                            |
| a setting with hexagonal axes    | x along a, z along c, b at 120° from a                                     |
| a setting with rhombohedral axes | those of the hexagonal cell in obverse setting, z along the threefold axis |
| a cell given by its parameters   | x along a, b in the plane xy with y > 0, z along c\*                       |

In `321` a twofold axis thus lies along x, and in `2` with unique axis b the twofold axis is y. For
a monoclinic or triclinic setting x, y, z stand for a, b, c whatever the angles of the cell, which
do not change the matrices of these groups. A cell with rhombohedral axes given by its parameters
has other Cartesian axes than the setting: x lies along a, and the threefold axis is not z.

The reciprocal basis satisfies **a**ᵢ · **a**ⱼ\* = δᵢⱼ, without the factor 2π that is common in
physics.

<span id="indices"></span>

### Directions and faces

- **Brackets.** `[uvw]` is a lattice direction, `(hkl)` a face or a set of lattice planes. An index
  of two or more digits is set off by commas: `[10,-1,0]`.
- **Hexagonal axes.** Both have three indices. Faces are also written with four, (hkil) with i = −(h
  + k), and directions with the four indices [UVTW], which are not the three with one put in: [100]
  is [2-1-10].
- **Polar directions.** A direction is nonpolar where an operation of the class reverses it, and
  polar otherwise. The nonpolar ones are listed as sets with free letters, equivalent sets together.
  A magnetic point group has those of its class.
- **Zone axis.** The axis of two faces is their cross product in the order given, reduced to the
  smallest integers.

<span id="linear-forms"></span>

### Coordinates with letters

The coordinates of a position or of a symmetry element are written with x, y, z, one letter for each
free parameter: `x,2x,z`, `1/4,y`. The indices of a crystal form are written with h, k, l,
`(h,k,2k-h)`, and a set of directions with u, v, w, `[u,2u,w]`. The numbers in them are integers and
exact fractions.

### Crystal forms

The crystal forms of a class are ordered by Wyckoff position, the general one first, with the names,
the multiplicities and the first faces of the International Tables. Each position has its basic form
and its limiting forms. The type of a form is decided without regard to special ratios of the axes:
a tetragonal dipyramid stays one, also where its faces happen to form an octahedron.

### Wyckoff positions

- **Letters, multiplicities and coordinates** are those of the International Tables, with the
  general position first.
- **Point groups** have positions of points. The origin is a position of its own, `o`, where it is
  the only point that every operation fixes.
- **Site symmetry** is written as an oriented symbol with a dot for each set of directions without
  symmetry: `.m.`, `m2m.`.

### Symmetry elements

An element is given once for all its translates by lattice vectors, or as every translate that meets
a box, with its location written as coordinates: `1/4,y`. A grey group lists each element twice,
without time reversal and with it. An axis or plane that holds both a rotation and a screw rotation,
or both a reflection and a glide reflection, is named after the rotation or the reflection. In a
point group all elements go through the origin.

### Asymmetric units

The asymmetric unit is the printed one, given by its inequalities in the printed order; its vertices
and edges are computed from them. Its text is that of print, `0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y`; a
direction in which it is unbounded is not mentioned.

<span id="groups-of-one-dimension"></span><span id="frieze-groups"></span><span id="plane-groups"></span>

### The plane and the line

- **Plane groups** have one setting each, with the printed origin.
- **Frieze groups** have their translations along a, which is x. A point is taken modulo 1 along x
  and as it is along y.
- **One dimension** has the point groups `1` and `m` and the space groups `p1` and `pm`. The
  reflection and the inversion are the same operation there, and symcrys calls it `m`.

### Magnetic groups

- **Moments** are axial vectors that time reversal turns round. Their components are along a, b, c,
  not along the Cartesian axes. In the plane the moment lies in the plane.
- **Wyckoff positions** of a magnetic point group are those of its class, since time reversal moves
  no point; each also gives the moments that its site symmetry allows.
- **Magnetic groups with translations** are not part of symcrys.

<span id="named-properties"></span>

### Tensors

- **Kinds.** A tensor has a rank from 0 to 4, is polar or axial, is time-even or time-odd, and may
  be symmetric or antisymmetric under the exchange of its own indices.
- **Forms are Cartesian:** they refer to the axes
  [above](#cartesian-axes-and-the-reciprocal-lattice), so that the form can differ from setting to
  setting, as between `321` and `312`.
- **Independent components** are the first ones, in the order xx, xy, xz, yx, … , that do not follow
  from those before them. Printed tables at times choose others for the same form, and write a sum
  of components the other way round.
- **Voigt's notation** numbers the pairs 11, 22, 33, 23, 31, 12 from 1 to 6. The factors of 2 differ
  from quantity to quantity, and the caller passes them; for the piezomagnetic tensor symcrys gives
  the factor of the International Tables.
- **Time-odd tensors** vanish in a grey group. In a white group they have the forms of the time-even
  ones.
- **Named properties** say whether a group allows a tensor: pyroelectric, ferroaxial, gyrotropic and
  piezoelectric for the crystal classes; for the magnetic groups also ferrotoroidic, ferromagnetic,
  magnetoelectric and piezomagnetic. The second-harmonic generation of electric dipoles has the
  tensor of the piezoelectric effect.

## Where symcrys differs or goes further

### Beyond the International Tables

The International Tables have no tables of these; symcrys derives them by the rules of what is
printed:

- **The operations and positions of further settings,** whose symbols alone are printed: the
  monoclinic classes with unique axis a, `2mm` and `m2m` of the class `mm2`, and the settings of the
  black-and-white groups besides the standard one. Their Wyckoff positions keep the letters of the
  setting they come from.
- **Magnetic point groups:** their Wyckoff positions, site-symmetry symbols, allowed moments and
  symmetry elements.
- **The plane point group `11m`,** the point group of the frieze groups `p11m` and `p11g`.
- **One dimension:** the Wyckoff positions and crystal forms of the point groups `1` and `m`.
- **The property ferroaxial,** a term of the recent literature.

### Chosen by symcrys

The International Tables leave these open, or fix them for some groups only:

- **The number of a setting** after the standard one.
- **The Cartesian axes.** They are printed for the tensors of some classes; symcrys extends the same
  axes to every setting. Other works and programs choose others: Birss's _Symmetry and Magnetism_
  sets a twofold axis of `32` along y, which is the setting `312` here, and some works set c of a
  cell along z. Convert before you compare components.
- **The axis of an operation without a setting.** For matrices of your own the first component of
  the axis that is not zero is positive. The axis and the sense can then both be the opposite of the
  printed ones; the operation is the same.
- **The sense of the zone axis** of two faces, which follows their order.
- **The independent components** of a tensor: the first ones.
- **The order of the limiting forms** of a crystal form, of symmetry elements and of the vertices of
  an asymmetric unit.
- **The change from the standard setting** to the operations of a caller, where several changes do
  it. For the point group it is the change of the setting that has these operations, or else the one
  of the smallest cell and, among those, of the shortest basis vectors. For a plane group or a group
  of the line it is the identity or the first matrix of determinant 1 with the entries −1, 0 and 1
  that fits, with the least origin.

### Written or read otherwise

- **The location of a symmetry element** can be written with another point of the same axis or plane
  than in print: `x+1/4,x,1/8` for the printed `x,x-1/4,1/8`.
- **The glide reflection of a frieze group** is written `a x,0`, as in the plane groups, where the
  tables of the frieze groups print `g x,0`.
- **Names in common use** that are not, or no longer, those of the International Tables are read,
  not written: `pmg` for the plane group `p2mg`, `p2` for the frieze group `p211`. A name that the
  International Tables give to another group means that group: `p1m1`, in some books the frieze
  group with its mirror line along the translations, is read as the group with mirror lines across
  them; the former is `p11m`.
- **Sets of nonpolar directions** are written with every letter positive where it first occurs,
  `[2u,u,w]` for the printed [-2u-uw], and in `432` the planes that print gives in two groups stand
  together, since they are equivalent. The printed row of `622` lacks [uv0], which symcrys gives.
- **The symmetry of a crystal form** is written with the symbol of its class, `-6m2` where print has
  `-62m`.
- **Spellings.** Symbols are read as they come out of print, a PDF or LaTeX: `-3m`, `3̄m`,
  `\bar{3}m`.

<span id="groups-of-a-list-of-operations"></span>

### Groups given by their operations

- **Matrices with rounded entries.** The International Tables know exact operations only. symcrys
  closes the operations of a caller into a group within a tolerance and then computes with the exact
  group nearest to them.
- **Orders of rotations.** Besides 1, 2, 3, 4 and 6 a Cartesian group may have rotations of order 5,
  as the icosahedral groups. Such a group has tensor forms and orbits, but no crystal class.
- **The setting** is the first one of the catalogue with the same operations. A group of matrices in
  another orientation has none.

<span id="metric-of-a-cell"></span><span id="points-in-floating-point"></span><span id="bounds"></span>

### Tolerances

Numbers of a caller are compared within a tolerance, which each call takes; the default is 10⁻⁵.
What it measures depends on the object, and so does the number below which it has to lie:

| Object                                         | The tolerance bounds                                                                                   | The tolerance is below |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ---------------------- |
| Cartesian operations; the matrix P of a change | the difference of each entry                                                                           | 0.236                  |
| Cartesian directions                           | the distance of the unit vector from an axis or a plane                                                | 1                      |
| points                                         | the difference of each coordinate, modulo the lattice                                                  | 1/2                    |
| metrics of a cell                              | the change of its lengths and angles by an operation, each entry of RᵀR − 1 for its Cartesian matrix R | 1                      |
| components of a tensor                         | the difference relative to the largest component                                                       | 1                      |

- **A point or direction near several elements** gets the most special one within the tolerance, and
  all its answers are those of the point or direction set onto it.
- **Degenerate cells** are refused whatever the tolerance: those whose volume is at most 10⁻⁶ of the
  product of their edges.
- **Limits.** A group of a caller has at most 240 operations, and one list at most 10⁶ symmetry
  elements.

<span id="fractions-written-to-rounding"></span><span id="translations-written-as-decimals"></span>

### Decimals read as fractions

symcrys computes with exact fractions and reads a decimal as one only where it is clear which is
meant:

| Where                                   | 0.5 | 0.333                                                  | 0.333333333 |
| --------------------------------------- | --- | ------------------------------------------------------ | ----------- |
| the translation part of an operation    | 1/2 | 1/3                                                    | 1/3         |
| the origin of a change of coordinates   | 1/2 | refused: 1/3 or 333/1000?                              | 1/3         |
| the matrix P of a change of coordinates | 1/2 | 1/3 where that lies within the tolerance, else refused | 1/3         |

A decimal in a translation part has to be a multiple of 1/24, given exactly or rounded to three
places or more; any other translation is written as a fraction, `x+1/10`. An origin can be any
fraction; a decimal is read as one with a denominator up to 1000 that lies within 10⁻⁹. An entry of
P is read like a component of the origin, or else as the simplest fraction within the tolerance:
0.666667 is 2/3.
