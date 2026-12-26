# Conventions

The complete conventions of the crate, for its development: keys, symbols, settings, frames, orders,
tolerances and the names of tensors and their properties, each with its print anchor. They are
decided in this repository (`GUIDE.md` §2) and worded as what holds; where print states no rule, the
rule is the crate's and says so. The overview for users is the page
[Conventions](../conventions.md) of the site, without the anchors; where the two differ, this text
holds. What a result is, is in the rustdoc of its item. Where the code does not follow a
convention yet, an issue or the epic of a plan lists it (`GUIDE.md` §7).

## Sources

| Subject                                                     | Print source                                                                 |
| ----------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Point groups, plane groups, space groups                    | ITA, 6th ed. (2016); the space-group tables in the 5th ed. (2006), Part 7     |
| Frieze, rod and layer groups                                | ITC Vol. E, 2nd ed. (2010)                                                   |
| Magnetic point groups                                       | ITC Vol. D, 2nd ed. (2013), Ch. 1.5                                          |
| Property tensors                                            | ITC Vol. D, 2nd ed. (2013), Part 1                                           |
| Magnetic groups of every family                             | ITA 2016 Ch. 3.6, pp. 852–865                                                |
| Tables of magnetic groups with translations; 1D groups      | D. B. Litvin, _Magnetic Group Tables_ (2013); _Magnetic Space Groups_ (2007) |
| Geometry of lattices (reciprocal basis, zones, angles)      | ITC Vol. C (2006), Ch. 1.1                                                   |
| The Cartesian system of a cell                              | ITC Vol. B, 3rd ed. (2008), Ch. 1.1                                          |

ITA means Vol. A, 6th edition (2016), unless the 5th edition (2006) is named.

## Keys

- **Crystal classes.** The 32 classes in the order of ITA Table 3.2.3.2 (pp. 745–769), each keyed
  by the short Hermann–Mauguin symbol of its standard setting without the `1` that fixes an
  orientation (`32`, `-3m`), as ITC Vol. D Table 1.5.2.3 (pp. 111–112) writes the classes. In
  text an overbar is `-` before its digit (`-6m2`, `m-3m`), a spelling of the crate.
- **Magnetic point groups.** The 122 groups of types I, II and III (ITC Vol. D Table 1.2.6.12,
  p. 66), in the order white, grey, black-and-white, an order of the crate. A white group has the
  key of its class; a grey group the key of its class followed by `1'` (`321'`; ITC Vol. D
  eq. (1.5.2.1), p. 110); a black-and-white group the short symbol of ITC Vol. D Table 1.5.2.3, in
  the order of that table, a prime written `'`.
- **Which group a key names** depends on the family it is read in (`GUIDE.md` §5): `32` read as a
  magnetic point group is the white group, and a crystal without magnetic order has the grey group
  `321'` ("Tensors" below).
- **Plane groups** are keyed by the 17 short symbols of ITA Chapter 2.2 (pp. 176–192), in its
  order, the lattice letter lower case (`p2mg`, `c2mm`). **Plane point groups** are keyed by the
  10 symbols of ITA Table 3.2.1.1 (p. 720), in its order (`1`, `2`, `m`, `2mm`, `4`, `4mm`, `3`,
  `3m`, `6`, `6mm`). A plane group's symbol begins with its lattice letter, so the two sets do not
  overlap.
- **Frieze groups** are keyed by the 7 symbols of ITC Vol. E Part 2 (pp. 32–38), in its order.
- **Groups of one dimension.** The point groups are keyed by `1` and `m`, the line groups (the
  space groups of one dimension) by `p1` and `pm`, as ITA § 2.1.3.16 (p. 172) names them, in that
  order. A line group has the number of its family in Litvin (2007), Table 3-1D (1.1.1 and
  2.1.4): 1 and 2.
- **Lattice systems of the plane.** ITA counts four (§ 1.3.4.4.2, p. 39) and names them in no
  table of their own; in the plane the crystal families coincide with the crystal systems (ITA
  § 1.3.4.4.4, p. 40). They are oblique, rectangular, square and hexagonal, the names under which
  ITA Table 1.3.3.1 (p. 29, column "Lattice") classifies the lattices of the plane by their
  Bravais groups 2, 2mm, 4mm and 6mm, and ITC Vol. E (2010) Table 1.2.1.1 (p. 6, column
  "Two-dimensional Bravais system", Bravais systems being the former name of lattice systems, ITA
  p. 39) the two-dimensional lattices of the layer groups. ITA Table 3.1.1.1 (a) (p. 699) gives
  the crystal family of each lattice point group of the plane. Each crystal system of the plane
  belongs to the lattice system of its name. One dimension has one crystal family, one crystal
  system and one Bravais lattice, which need no name (ITA § 2.1.3.16, p. 172), and so one lattice
  system, which has no type.
- **Names of the variants** of a key type: `GUIDE.md` §5.

## Classifications

ITA classifies groups and lattices in several ways. The crate keeps four of them apart and uses each
for its own questions.

| Classification                 | Of what                                    | Depends on the setting | The class `-3m`                                       |
| ------------------------------ | ------------------------------------------ | ---------------------- | ----------------------------------------------------- |
| Crystal system                 | a point group                              | no                     | trigonal                                              |
| Conventional coordinate system | a setting                                  | yes                    | hexagonal axes (settings 1, 2), rhombohedral axes (3) |
| Lattice system                 | a lattice                                  | no                     | acts on the lattices of hP and of hR                  |
| Crystal family                 | crystal systems and lattice systems joined | no                     | hexagonal                                             |

The symmetry of a group leads to its crystal class and its crystal system. Its lattice leads to its
Bravais lattice and its lattice system. The two branches meet in the crystal family (D.
Schwarzenbach, _Kristallographie_ (2001), Bild 2.35, p. 88).

- **Crystal system** (`CrystalSystem`, `PlaneCrystalSystem`). It joins the geometric crystal
  classes that act on the same Bravais types of lattices (ITA § 1.3.4.4.3 and Table 1.3.4.2, p.
  39). It is the same in every setting of a group, and a group with translations has that of its
  point group. The crate decides by it what ITA gives per crystal system: the conventions of
  symbols, the site-symmetry symbols of the monoclinic system without orientation, and the order of
  faces.
- **Conventional coordinate system**. Each crystal family has one kind, and the hexagonal crystal
  family of space has two, hexagonal and rhombohedral axes (ITA Table 2.1.1.1, p. 143; § 2.1.1.2,
  p. 144: "all space groups within a crystal family are referred to the same kind of conventional
  coordinate system, with the exception of the hexagonal crystal family in three dimensions. Here,
  two kinds of coordinate systems are used, the hexagonal and the rhombohedral systems"). A setting
  of a trigonal class has hexagonal or rhombohedral axes (`Setting::axes`, `AxialSystem`); every
  other setting has the one coordinate system of its crystal family. A group with translations has
  the coordinate system of its point group; for the frieze groups ITC Vol. E Table 1.2.1.3 (p. 6)
  gives the restrictions on the coordinate system by crystal system, oblique or rectangular.
  Four questions of a setting depend on its coordinate system: the symmetry directions of its
  symbols ("Symbols"), the restrictions on the parameters of its cell, its Cartesian basis
  ("Cartesian frame") and the Bravais–Miller indices of hexagonal axes ("Crystal forms"). Each
  crystal system has its kind of basis, whose metric its symmetry fixes (Schwarzenbach p. 61 and
  Tab. 2.9, p. 62). The symmetry directions refer to it (p. 63 and Tab. 2.10, p. 64), and so do the
  Bravais–Miller indices (§ 2.9, p. 91).
- **Restrictions on a cell** (`CellRestrictions`). The restrictions on the parameters of the
  conventional cell and the parameters to be determined are those of ITA Table 2.1.1.1 (p. 143), in
  the coordinate system of the setting. The angle to be determined of a monoclinic cell and γ of an
  oblique cell of the plane are by convention not acute (its footnote §); the angles of a triclinic
  cell and α of rhombohedral axes have no such mark. The table lists the settings with unique axis b
  and c; those with unique axis a have the restrictions alike, a rule of the crate.
- **Lattice system** (`LatticeSystem`, `PlaneLatticeSystem`). It joins the Bravais lattices of one
  holohedry (ITA § 1.3.4.4.2 and Table 1.3.4.1, p. 39). It is a property of a lattice, the same on
  whatever axes the lattice is described: a lattice hR on hexagonal axes is rhombohedral (ITA
  § 2.1.1.2, p. 144). `CrystalClass::lattice_systems` lists the lattice systems on whose lattices
  a class acts: hexagonal and rhombohedral for a trigonal class (Schwarzenbach Tab. 2.14, p. 72).
  Their holohedries give the holohedry of the crystal forms ("Crystal forms").
- **Crystal family** (`CrystalFamily`, `PlaneCrystalFamily`). It is the smallest classification
  made of whole crystal systems and whole lattice systems: crystal systems are joined where their
  groups share a lattice system (ITA § 1.3.4.4.4, p. 40). The hexagonal crystal family of space
  joins the trigonal crystal system, on hP and hR, and the hexagonal one, on hP; every other crystal
  family is one crystal system.
- **Text forms.** A crystal system, crystal family or lattice system is written by the first name
  that print gives it, in lower case (`trigonal`, `rhombohedral`, `oblique`). It is read as every
  name is ("Names of the vocabulary"), and so is the second name where print gives one to that
  classification: `anorthic` for the triclinic crystal system (ITA Table 1.4.1.1, p. 45), crystal
  family (Table 2.1.1.1, p. 143) and lattice system (Table 1.3.4.1, p. 39); for a crystal family of
  the plane the name of the family of space, `monoclinic`, `orthorhombic`, `tetragonal` (Table
  2.1.1.1). The crystal systems of the plane and its lattice systems (Table 1.3.3.1, p. 29) have
  none in print and read none.

ITA also assigns a point group given in a basis to a lattice system: that of the lattice the basis
spans. A point group of the class 3̄m thus belongs to the hexagonal or to the rhombohedral lattice
system, "depending on the chosen basis" (ITA § 1.3.4.4.2, p. 39). The crate keys the questions of a
setting on its conventional coordinate system instead. For a point group the two agree: hexagonal
axes span a lattice hP, rhombohedral axes a lattice hR. The coordinate system stays right where a
basis spans no primitive cell of the lattice. ITA describes the space groups of the lattice hR on
hexagonal axes, in the triple obverse cell, as well as on rhombohedral axes (§ 2.1.1.2, p. 144):
R3̄c on hexagonal axes has the lattice hR and the hexagonal coordinate system. Schwarzenbach gives
calcite, R3̄c, with the hexagonal a and c (p. 91).

Examples, each a result of the crate:

- **`321` and `312`, `3m1` and `31m`.** Hexagonal axes have three sets of symmetry directions,
  `[001]`; `[100]`, `[010]`, `[-1-10]`; `[1-10]`, `[120]`, `[-2-10]` (ITA Table 2.1.3.1, p. 151).
  The twofold axes of `321` lie along the second set, those of `312` along the third, so that
  `Setting::symbol_positions` gives the entries `3`, `2`, `1` and `3`, `1`, `2`. The mirrors of
  `3m1` are normal to the directions of the second set, those of `31m` to those of the third. The
  magnetic groups `32'` (full symbol `3 2' 1`) and `312'` (`3 1 2'`) differ alike.
- **`-3m` on its two axes.** Setting 1, `-3 2/m 1` on hexagonal axes, has a = b, α = β = 90°,
  γ = 120°, the parameters a and c, and the three sets of directions above. Setting 3, `-3 2/m` on
  rhombohedral axes, has a = b = c, α = β = γ, the parameters a and α, and the directions `[111]`;
  `[1-10]`, `[01-1]`, `[-101]`. In both the crystal system is trigonal, and
  `CrystalClass::Bar3M.lattice_systems()` is hP and hR.

## Names of the vocabulary

A member of a classification is written by its name and read by one rule, whatever the
classification: the crystal systems, crystal families, lattice systems and axial systems, the kinds
of operations and of symmetry elements, the senses of rotation, the types of crystal forms, the
unique axes, cell choices and cells of the lattices, the parameters of a cell, and the kinds, time
parities, intrinsic symmetries and named properties of tensors.

- **Written** is one name, in lower case, its words separated by a space (`screw rotation`,
  `tetragonal prism`, `totally symmetric`). A hyphen that print writes within a name stays
  (`rhomb-dodecahedron`, ITA Table 3.2.1.3, pp. 724–726). The symbol of a cell keeps its case
  (`C1`).
- **Read** is the name written and every other name that print gives the member in that
  classification (`anorthic`, `mirror plane`, `hexahedron`): in any case, with any white space
  around it, its words separated by any white space or joined by `-` (`Tetragonal prism`,
  `tetragonal-prism`, `rhomb dodecahedron`), and with a subscript of print (`C₁`). A `-` that joins
  no two words of the name (`-a`, `cubic-`) is read nowhere, and no text names two members of one
  classification. The qualifier of a setting is read by the same rule ("Settings").
- **Other texts than names** are read as their characters are meant. The symbol of a Bravais lattice
  is read in its own case, since the case of its letters tells a lattice of space from one of the
  plane (`mP`, `mp`); the `-` in the symbol of an orthorhombic setting (`ba-c`) is the overbar of
  the letter after it, for which no space stands; an eigensymmetry is read as the symbol of a point
  group ("Symbols"); and the condition on the indices of (hhl) (`|h|<|l|`) is a formula, with white
  space anywhere and its letters as written.

The rule is the crate's. The section on each classification says which name is written and whether
it is one of print or of the crate.

## Symbols

- **Symmetry directions.** A symbol of a setting, its full and short Hermann–Mauguin symbol and its
  oriented site-symmetry symbols, reads along the symmetry directions of ITA Table 2.1.3.1 (p. 151)
  of the conventional coordinate system of the setting ("Classifications"), for point groups and
  groups with translations alike. ITA calls them lattice symmetry directions; the groups of the
  catalogue take them from their coordinate system, and the crate calls them symmetry directions.
  Two rows of the table are read by their coordinate system:
  - The monoclinic row prints the unique axis alone (`[010]` for unique axis b, `[001]` for unique
    axis c). The monoclinic full symbol reads along a, b, c, the directions of the orthorhombic
    row, whatever the unique axis. ITA writes the full symbols of every setting and cell choice so
    (`C 1 2/c 1`, `B 2/b 1 1`; § 2.1.3.15, p. 171). So do Schwarzenbach (Tab. 2.10, p. 64; `121`
    for `2` with b along the twofold axis, p. 63) and ITC Vol. E (2010) Table 1.2.4.1(a) (p. 8),
    which gives the monoclinic and the orthorhombic system [100], [010], [001].
  - The row "Rhombohedral (hexagonal axes)" has no tertiary set. A trigonal class on hexagonal axes
    has the three sets of the hexagonal coordinate system, c, ⟨100⟩ and ⟨1-10⟩, those of the row
    "Hexagonal", and writes its symbol along all three as a hexagonal class does: its twofold axes,
    with or without time reversal, lie along the second or along the third set (the trigonal row
    of Schwarzenbach Tab. 2.10, p. 64; the examples of "Classifications").

  The monoclinic site-symmetry symbols without orientation, the order of faces and the conventions
  of symbols are decided by the crystal system, as ITA gives them per crystal system.
- **Full symbols** of a setting are written from its operations, one entry per position of the
  symbol, the positions those of the symmetry directions of ITA Table 2.1.3.1 (p. 151), separated
  by single spaces (`2/m 2/m 2/m`, `-3 2/m 1`, `1 2/m 1`, `p 2 m g`); `1` stands for a position
  without symmetry. A symbol whose further entries are all `1` is its first entry (`4`, `-3`,
  `6/m`), except in the monoclinic system, whose full symbol reads along a, b, c (ITA § 2.1.3.15,
  p. 171), and a cubic symbol leaves out a last `1` (`2 3`). They equal the full symbols of the
  headlines of ITA Table 3.2.3.2 (pp. 745–769) where those print one. The full symbol of a plane
  point group is its symbol with the positions spaced (`3 m 1`, `2 m m`): ITA prints no other
  ("The full Hermann–Mauguin symbol, if different, is given below the short symbol", Ch. 3.2,
  p. 721; Table 3.2.3.1, pp. 742–744, gives none). The setting of `m` with the reflection x,ȳ,
  which Table 3.2.3.1 does not print, keeps its `1`s so as not to be read as `m`: `11m`, full
  `1 1 m`, the symbol of the frieze group `p11m` without its lattice letter (ITC Vol. E, p. 35).
- **Short symbols** as the headlines of ITA Table 3.2.3.2 write them: the full symbol without
  spaces, `2/m` written `m` (in the cubic system also `4/m`); a monoclinic symbol keeps `2/m` and
  leaves out its `1`s, as "symmetry axes are suppressed as much as possible" (ITA § 2.1.3.4,
  p. 152). A crystal class keeps the `1` that fixes the orientation with hexagonal axes (`321`,
  `31m`, `-3m1`), and has none with rhombohedral axes (`32`). A magnetic group: that of the class
  setting for a white group; for a black-and-white group each element with a prime where the
  operation it names is combined with time reversal (ITC Vol. D § 1.5.2.1, p. 111); for a grey
  group followed by `1'`. The standard setting of a grey or black-and-white group has its key,
  without the `1` that fixes the orientation (`321'`, `32'`), so that the standard setting of a
  trigonal one and its setting with rhombohedral axes have the same short symbol; the other settings
  keep the `1` (`31m'`).
- **Schoenflies symbols**, subscripts inline (`C3v`, `D2d`), name no orientation. Of a crystal
  class as ITA Table 3.2.3.2 prints them, `C3i` for `-3`: vocabulary, one per class. Of a
  magnetic group as ITC Vol. D writes them: that of the class for a white group, `S6` for `-3`;
  `GR` for a grey group (`D4R`; Table 1.5.2.1, p. 110); `G(H)` for a black-and-white group, H the
  class of the operations without time reversal (`D4h(D2d)`; Table 1.5.2.3, pp. 111–112).
- **Shubnikov symbols** as ITC Vol. D Table 1.5.2.3 prints them; a grey group as Shubnikov and
  Belov, _Colored Symmetry_ (1964), pp. 113–114, write it (`3:2·1̲`); ITC Vol. D prints that of one
  grey group, without the centred dot (`4:21̲`; Table 1.5.2.1, p. 110).
- **Reading** is tolerant (`GUIDE.md` §5): every spelling of print and the Schoenflies symbols
  (`C3i` and `S6` alike) are read; so are names in common use that are not, or no longer, those of
  ITC (`GUIDE.md` §2): the short symbols of International Tables (1952) for the plane groups
  (`pmg`) and `p2` for the frieze group `p211`, both vocabulary. `m3m` for `m-3m` is no other name
  but a spelling of the symbol in print. The standard setting of a grey or black-and-white group is
  read by its key and also by its short symbol with the `1` that fixes the orientation, as the rule
  above gives it to the other settings with hexagonal axes (`-3m'1` beside `-3m'`, as `-31m'` of the
  second setting and `-3m1` of the class), a rule of the crate.
- **Spellings read**, a rule of the crate: the characters with which print and typesetting write a
  symbol, and the characters Unicode makes canonically equivalent to them; no others. The overbar,
  written `-` before its digit, is also read as a minus sign `−` (U+2212) or a hyphen `‐`, `‑`
  (U+2010, U+2011) before its digit, which typesetting puts for `-`; as a combining overline, a
  combining macron or a macron (U+0305, U+0304, U+00AF) after its digit, as an overbar of print
  comes out of a PDF or a word processor; and in LaTeX, the command with its backslash (`\bar{3}`,
  `\bar 3`, `\overline{3}`), in which symbols are typeset. The prime, written `'`, is also read as a
  prime `′` (U+2032), a right single quotation mark `’` (U+2019), which word processors put for `'`,
  a modifier letter prime `ʹ` (U+02B9) and the Greek numeral sign (U+0374), canonically equivalent
  to `ʹ`. Subscripts, written as plain characters (those of a Schoenflies symbol, `C3v`, and the
  subscript of the lattice letter of a frieze group, `pa2mg`), are also read as Unicode subscripts
  and in LaTeX (`C₃ᵥ`, `C_{3v}`, `C_3`, `p_a2mg`) where print writes one: a digit or an overbar
  after an upper-case letter (`C_3`, `C_{\bar{3}}`), a letter after a letter or a digit (`O_h`,
  `C3_v`, `p_a`). Any other subscript is not read: a digit after a digit is the screw axis of a
  space group (`4_2`, `4₂`), and neither a digit after a lower-case letter (`m_3m`) nor a `_` with
  nothing after it is a subscript of print. White space is dropped, but joins no backslash to a
  command of LaTeX (`\ bar3`). A word for the overbar without its backslash (`bar3`) and the byte
  order mark are no spelling of a symbol and are not read.
- **Reading Shubnikov symbols**: they are written, not read. Their overbar is a rotoreflection, so
  that `6̅` is `-3` there and `-6` in Hermann–Mauguin's notation. A symbol with a character only
  Shubnikov's notation writes (an underline, `:`, `·`), and one that is the Shubnikov symbol of a
  group it does not name in Hermann–Mauguin's (`6̅`, `2̅`, the cubic symbols such as `3/4`), its
  overbars written over their digits (combining or in LaTeX, `\bar{6}`), its marks in any
  canonically equivalent order and its centred dot also as `·` (U+0387), `⋅` or `∙`, are refused,
  with the groups it names where it is the Shubnikov symbol of one; one that names the same group in
  both (`4̅`) is read.

## Settings

A setting is a description of a group in a coordinate system, a basis and an origin (ITA 2016
§ 1.5.1, p. 75): the operations of the group in that basis. It fixes the basis, the orientation of
the group in its conventional cell, and with it the conventional coordinate system of the group
("Classifications"). Another cell of the same lattice (a cell choice, the cells of ITA 2016
Table 1.5.1.1, pp. 77–80) is no setting of its own: it is a change of coordinates
(`LatticeCell::change_to`). The groups of the catalogue have one origin in each setting, the one ITC
prints, so that an origin is no criterion of a setting.

The settings of a group are those that ITC prints (`GUIDE.md` §2), numbered from 1; setting 1 is the
ITC standard setting. It is selected by its ITC symbol, with its number as a second handle. That a
symbol several settings share, read without a qualifier, names the standard setting, and the order
of the further settings, are the crate's.

- **The text of a setting** is its full symbol, followed after a comma by a qualifier exactly where
  the full symbol read without one names another setting (`3 2, rhombohedral axes`, since `3 2`
  reads as the standard setting `3 2 1`); the standard setting is written without one. The
  qualifiers are those of ITA's headings, `unique axis b`, `unique axis c`, `hexagonal axes` and
  `rhombohedral axes` (ITA 2006 Part 7; ITA 2016 Table 3.2.3.2, pp. 745–769), and `unique axis a`
  for the settings that ITA does not print, alike. Every qualifier is read, as every name is ("Names
  of the vocabulary"); the text is read back as the same setting. The comma and where a qualifier is
  written are the crate's.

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
| plane point group `m`                    | `m` of ITA; `11m`, with the reflection x,ȳ ("Frieze groups")                                |
| every other plane point group, plane and frieze group | one                                                                              |

- The settings ITA Table 3.2.3.2 does not print (`2mm`, `m2m`, monoclinic unique axis a) are the
  printed ones in the bases `cab` and `bca` of ITA Table 1.5.4.4 (pp. 97–98).
- **The change of a setting** from the standard setting (`Setting::change_from_standard`) is the
  basis from which the crate builds it, the change ITA prints (Table 1.5.1.1, pp. 77–80), stored
  with each setting as convention data; the identity for the standard setting. Of a crystal class:
  unique axis c, a′ = c, b′ = a, c′ = b (row 4); unique axis a, `bca` (row 5); `2mm` and `m2m`,
  `cab` and `bca` (rows 10 and 12, against the arrow); `-4m2`, the cell C₁ of tP, a′ = a − b,
  b′ = a + b (row 14); `312`, `31m`, `-31m` and `-62m`, the triple hexagonal cell H₁ of hP,
  a′ = a − b, b′ = a + 2b (row 25); rhombohedral axes, the primitive cell of the obverse triple
  hexagonal cell R₁ (row 16, against the arrow). ITA's generators of a printed setting are kept;
  the basis carries the standard setting onto them. A setting derived from another composes its
  basis with the change of that one. Of a plane point group: `31m` the cell H₁ of the plane,
  a′ = a − b, b′ = a + 2b; `11m`, which no print relates to `m`, the quarter turn a′ = b, b′ = −a,
  the change of determinant 1 with which the space group of a rectangular group with its axes
  exchanged is found ("Groups of a list of operations"), a rule of the crate. A white or grey group
  has the change of the setting of its class, a black-and-white group the basis below that turns
  its standard setting into the setting; a group with translations and a point group of one
  dimension have one setting.
- **Generators** are ITA's selected generators of the symmorphic space group of each class in its
  setting, ITA 5th ed. (2006) Part 7 (P1 to Pm-3m; R3, R-3, R32, R3m and R-3m for rhombohedral
  axes), in their order; of each setting of a plane point group, the matrices W of ITA's selected
  generators of the symmorphic plane group with a primitive lattice whose linear parts it is, ITA
  Ch. 2.2 (pp. 176–192; `p3m1` for `3m1`, `p31m` for `31m`), in their order; of `11m`, which no
  plane group has, the matrix W of the selected generator of the frieze group `p11m`, x,ȳ (ITC
  Vol. E, p. 35).
- **Black-and-white groups.** The standard setting is the setting of the class in which the short
  symbol of ITC Vol. D Table 1.5.2.3, read along the symmetry directions of ITA Table 2.1.3.1,
  describes the group. The further settings: unique axis b, c and a for a monoclinic group; for an
  orthorhombic one the distinct images of the standard setting under the six orientations of ITA
  Table 1.5.4.4 (p. 98), in its column order (the six of `2'm'm`); for a tetragonal one the standard
  setting turned by 45° about c, in the cell C₁ of tP (a′ = a − b, b′ = a + b; ITA Table 1.5.1.1,
  p. 78), for a trigonal or hexagonal one by 30°, in the cell H₁ of hP (p. 79), where the two
  differ; for a trigonal one, last, the standard setting with rhombohedral axes, obverse (p. 78).
  Each of them is a setting of the class in the table above, printed in ITA Table 3.2.3.2 or derived
  from it as stated there, with the time reversal of the standard setting.
  Which of these images are further settings, and their order, is the crate's: a black-and-white
  group has a setting in every orientation in which its class has one. Each group is given by its
  class setting and the time reversal of each of its generators (`GUIDE.md` §3).

## Operations and their order

- **Order.** From the identity, each generator g extends the group H built so far by the cosets
  gH, g²H, … until a power of g lies in H (ITA § 1.4.3, p. 60; § 2.1.3.11 (iv),
  p. 162). This gives the numbering of the general positions of ITA Table 3.2.3.2 for every
  setting it prints, of Chapter 2.2 for every plane group and of ITC Vol. E Part 2 (pp. 32–38) for
  every frieze group. The tables of the plane and frieze groups number the operations from 1; the
  indices of the crate count from 0 (`GUIDE.md` §5, "Numbers").
- **Centred plane groups** (`cm`, `c2mm`) list the (0,0)+ set, then the same sequence with the
  centring (1/2, 1/2) added, as ITA prints the (1/2,1/2)+ set.
- **Magnetic point groups.** Operation k of a white or black-and-white group is operation k of its
  class setting, with its time reversal, so that the map (W, θ) ↦ W keeps the index. A grey group
  is F1′ = F × 1′ (ITA § 3.6.2.1, p. 852), generated by the generators of F and then 1′, last, a
  rule of the crate; by the order above it lists the operations of its class F, then the same ones
  combined with time reversal.
- **Matrices** W act on the coordinates of a point or a lattice direction in the basis of the
  setting: x ↦ Wx + w (ITA § 1.2.2.1, p. 13). A face (hkl) is carried onto W⁻ᵀ(hkl), since Miller
  indices are coordinates in the reciprocal basis and change as the basis vectors do (ITA
  eq. (1.5.2.2), p. 83).

## Linear forms

The coordinates of a position or of the location of a symmetry element (`x,-x,z`, `-x+y,-x,z+1/3`),
the coordinates and the moment of an operation ("Text form of operations"), the symbolic Miller
indices of a crystal form (`h,k,2k-h`), the directions in letters (`[u,2u,w]`) and the basis vectors
of a change of coordinates ("Text form of changes of coordinates") are linear forms in letters: x,
y, z of a point, u, v, w of a magnetic moment or a direction, h, k, l of a face, a, b, c of a basis,
the first N of them in N dimensions, and for indices i = −(h + k) where there are h and k. The
coefficients are integers, but those of a basis vector, which are fractions. The constant of a
coordinate is a fraction, that of an index an integer; a basis vector and an index of a direction
have none.

- **Written** with a coefficient other than ±1 before its letter, each term after the first with its
  sign, `0` for a form without terms, and no spaces. The terms of a coordinate stand in the order of
  the letters, the constant last (`-x+y+1/2`), as ITA writes coordinates; those of an index with a
  positive coefficient first, then the negative ones, each in the order of the letters (`2k-h`), as
  ITA Tables 3.2.3.1 and 3.2.3.2 (pp. 742–769) write them. Those of an index of a direction stand in
  the order of the letters (`[-u+v,u,w]`), a rule of the crate, since print has one letter in each
  (Table 3.2.2.2, p. 739). Print has no index with a constant; that the constant of an index stands
  last among the terms of its sign (`2k+1-h`, `1-2h`, `h-1`) is a rule of the crate.
- **Read** with the terms in any order, the constant anywhere among them: `1/2-x` is `-x+1/2`,
  `-h+2k` is `2k-h`; a spelling only, which changes no value, so that every form the crate writes is
  read back as the same form. Equivalent spellings read as well: leading zeros in a coefficient or a
  constant (`01h`, `x+01/2`), an explicit coefficient 1 (`1x`), a fraction not in lowest terms
  (`x+2/4`), and letters whose sum is zero, each standing once (`h+k+i` is 0). A constant that is
  zero is read in every spelling, as an integer, a fraction or a decimal, and drops out (`x+0`,
  `x-0`, `0+x`, `x+0/1`, `x+0.000`), as programs that write every constant write it. Refused, with
  what is wrong: a letter that stands twice (`x+x`, `h-h`, also `i+i`), two constants, a coefficient
  that is zero (`0y`), and a letter of another dimension (`z` in the plane, `i` on the line). Every
  number is read as the value it denotes, a fraction as a fraction is read (each part as written
  below 2¹²⁷, the value reduced: `x+18446744073709551614/2` is x + 2⁶³ − 1; a constant that is zero
  of any length); a value that does not fit its type is an overflow: a written coefficient as the
  coefficient of its letter (`9223372036854775808h` also where `i` would cancel it;
  `-9223372036854775808x` is a coefficient of a coordinate, which holds every 64-bit integer), a
  coefficient or the constant of the form. An index holds coefficients and constants of magnitude
  below 2⁶³. A basis vector is read otherwise ("Text form of changes of coordinates"): each integer
  written in it below 2²⁵⁶, and only its coefficients must fit, not a written one: `2^200/2^200a`,
  the fraction with both parts 2²⁰⁰ written in digits, is `a`.
- **A denominator of 0** where a fraction is read (`x+1/0`, `1/0a`, and the divisor of `(a+b)/0`) is
  a division by zero (`Error::DivisionByZero`), as in the text of a fraction alone.
- **Decimals.** The numbers of a form are integers and fractions. A decimal, digits with a point
  between them (`0.5`), is read only where a convention says which fraction it is: as the constant
  of a coordinate of an operation ("Translations written as decimals") and as a component of the
  origin shift of a change ("Fractions written to rounding"). Anywhere else, in the coordinates of a
  position, a coefficient or an index, it is refused as a decimal, but for a constant that is zero.
  Its digits without the point, and the power of ten under them, are read as the parts of a fraction
  are, below 2¹²⁷ as written. What is written is always the fraction.

## Text form of operations

- **Written** as ITA writes a general position: the coordinates of the image Wx + w of the point
  x, y, z, written as the coordinates of a Wyckoff position are (`-x+y,-x,z+1/3`), in the plane of
  x, y, on the line of x. An operation of a magnetic group, with time reversal or without, adds
  after one space the image of the magnetic moment `[u,v,w]` (in the plane `[u,v]`, on the line
  `[u]`) in brackets, as ITA 2016 Table 3.6.3.2 (p. 862) prints the general positions of a magnetic
  space group for every operation, primed or not: the moment at each position is the image of that
  at the first under its operation (§ 3.6.3.9, p. 862). The moment, an axial vector (ITC Vol. D
  § 1.5.1.1, p. 107) that time inversion reverses (ITC Vol. D § 1.5.2, p. 110), is carried by
  θ·det(W)·W, θ = −1 for an operation with time reversal (ITA Table 3.6.3.1, p. 861), so that the
  prime shows in the signs of the moment only: `-x,y,-z [u,-v,w]` for 2′ along b, ITA's
  x̄, y, z̄ [u, v̄, w]. An overbar is written `-` before its term, without spaces inside the
  coordinates. An operation of a group without time reversal has no moment.
- **Components of the moment** are along the basis vectors of the coordinate system, as print gives
  them, so that W is the matrix of the coordinates: `-y,x-y,z [-v,u-v,w]` for 3⁺ with hexagonal axes
  (D. B. Litvin, _Magnetic Space Groups_ (2007), No. 168.3.1341 P6′), and so the moments of the
  magnetic Wyckoff positions are given ("Magnetic groups"). In the frame of "Cartesian frame" the
  matrix would have irrational entries with hexagonal and rhombohedral axes.
- **The plane and the line** have the moment `[u,v]` and `[u]`, carried by θ·det(W)·W of their
  dimension, as Litvin (2007) prints it (p4′mm′, No. 11.4.56; pm′, No. 2.3.6): the components in the
  plane, or along the line, of an axial vector whose reflection lines, or points, are mirror planes
  normal to the plane, or the line. The component normal to the plane, a pseudo-scalar of the plane,
  is not written.
- **Read** in this form, the coordinates and the moment as linear forms ("Linear forms"), the moment
  after the coordinates with a space or without, and tolerantly, a pure normalisation of the
  spelling (`GUIDE.md` §5): white space anywhere but between a digit and a digit or a letter, which
  it would join into one number or one term (`1 2`, `1 y`), beside a decimal point, and before an
  overbar, which would then mark the character before the space; the minus signs and hyphens of
  "Symbols" (U+2212, U+2010, U+2011) for `-`; an overbar over a letter, as print writes it and as it
  comes out of a PDF (`x̄+1/2, ȳ, z [ū, v̄, w]`), with the marks of "Symbols" right after the letter
  (U+0305, U+0304, U+00AF), or a letter with a macron (`ȳ` U+0233, `ū` U+016B), canonically
  equivalent to the letter followed by U+0304, for a minus sign before its term. The time reversal
  of a magnetic operation is also read as a last entry `+1` or `-1` in place of the moment
  (`-x,y,-z,-1`), as the Bilbao Crystallographic Server writes operations: a spelling only, which
  changes no meaning, since the N + 1 entries with a last constant entry are no operation of
  dimension N + 1 (its linear part would be singular) and an operation of dimension N has N
  coordinates. A moment must be the image of `[u,v,w]` under det(W)·W or −det(W)·W, and the text of
  a refusal gives both; an operation of a group without time reversal with a moment or a last entry
  ±1, an operation of a magnetic group with neither, and a point operation with a translation other
  than zero are refused.
- **Decimals** in the translation part are read as fractions, `x+0.5` as `x+1/2` and `z+0.333` as
  `z+1/3` ("Translations written as decimals"), and any other decimal is refused (`x+0.1`): it is
  written as a fraction (`x+1/10`). An exponent (`5e-1`), a point without a digit on each side
  (`.5`) and a decimal comma are no spellings of a number.

## Text form of changes of coordinates

- **Written** as ITA 2016 eq. (1.5.1.8) (p. 83) writes a change (P, p) in its concise notation,
  that of the tables of maximal subgroups of Vol. A1 (2006): the new basis vectors, the columns of
  P, as linear forms in the old ones ("Linear forms"), a, b, c (in the plane a, b; on the line a),
  in the order of the letters and separated by commas, then `;` and the components of the origin
  shift p separated by commas, without spaces: `a-b,a+b,2c;0,0,1/2` for ITA's
  (a − b, a + b, 2c; 0, 0, ½) (p. 83). The basis stands first, as (P, p) does in ITA Ch. 1.5 and in
  the crate; the shift is always written, also where it is 0. The identity is `a,b,c;0,0,0`, in the
  plane `a,b;0,0`, on the line `a;0`.
- **A basis vector** with integer coefficients is written as it is (`a+2b`, `2a+2b`), and
  otherwise as Vol. A1 writes it (p. 283, `1/3(−a−2b+c)`): with one fraction before it, its content,
  the greatest common divisor of the numerators of its coefficients over the least common multiple
  of their denominators, so that the coefficients that remain are coprime integers, in parentheses
  where more than one term remains: `1/3(2a+b+c)`, `1/2(a+2b)`, `2/3a`, `1/3c`. The fraction is
  positive, the signs stand inside (`1/2(-a-b)`); a single term keeps its sign before the fraction
  (`-1/2b`), a rule of the crate. Every change is written exactly, also where the common
  denominator of a basis vector exceeds the range of 64-bit integers.
- **Read** in this form, and tolerantly, a pure normalisation of the spelling (`GUIDE.md` §5): the
  whole in parentheses, as ITA prints it on p. 83; without the semicolon and the shift for the
  shift 0, as an empty column "shift" means in Vol. A1 (2006, § 2.1.3.3, Example 2.1.3.3.1, p. 47);
  a fraction on each term (`1/2a+b`, ITA 2016 Table 3.5.2.1, p. 829: ½a + b); a basis vector in
  parentheses with a factor, one scheme: before the parentheses a number with its sign or without,
  a sign alone or nothing, after them a divisor or nothing, and inside a sum whose coefficients
  are integers or fractions: `1/3(2a+b+c)`, `-1/2(a+b)`, `2(a+b)`, `-(a+b)` (the factor −1),
  `(a+b)` (the factor 1), `(b+c)/2` (ITA 2016 p. 717: [(b + c)/2, (c − b)/2, a]), `2(a+b)/3`;
  white space, the minus signs, the hyphens and the overbar as for operations ("Text form of
  operations"), the overbar over a, b or c (`(b, a, c̄)`, ITA 2016 Table 1.5.1.1, p. 78), also `ā`
  (U+0101); and the terms of a basis vector in any order. Every coefficient of P and component of
  p is computed exactly from the numbers of the text, so that the text the crate writes is read
  back as the same change; a coefficient or a component that is no fraction of the crate is an
  overflow.
- **Zero** as a component of the origin shift is read in every spelling, as the constant of a form
  is (`0`, `-0`, `0/2`, `0.000`).
- **Decimals** of the origin shift are read as the fractions they are written as to rounding, as
  those of a shift in floating point are ("Fractions written to rounding"): `a,b;0.25,0`. A basis
  vector has none: an entry of P in floating point is read within a tolerance ("Changes of
  coordinates"), which a text does not give.
- **The numbers read** are bounded, so that every text the crate writes reads back and the cost of
  reading a text stays bounded: an integer written in a basis vector (a numerator, a denominator,
  a divisor) is read as the value it denotes below 2²⁵⁶, and an overflow from 2²⁵⁶ on, decided from
  the number of its digits where they are many. The text of a change writes each basis vector
  with its content, whose denominator, the least common multiple of N denominators below 2⁶³, and
  whose integers, a numerator below 2⁶³ times N − 1 denominators, lie below 2^(63·N), at most 2¹⁸⁹;
  2²⁵⁶ is the width of the wide integers in which the crate computes the content. A component of
  the shift, which the crate writes as a fraction, is read as a fraction is read: each part as
  written below 2¹²⁷, the value reduced, or a zero of any length.
- **Refused**, with what is wrong: what "Linear forms" refuses, a constant term in a basis vector, a
  factor 0, and a decimal of the shift that is no fraction written to rounding; a basis whose
  vectors are linearly dependent, det P = 0, is singular.

## Cartesian frame

- **Settings of the catalogue.** ITC Vol. D takes the forms of tensors in an orthonormal frame with
  Ox3 along the threefold, fourfold or sixfold axis in the trigonal, tetragonal and hexagonal
  systems (§ 1.1.4.6.1, p. 15), the twofold axis of a monoclinic class along Ox2 (§ 1.1.4.10.4.2,
  p. 25) and that of `32` along Ox1 (§ 1.1.4.10.4.4, p. 25). The crate extends this frame to every
  setting by its conventional coordinate system ("Classifications"), a rule of the crate: x ∥ a,
  y ∥ b, z ∥ c, but for hexagonal axes x ∥ a, z ∥ c and b at 120° from a in the plane z = 0. The
  Cartesian operations are R = B·W·B⁻¹ with B the basis of the setting in this frame. The crate
  takes edges of length 1; R does not depend on them, since the lengths a class admits scale only
  subspaces that each of its operations keeps: the axis z and the plane z = 0 in the tetragonal,
  trigonal and hexagonal systems, each axis in the orthorhombic one, all of space alike in the cubic
  one. Rhombohedral axes are the obverse ones of that hexagonal cell (ITA Table 1.5.1.1, p. 78):
  a_R = (2a + b + c)/3, b_R = (−a + b + c)/3, c_R = (−a − 2b + c)/3. The operations of a monoclinic
  or triclinic class are taken with a, b, c along x, y, z, a rule of the crate that does not change
  R: an operation of a monoclinic class is ±1 on its unique axis and ±1 on the plane normal to it,
  whatever the angle between the two other axes, and those of `1` and `-1` are ±I.
- **The plane and the line.** The settings of the plane point groups take the section z = 0 of this
  frame, a rule of the crate: x ∥ a, y ∥ b, but for the hexagonal coordinate system b at 120° from a
  (a = b, γ = 120°, ITA Table 2.1.1.1, p. 143), the columns of B (1, 0) and (−1/2, √3/2); those of
  the point groups of one dimension take x ∥ a, a rule of the crate. B and R are computed exactly in
  ℚ(√3), where every entry of them is rational or a rational multiple of √3, and each entry is then
  rounded correctly to `f64`.
- **The cell of a crystal** from its parameters: a along x, b in the xy plane with y > 0, c
  towards +z, so that z ∥ c*. It is the Cartesian system of ITC Vol. B, 3rd ed. (2008), § 1.1.5.2
  (eqs. (1.1.5.12)–(1.1.5.14), p. 8): e₁ along a vector r_L of the direct lattice, e₂ along a
  vector r* of the reciprocal lattice perpendicular to it, e₃ = e₁ × e₂, here with r_L = a and
  r* = c*, the axes named x = e₁, y = −e₃, z = e₂. The choice of r_L and r* and the names of the
  axes are a rule of the crate; print makes other choices too (Paufler, _Physikalische
  Kristallographie_ (1986), Fig. 1.1, p. 7, and Table 1.4, p. 8: for a triclinic cell and the
  second monoclinic setting c along e₃, a in the e₁e₃ plane and e₂ ∥ b*, r_L = c and r* = b*; for
  the first monoclinic setting the frame of the crate). A cell of the plane: a along x,
  b at the angle γ from it with y > 0, the section z = 0 of the frame of a cell with
  α = β = 90°. For a cell with the angles the settings take (right angles; γ = 120° for hexagonal
  axes) it is the frame of the settings (above); for rhombohedral axes it is not, since the
  settings have c of the hexagonal cell along z.
- **The reciprocal basis** has a_i · a*_j = δ_ij, without a factor 2π (ITA § 1.3.2.5, p. 27, with
  its remark on the factor 2π of physics; ITC Vol. C (2006) eq. (1.1.1.2), p. 2). The angle of
  two faces is that of their normals, the angle of their vectors of the reciprocal lattice (ITC
  Vol. C (2006) § 1.1.3, eq. (1.1.3.6), p. 4).
- **An application** whose frame differs converts in the application (`GUIDE.md` §2).

## Axes of operations

- **Operations of a setting.** The axis of a rotation or rotoinversion, and the normal of a
  reflection, carry the sign of its Seitz symbol (ITA § 1.4.2, Tables 1.4.2.1–1.4.2.5,
  pp. 52–53); the sense of a rotation of order 3 or more refers to that axis. A rotation of the
  plane has no axis; its sense `+` turns a towards b. In the plane the
  normal of a reflection line is the shortest integer vector along the image of W − I with its
  first non-zero component positive, which gives every printed Seitz symbol of the plane (`m10`,
  `m12`, `m1-1`; Tables 1.4.2.4, 1.4.2.5, p. 53). It is perpendicular to the line; in a hexagonal
  basis the line along [10] has the normal [12], not [01].
- **Cartesian operations of a caller.** Without a lattice there is no Seitz symbol; the axis is a
  unit vector whose first component of magnitude at least the tolerance, in the order x, y, z, is
  positive, and the sense refers to it. A rotation of the plane has no axis:
  its sense is `+` where it turns x towards y, as a towards b in a lattice of the plane. These
  rules are the crate's.
- **Lattice operations without a setting.** An operation in the basis of a lattice described
  without a setting (an `AffineOp` of a caller, the operations of an `AffineGroup`) has no
  symmetry directions to follow: its axis, or the normal of a reflection, is the shortest integer
  vector along it with its first non-zero component positive, and the sense refers to it, a rule
  of the crate. In the plane this is the printed Seitz symbol; in space it is at times the
  opposite axis and sense (`z,-x,-y` is `3-_1-11`, where ITA prints `3+_-11-1` along the symmetry
  direction [-1,1,-1], Table 1.4.2.1, p. 52). The operations of a setting of a group with
  translations take the description of their linear parts from the setting of their point group,
  along its symmetry directions.
- **Text forms of a kind and a sense.** A kind of operation is written by the name that ITA
  § 1.2.1 (pp. 12–13) gives the type of isometry, in lower case, its words separated by a space
  (`screw rotation`, `glide reflection`), the identity operation as `identity`, as Table 2.1.2.1
  (p. 145) prints it; it reads the other terms of that section as well (`identity operation`,
  `reflection through a plane`). A sense is written `positive` or `negative`, as § 1.2.1 (p. 12)
  names the senses of rotation. All are read as every name is ("Names of the vocabulary").
- **One dimension.** The operation −1 is the reflection m ≡ 1̄ (ITA § 2.1.3.16, p. 172), with the
  normal [1]: its Seitz symbol is `m_1`, a rule of the crate, as print writes none on a line.
- **Locations of operations with translations.** An operation (W, w) is described by the general
  procedure of ITA (§ 1.2.2.4, pp. 15–17): its intrinsic translation w_g = (1/k)·Σ Wʲw over
  j = 0, …, k − 1, k the order of W, and the location of its element, the points p with
  (I − W)p = w − w_g; for a rotoinversion the inversion point, which (W, w) fixes, and the axis
  through it, which (W², Ww + w) fixes. The location is that of the operation as given, not of
  another member of its coset. It is written as coordinates in parameters: its directions are a
  reduced echelon basis of shortest integer vectors, the first non-zero component of each
  positive, each the column of the parameter named after that component; its constant is the
  point of the element whose coordinates are zero from the last backwards, as far as the element
  allows. On a line and in the plane this is the text ITA prints (§ 2.1.3.16, p. 172; the plane
  groups, pp. 176–192; ITC Vol. E, Part 2, pp. 32–38: `m 0`, `m x+1/2,-x`, `b 1/4,y`). In space
  the element is the printed one and the text at times another: for the operation (13) of Ia3̄d
  ITA prints `2(1/2,1/2,0) x,x-1/4,1/8` (ITA 2006 p. 715), the crate writes `x+1/4,x,1/8`, the
  same line. The rule of writing is the crate's.

- **Symbols of operations with translations.** An operation of the plane or the line is written as
  the blocks "Symmetry operations" of the plane groups print it (ITA 2016 Chapter 2.2, pp. 176–192)
  and Litvin that of a line group: the symbol of its kind, then the location of its element. The
  vector stands in parentheses for a translation (`t(1/2,1/2)`) and a glide (`g(1/2,1/2) x,x`); a
  glide by exactly half a basis vector has its letter, `a x,0`, `b 1/4,y`. Another member of the
  coset, whose glide vector differs by a lattice vector, keeps its vector (`g(3/2,0) x,0`), so that
  no two operations of a group share a symbol; print shows none of these. ITC Vol. E writes the
  glide by a/2 of a frieze group `g x,0` (pp. 36, 38); the crate writes `a x,0` there too, as the
  description of an operation does not know its group. The symbols of space, whose glides have the
  letters n, d and e as well, come with the space groups; until then an operation of space has no
  symbol.

## Symmetry elements

ITA 2016 § 1.2.3, Table 1.2.3.1, pp. 20–21; as ITA draws them for the plane groups (Chapter 2.2,
pp. 176–192) and prints them for the space groups (ITA 2006, Part 7, "Symmetry operations"), and
as ITC Vol. E prints them for the frieze groups (Part 2, pp. 32–38). One rule for every rank of
the lattice, the point groups (rank 0, the lattice {0}) included: a point group has each element
once, through the origin, without a screw or glide vector, a rotoinversion axis with its inversion
point at the origin; for the crystal classes these are the elements of the operations ITA prints
for the symmorphic space groups with a primitive lattice, all through the origin (ITA 2006,
Part 7, "Symmetry operations").

- **The element** of an operation other than 1 and a translation is its location (see "Locations
  of operations with translations"), reduced by its intrinsic translation, with its element set: a
  rotation point or axis holds the rotations about it and the screw rotations along it, and is
  named after the highest n of a rotation about it; a mirror or glide (a point of a line, a line
  of the plane, a plane of space) holds the reflections and glide reflections in it, and is a
  mirror where it holds a reflection; a rotoinversion axis n̄ (n = 3, 4, 6) holds n̄ and its
  inverse, with their inversion point; a centre holds the inversion. The translations are those
  of the lattice and the centring.
- **Once modulo the translations.** Of the translates of an element whose constant has its
  periodic coordinates in [0, 1), which a lattice vector along the element or a centring may
  relate, the least, compared from the last coordinate backwards: in the plane the rotation points
  in [0, 1)² and the lines by their point on y = 0 (x = 0 for a line along a), a line along [12]
  of the hexagonal groups with x in [0, 1/2); in a frieze group x in [0, 1) and y as it is. A
  rotoinversion axis is taken alike, its inversion point moved with it and then along it into the
  first period of the translations along the axis.
- **Screw and glide vectors.** Those of the operations of an element set differ by the
  translations along the element; of them the one whose coefficients in the Hermite basis of these
  translations lie in [0, 1): the rows of the Hermite normal form of their lattice in the basis of
  the setting (row echelon, each pivot positive, the entries above it in [0, pivot)). Along an
  axis that basis is the shortest translation along it, in the sense of the direction of the
  location, and the screw vector is that of the rotation n⁺
  about that direction, so that j/n of the translation makes the axis nⱼ. A glide line of the
  plane carries s·d along its direction d with 0 < s < 1; in Ia3̄d the glide plane d(3/4,3/4,3/4)
  x,x,z of the (1/2,1/2,1/2)+ set (ITA 2006 p. 715) carries (1/4,1/4,1/4), as does the d(1/4,1/4,1/4)
  x,x,z of the (0,0,0)+ set: the same element.
- **In a box** they are all the translates that meet it, boundary included: the points inside it,
  the lines and planes that cross or touch it, a rotoinversion axis where its inversion point
  lies inside.
- **The order of the list**: by the dimension of the element, then by descending n, by the
  directions, by the constant compared from its last coordinate backwards, by the kind (mirror,
  glide, rotation, screw, rotoinversion, centre), and by the screw or glide vector and the
  inversion point compared alike. Locations, vectors and the order are the crate's.
- **Text form of a kind.** A kind of element is written by a word of one of its printed names, the
  same in every dimension, which the crate chooses: `mirror` (mirror plane, line or point), `glide`,
  `rotation`, `screw`, `rotoinversion` and `inversion centre`. It reads as well ("Names of the
  vocabulary") the names of the kind that ITA Table 1.2.3.1 (p. 20) and Table 2.1.2.1 (p. 145) print
  in one, two and three dimensions (`mirror plane`, `reflection line`, `rotation point`,
  `centre of symmetry`), without what tells elements of one kind apart: the adjective of a glide
  plane ('Axial', 'Diamond') and the order n of an axis.

## Indices

- **Text form.** Indices are written in brackets, `[uvw]` for a direction and `(hkl)` for a face,
  as digits side by side with a minus sign for the overbar (`[1-10]`), separated by commas where an
  index has more than one digit (`[10,-1,0]`), and a single index of a line as its integer
  (`[12]`, `[-10]`). They are read in that form, spaces allowed; on a line a single index of
  several digits that begins with 0 is refused (`[001]`, `(00)`, and the axis of `m_001`), since
  digits side by side are indices of one digit each in more dimensions and the crate writes `[1]`
  and `[0]`; an index 0 with a sign (`[-0]`, `[1-0]`, `[1,-0]`) is refused in every dimension, as
  the crate writes `0`: every text is read back as the value it was written from, and none as
  another.
- **Hexagonal axes.** Planes and directions have three indices (hkl), [uvw]. Four indices are (hkil)
  with i = −(h + k), and [UVTW] with U = (2u − v)/3, V = (2v − u)/3, T = −(U + V), W = w, scaled to
  the smallest integers, and back u = U − T, v = V − T, w = W, reduced (Frank, _Acta Cryst._ **18**,
  862 (1965), Eqs. (18)–(22), p. 864). The faces of the Wyckoff positions and crystal forms of a
  setting with hexagonal axes are written with four indices, as ITA Table 3.2.3.2 prints them.
- **Directions in letters** are written in brackets with commas, `[u,2u,w]`, each index a linear
  form in u, v, w ("Linear forms") without a constant, and read so or with the indices side by side,
  as print writes them, `[u2uw]`, with a minus sign for the overbar. Side by side, white space ends
  an index, and a 1 before a letter is an index of its own, so that `[1 u v]` and `[1uv]` have three
  indices; on a line, where there is one index, it is a linear form with every spelling of one,
  `[1u]` as `[u]`; a single direction is written and read as a `[uvw]` in numbers. A number other
  than 0 beside letters is refused. That the indices are separated by commas is the crate's.
- **Polar axes and nonpolar directions.** A direction d is nonpolar where an operation W of the
  point group reverses it, W·d = −d (ITA § 3.2.2.1.4 and Table 3.2.2.2, p. 739): the solutions of (W
  + 1)·d = 0 are the plane normal to a twofold axis, the normal of a mirror plane, the axis of a
  rotoinversion −4 or −6, every direction for the inversion. The sets that lie in no other are
  listed in the order of the symmetry directions along which their operations have the axis or
  normal (Table 2.1.3.1, p. 151), of those of one symmetry direction the smaller first, as print
  writes `[001]; [uv0]` of `-4`. The table is computed, and read by the tests only; its row `622`
  lacks [uv0]. Rules of the crate: equivalent sets stand together, where print parts the planes
  normal to [1-10] and to [110] of `432`; a set in letters is written in reduced echelon form, each
  letter named after its first index and positive there, `[2u,u,w]` for the printed [-2u-uw]; a
  single direction is written as the symmetry direction, in numbers. The polar axes are the axes of
  rotations that are polar directions, in the order and sense of the symmetry directions, as print
  gives them. A magnetic point group has those of its family group, time reversal reversing no
  direction. In the plane a rotation has no axis, so that there are no polar axes.
- **The zone axis** of two faces is the cross product h₁ × h₂, reduced: the zone law
  hu + kv + lw = 0 holds for both faces, and u : v : w are the minors of their indices (ITC
  Vol. C (2006) § 1.1.2, eqs. (1.1.2.7), (1.1.2.8), p. 4). Print fixes the axis up to its sign;
  that the sign follows the order of the faces, h₁ × h₂ and not h₂ × h₁, is a rule of the crate.

## Changes of coordinates

- A change (P, p) as ITA § 1.5.1.3 (p. 83) defines it: (a′, b′, c′) = (a, b, c)·P, the new origin
  at p in the old coordinates. Points x′ = P⁻¹(x − p), directions P⁻¹[uvw], Miller indices
  (hkl)P, the metric PᵀGP, operations W′ = P⁻¹WP, w′ = P⁻¹(w + (W − I)p) (§ 1.5.2, pp. 83–85).
  det P may be negative.
- **Cells of a lattice** are named as ITA Table 1.5.1.1 (pp. 77–80) names them; the Bravais
  lattices by their symbols (ITA Table 1.3.4.1, p. 39; the plane: Table 2.1.1.1, p. 143). The
  first cell of each kind is convention data, as ITA defines it; the others follow by rules
  (the comment of the module `basis/cells.rs`). A Bravais lattice is centred where its conventional
  cell holds more than one lattice point, by the centring type of the second letter of its symbol (ITA
  Table 2.1.1.2, p. 144; `S` stands for C, A, B or I, Table 2.1.1.1, p. 143, footnote ¶). ITA
  gives `hR` two descriptions (Table 2.1.1.1); the conventional cell of the crate is the triple
  obverse cell of hexagonal axes, rhombohedrally centred with three lattice points (Table 2.1.1.2,
  p. 144), so that `hR` is centred. The three monoclinic cells of an `hR` lattice with one
  centring, C₁–C₃ and A₁–A₃, are numbered by their unique axis, not as cell choices: they are
  centred alike, their unique axes the three twofold axes of the lattice (ITA Figs. 1.5.1.9,
  1.5.1.10, p. 82), where a cell choice of a monoclinic lattice keeps the unique axis and changes
  the centring. This naming is the crate's. The cell R from which Table 1.5.1.1 gives them (p. 79,
  "Triple hexagonal cell R, obverse setting") is R₁, obverse (caption of Fig. 1.5.1.9, p. 82).
- **Text form of a cell.** A cell that ITA Table 1.5.1.1 (pp. 77–79) names by a symbol is written by
  that symbol in ASCII (`C1`, `F2`, `H3`, `D1`, `R1`), the conventional and the primitive cell by
  `conventional` and `primitive`; both are read as every name is ("Names of the vocabulary"), a
  symbol also with the subscript of print (`C₁`). The types that hold any cell of an `hR` lattice
  (`RhombohedralCell`), of a centred orthorhombic lattice (`CentredOrthorhombicCell`), of a
  monoclinic lattice (`MonoclinicCell`) or of every lattice (`LatticeCell`) have no text form: print
  gives no symbol for all of their cells, and the crate makes up none.
- **P read from floating point.** An entry of P is the fraction it is written to rounding
  ("Fractions written to rounding"), else the simplest fraction within the tolerance of
  `Operations`, whose denominator must be at most Q, the largest q with q³ · tolerance ≤ 1 (46 at
  `EPSILON`, at most 2⁶²); any other entry is refused. The bound is the crate's: P is a change
  between lattice bases, whose entries are fractions such as 1/2 and 1/3, and a number that is
  no fraction (cos 30°) lies within the tolerance of one of the about 3Q²/π² fractions of a unit
  interval with a denominator of at most Q with a chance of about (6/π²) · Q² · tolerance, so that
  Q = tolerance^(−1/3) keeps that chance proportional to tolerance^(1/3), about 1.3 % at
  `EPSILON`. The test q³ · tolerance ≤ 1 is decided exactly on the binary values with a slack of
  3 · `f64::EPSILON`, the least that admits q for a tolerance meant as 1/q³ whose binary value
  lies a little above: written as a decimal and read (10⁻⁹ for q = 1000, one rounding), or
  computed in binary64 as (1/q)³ (1/q, then two products, at most (1 + 2⁻⁵³)⁵ above). A third or
  a sixth rounded to two or three places (0.333) is no fraction written to rounding: it is the
  third or sixth, whatever Q, where that lies within the tolerance (0.333 is 1/3 at 10⁻³), and is
  refused at every other tolerance, never read as the decimal 333/1000 or as another fraction.

## Fractions written to rounding

A number given in floating point, or as a decimal in the text of a change, is the fraction it is
written to rounding when it lies within 10⁻⁹ of a fraction with a denominator of at most 1000
(0.333333333 is 1/3, 0.375 is 3/8), a rounded third or sixth excepted (below). Both bounds are the
crate's, with these reasons:

- **10⁻⁹** is twice the rounding of a fraction written to nine decimals, so that such a fraction
  is read as itself, and far above the rounding of one computed in binary64.
- **1000** gives every decimal fraction of three places its fraction, while a number that is no
  such fraction lies within 10⁻⁹ of one with a chance of about 6·10⁻⁴: about 3·1000²/π² of them
  lie in an interval of length 1, each with a window of 2·10⁻⁹.

**A rounded third or sixth is refused.** A decimal of two or three places that is the rounding of a
third or a sixth to them, 0.33, 0.67, 0.17 and 0.83, 0.333, 0.667, 0.167 and 0.833, with any integer
part and either sign, may be that fraction or the decimal, 1/3 or 333/1000. An origin shift can
be any fraction, so that the number does not say which is meant, and the refusal names both. With
one place (0.3, 0.7) and for every other decimal of up to three places the decimal is read; with
four to eight places a third is no fraction written to rounding, since its denominator as a
decimal exceeds 1000, and from nine places on it is the third. The entries of P, which are read
within a tolerance besides, follow the same rule ("Changes of coordinates").

**A text and floating point.** A decimal of a text is decided on its digits, a number in floating
point on its binary value, both exactly, and they differ in two cases. A text gives its places, so
that `0.330` is 33/100, no rounding of 1/3 to three places; in floating point it is 0.33, whose
places are not known, and refused. And the rounding of binary64 decides at a distance of 10⁻⁹
itself, where 0.875000001 is no fraction as a text and 7/8 in floating point, and above 2²³, where
it approaches 10⁻⁹. A number within 10⁻⁹ beside a rounded third or sixth (0.3330000001) is refused
as that is, in both.

**A change and a translation.** `CoordinateChange::read` decides on the binary value and
`AffineOp::read` on the shortest decimal ("Translations written as decimals"), so that at a distance
of 10⁻⁹ itself 0.875000001 is 7/8 in an origin shift and is refused in a translation. The shortest
decimal is needed for a translation, whose rule asks for the places of the number, and would change
results of a shift above 2²³, where the shortest digits of a number can lie farther than 10⁻⁹ from
a fraction within that distance of its binary value.

## Translations written as decimals

The translation part of an operation is read from decimals, in the text of the operation (`z+0.333`)
and in floating point (`AffineOp::read`), as other programs write the operations of a space group.
Each component is a multiple of 1/24:

- the decimal itself, of any length (0.5, 0.25, 0.125);
- of three places or more, the multiple whose rounding to those places it is: 0.333 and 0.3333 are
  1/3, 0.667 is 2/3, 0.167 is 1/6, 0.083 is 1/12;
- of nine places or more, also the multiple within 10⁻⁹ of which it lies, the bound of "Fractions
  written to rounding", so that a value computed in binary64 and written with all its digits is
  read (0.6666666666666666, 0.33333333333333337).

Any other number is refused, among them one of two places (0.33) and one cut off instead of rounded
(0.666), and is given as a fraction; also 1/3 computed in single precision, which as a number of
double precision is 0.3333333432674408, 10⁻⁸ from 1/3, and is read when that is rounded to six
places. The places of a number in a text are those written, those of a number in floating point
those of the shortest decimal that is read as it; an integer in floating point is itself. The sign
stands before the decimal, and an integer part is part of it (−0.333 is −1/3, 1.25 is 5/4); the
value is not reduced modulo the lattice. The convention is the crate's, with these reasons:

- **1/24.** A screw rotation of 360°/n has the screw vector (p/n)·t, t a lattice vector and n = 2,
  3, 4 or 6 (ITA 2016 Table 2.1.2.1, p. 145), and the centring vectors have the denominators 2 and 3
  (ITA 2016 Table 2.1.1.2, p. 144). The translation parts of the general positions in the
  transcriptions of the crate have the denominators 2 and 4, those of Pnma, P4₂/mnm, P6₃/mmc and
  Ia3̄d (ITA 2006 Part 7, pp. 299, 469, 601 and 717), of the magnetic space group 51.14.400 (ITA
  2016 Table 3.6.3.2, p. 862), and of the plane and the frieze groups; those of the other space
  groups are not checked. 24 is the least common multiple of 2, 3, 4, 6 and 8, the last for the
  eighths that a shift of the origin to a special position gives (to 1/8,0,1/4, 24c of Ia3̄d,
  p. 717).
- **Three places.** From three places on every multiple of 1/24 has one rounding, where 1/8 = 0.125
  has two at two places, 0.12 and 0.13; and 24 of the 1000 decimals of three places in a unit
  interval are read, so that most mistyped numbers are refused.
- **An operation and a shift.** The rounded third is read here and refused in an origin shift: the
  translation part of an operation is one of few fractions, among which 0.333 stands for 1/3 only,
  while the origin of a coordinate system can be shifted by any vector.

## Tolerances

Every comparison of numbers of a caller takes a tolerance of the kind of object it compares, in
the metric of that kind; two objects count as equal when they differ by less than the tolerance.
A tolerance is finite, above 0 and below the bound of its kind. The default is `EPSILON` = 10⁻⁵:
operations rounded to six decimals pass with it in any orientation. The kinds, their metrics, the
bounds and the default are the crate's; the bounds of `Operations`, `Directions` and `Points` are
derived from their metrics, those of `MetricTensors` and `Components` are conventions.

| Kind            | Metric                                                                                    | Bound        | Reason of the bound                                                                                                                                                                                                                                  |
| --------------- | ----------------------------------------------------------------------------------------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Operations`    | per matrix entry                                                                          | √2/6 ≈ 0.236 | two orthogonal matrices of one time reversal in a group whose rotations have order at most 6 differ by at least √2/3 in an entry, so that a matrix lies within a tolerance below half of it of at most one element of the group                      |
| `Directions`    | Euclidean distance of the unit vector to the symmetry element                             | 1            | a unit vector lies within 1 of every subspace, the largest distance the metric measures                                                                                                                                                              |
| `Points`        | per coordinate in the lattice basis, modulo the lattice                                   | 1/2          | two points modulo the lattice are at most 1/2 apart per coordinate, the largest distance the metric measures                                                                                                                                         |
| `MetricTensors` | per entry of RᵀR − 1 for R = B·W·B⁻¹ ("Metric of a cell")                                 | 1            | a convention: a diagonal entry is the squared length of R·eᵢ less 1 for a Cartesian unit vector eᵢ, above −1, so that a tolerance of 1 or more would take every shortening along an axis for a kept metric                                           |
| `Components`    | per component of a tensor under its intrinsic symmetry, relative to its largest component | 1            | a convention: the largest component against a partner of zero deviates by 1, so that below 1 the largest component without its partner is refused; above it, up to 2, only a component and a signed partner of the opposite sign would be told apart |

- **A caller's tolerance** is used as given, never raised to `EPSILON`: operations rounded to six
  decimals pass at `EPSILON` and are refused at a tolerance below their deviation in the metric of
  `Operations`, with a message that says so. A fixed threshold applies only to numbers the crate
  made exact, a constant bound on the residual of their construction (`GUIDE.md` §4, "Bounds").
- **Degenerate input** is refused by one fixed bound, not by a tolerance: a basis or a cell,
  however it is given (by vectors or by its parameters), whose volume over the product of its
  edge lengths, V/(abc), in the plane the area over ab, sin γ, is at most 10⁻⁶ is degenerate. The
  volume of such a cell is at most a millionth of that of the rectangular cell with the same
  edges, which no cell of a crystal comes near, and the inverse of its basis loses six digits. The bound is the crate's; it holds
  whatever the unit of the lengths and their ratios.
- **A caller's Cartesian operations** are checked for orthogonality, closed into a group within
  the tolerance, and replaced by the exact group nearest to them, which every analysis of them
  uses (site symmetry, orbits, identification, tensor forms, the descriptions of its operations).
  This treatment is the crate's: print knows exact operations only.
- **The product table of a group made exact** is derived from the columns of its generators, as
  x(zg) = (xz)g, and each product of the caller's operations must lie within half the least
  distance (√2/6 per entry, the bound of `Operations`) of its entry, else the list is refused
  (`NoGroupWithin`). With small errors this is the table of the element nearest to each product.
  From errors of about 0.05 per entry on, at a tolerance of that size, a product can lie within
  half the least distance of two elements of its time reversal: a list that several groups, or
  several assignments of its operations to the elements of one, fit within the tolerance may then
  give one of them instead of an error, and which one can depend on the order of the list. Every
  result passes the checks of the group made exact: orthogonal and closed to its residual, no two
  elements within the tolerance, every operation of the caller within the tolerance of an
  element. The rule is the crate's.
- **The rotations of a Cartesian group** have the orders 1, 2, 3, 4 and 6 of the crystallographic
  point groups, or 5, as in the icosahedral groups. An operation of the caller, or an element the
  operations generate, whose rotation part (the matrix where it is proper, its negation where it is
  improper in three dimensions; a reflection of the plane has order 2) has another order is refused
  (`Error::NotCrystallographicOrder`): the bound of `Operations` and the bounds of the closure hold
  for such groups only, and a group with a rotation by 360°/7 is no crystallographic group. The
  order is read from the trace, N − 2 + 2 cos φ for a rotation by φ: within N times the tolerance
  for the operations of the caller, within N times the distance of near copies ("Bounds") for each
  element of the closure as it is found, and within N times `EXACT_GROUP_MATCH` for the group made
  exact, so that no group with another order is accepted. The trace tells an angle only to second
  order near 0° and 180°, and the window of the closure grows with the tolerance: a rotation by an
  angle so small that its powers stay within the window until the largest order is refused as
  `OrderExceeded`, and from a tolerance of about 0.01 on, where the window of the closure reaches
  the gaps between the traces of the orders, a closure of a rotation of another order may be refused
  as near copies (`NoGroupWithin`). The rule is the crate's.
- **Points** are compared per coordinate modulo the lattice ("Points in floating point"): of a
  plane group modulo ℤ², of a frieze group x modulo 1 and y as it is, of a point group as they
  are.

## Bounds

The numeric bounds of the crate are of three kinds: derived from the mathematics or from the
representation of numbers, a convention, or a threshold of a floating-point algorithm, derived
from the precision of binary64 where it can be and otherwise a convention whose margin a test
measures over every point group of the catalogue in random orientations. Each states its kind in
the module `tolerances`. The conventions, with their reasons (`EPSILON`, degenerate cells,
fractions written to rounding, translations written as decimals and the denominators of P read from
floating point above):

| Bound                          | Value | Reason                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ------------------------------ | ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Order of a caller's group      | 240   | the icosahedral point groups with time reversal, the largest finite groups of operations a caller is expected to give; a space group in its conventional cell has 192 elements at most modulo ℤ³, in the basis of a supercell more                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| Symmetry elements of a box     | 10⁶   | bounds the memory and time of one call: a list of 10⁶ elements, about 400 × 400 cells of `p6mm`, takes about 0.2 GB in the plane and 0.3 GB in space and some seconds to compute                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Residual of a group made exact | 10⁻⁹  | its orthogonality and closure per entry; every point group of the catalogue and the icosahedral group with time reversal, exact or rounded, are made exact to below 10⁻¹²                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Entries made exact             | 10⁻¹² | an entry of a group made exact this close to 0, ±1/2, ±√2/2, ±√3/2 or ±1 is that value, so that exact input stays exact; exact input comes within 10⁻¹⁴. Larger, it would set entries of a group made exact from rounded input that lie near such a value by right                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| Passes of the averaging        | 50    | the averaging and the square root of its metric settle in at most 3 passes for every point group of the catalogue and the icosahedral group with time reversal                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Near copies                    | 10    | two elements of a closure closer than ten times the tolerance (at most half the least distance of two operations) are one operation with two errors: products of operations within the tolerance stay within a few times it                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Orientation                    | 10⁻⁶  | a turned catalogue group matches the group made exact, and its axes the axes of that group, to about 10⁻¹⁵ for every point group of the catalogue                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Sweeps of Jacobi rotations     | 50    | the operator norm of the deviation of a caller's operation settles in at most 4 sweeps                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Rounding of an angle           | 32/64 | the roundings, in units of 2⁻⁵³, of an angle between directions or faces per unit of the condition of each image (32) and of the angle itself (64) (`tolerances`): derived as 9 and 23 for a basis right to rounding; larger for a cell from its parameters, whose entries carry the cancellation of q and z, so that its error is bounded only by a term in the product of the two conditions; the linear bound is kept, as it holds for every angle that symmetry fixes in an ordinary cell, where a quadratic one would take angles for multiples over a much wider range. In a cell whose edges lie nearly on one line or nearly in one plane, or with edges below about 10⁻³⁰⁹, an angle may stay as computed next to the multiple |

## Metric of a cell

The Bravais group of the lattice L of a cell is Aut(L), the integer matrices W with WᵀGW = G
(ITA 2016 § 1.3.3.1, p. 29). Within a tolerance, W lies in it where R = B·W·B⁻¹, W in the
Cartesian frame of the cell, is orthogonal to within the tolerance: the largest entry of
|RᵀR − 1| below it. RᵀR = 1 holds exactly where WᵀGW = G, and the measure depends neither on the
unit of the lengths nor on the basis in which the cell is given; it is the crate's. Where a basis
is given with a group (the Wyckoff distances), every operation of the group must lie in the
Bravais group of its lattice in this measure.

## Site symmetry of Cartesian directions

- **A Cartesian direction** within a tolerance, under the Cartesian group of a setting of a point
  group or a caller's, lies on the most special symmetry element of the group nearer to it than
  the tolerance (the fixed space of the most operations: a rotation axis, a mirror plane, the
  whole space), of equally special ones the nearest; its site symmetry and orbit are those of the
  direction set onto it. This rule is the crate's: print knows directions only as exact ones; a
  direction within the tolerance of several elements gets one answer, the greatest site symmetry
  the tolerance admits.
- **Its Wyckoff position** under a setting is that whose orbit holds the fixed set of this site
  symmetry, the position of the points on the direction set onto its element. The position `o`, the
  origin where it is a position of its own, is that of no direction. The position of a direction
  follows from its site symmetry, not from the coordinates of a point on it, whose distance is
  another ("Points in floating point").

## Crystal forms

One computation in every dimension (ITA § 3.2.1.2.2, p. 723): a face of N dimensions is a row h
acted on as h·W, a face (hkl) in space, an edge (hk) in the plane, a point (h) on the line; the
faces of a form are an orbit of the point group. The crystal classes, the plane point groups and
the point groups of one dimension have crystal forms; what a family decides (the setting of its
holohedry, the basis it is given in, the order of its faces and the convention data) its catalogue
binding gives. The holohedry on whose symmetry elements the limiting forms lie is computed alike in
every dimension: of the holohedries of the lattice systems on whose lattices the group acts (ITA
§ 1.3.4.4.2 and Table 1.3.4.1, p. 39), the one of the highest order. A group of every crystal
system but the trigonal one acts on the lattices of one lattice system, whose holohedry it is; a
trigonal class acts on hexagonal and on rhombohedral lattices, and its holohedry is the hexagonal
one, `6/mmm`, not `-3m`: "for the trigonal point groups, the hexagonal holohedry" (ITA
§ 3.2.1.2.2, p. 723).

- **Types of crystal forms.** The types of each dimension are vocabulary: the usual English names,
  the number of faces and the eigensymmetry. A type is written by the first of its names in lower
  case (`pedion`, `tetragonal prism`, `rhomb-dodecahedron`, `pair of parallel edges`) and read by
  all of them ("Names of the vocabulary"); `pentagon-icositetrahedron`, the third name of the
  pentagon-trioctahedron in ITA Table 3.2.3.2 (p. 767), which Table 3.2.1.3 lacks, is only read and
  not listed among its names. In space the 47 types of ITA Table 3.2.1.3 (pp. 724–726), the
  eigensymmetry the crystal class it is, written as its key (`-6m2` where ITA prints `-62m`), and
  `∞m`, `∞/mm` for the pedion and the pinacoid; in the plane the ten types of ITA Table 3.2.3.1 (pp.
  742–744), from `single edge` to `dihexagon`, the eigensymmetry a plane point group (`single edge`
  and `pair of edges` `m`, `pair of parallel edges` and `rhomb` `2mm`, `square` and `ditetragon`
  `4mm`, `trigon` and `ditrigon` `3m`, `hexagon` and `dihexagon` `6mm`), a rule of the crate, as
  print gives none; on the line `pedion` (one point, eigensymmetry `1`) and `pinacoid` (two points h
  and −h, eigensymmetry `m`), a rule of the crate ("Groups of one dimension").
- **The type of a form** is the one type of its dimension with its number of faces and its
  eigensymmetry, the orthogonal maps that permute its faces, computed exactly in a metric of the
  faces of its crystal family with no special ratio of lengths and no special angle (the average
  over the holohedry of a fixed positive definite form): with c = a a tetragonal dipyramid on
  (hhl) would be an octahedron, and ITA defines the types without such a ratio. Faces that span
  fewer than N − 1 dimensions have a Curie group, the eigensymmetry of the pedion and the pinacoid
  of space. Where number and eigensymmetry do not tell two types apart, the geometry each name
  states does: the rotation about the normal of a mirror through a face, and for the cubic forms
  on (hhl) the condition |h| < |l| or |h| > |l|, which the type carries (`hhl_condition`).
- **Forms of a point group** as ITA Tables 3.2.3.2 (pp. 745–769) and 3.2.3.1 print them: by Wyckoff
  position; for each its basic form (for the cubic faces (hhl) two, |h| < |l| first), then its
  limiting forms: the forms on a subspace of the faces of the position, fixed by an operation of the
  holohedry or an intersection of such subspaces, whose faces have the face symmetry of the position
  and that are of another type than the basic form; a subspace of another limiting form of the same
  type adds none. ITA states no order of the limiting forms; the crate's: more free indices first,
  then the faces parallel to the last axis (to c, in space outside the cubic crystal family), then
  by the letter of their position in the holohedry, descending. Where ITA departs from it (32: the
  trigonal dipyramid before the rhombohedron), the order is convention data (`LIMITING_ORDER`). The
  origin `o` is no position of faces.
- **The form of a face** is the one of these forms that its orbit is, a limiting form where the face
  makes one: that of the general faces of the least space that holds the face, of the spaces fixed
  by operations of the holohedry and their intersections; for the cubic faces (hhl) the condition on
  the indices decides between the two forms of the space.
- **First faces.** The basic form of a position lies on its first face: the face the site symmetry
  of the first coordinates of the position fixes; with hexagonal or rhombohedral axes, of the faces
  of its orbit the one with the smallest greatest coefficient, then the greatest coefficients in
  reading order. The first face of a limiting form is, of the faces of its orbit, first one whose
  pivots are 1, then one in the first face of the basic form, then by the order of the family: the
  same as for the basic form with hexagonal or rhombohedral axes; in the cubic crystal family the
  smallest greatest coefficient, the fewest negative and non-zero coefficients, the latest pivots
  (`0,k,l`, `h,h,l`); otherwise the same with the earliest pivots. In the plane this gives the edges
  ITA prints (`m` `1,0`; `3m1` `1,1,-2`; `31m` `1,0,-1`). Where ITA prints another face of the orbit
  (32, 3m and -3m with rhombohedral axes), the choice is convention data (`FIRST_FACES`,
  `FIRST_LIMITING_FACES`); the plane and the line have none.
- **Indices.** A single face is written with numbers (`1,0,0`, `1,0`, `1`), a subspace of faces
  with the parameters h, k, l named after its pivots (`h,h,l`, `h,k,2k-h`); in the hexagonal
  coordinate system, hexagonal axes in space, Bravais–Miller indices (`h,0,-h,l`, `1,1,-2`).

## Groups of a list of operations

- **The point group** of a caller's operations, Cartesian or in the basis of a lattice, is a point
  group of the catalogue of their dimension: a point group of one dimension, a plane point group,
  a crystal class or, with time reversal, a magnetic point group. It is named by how often each
  combination of determinant, trace and time reversal occurs among its operations, which differs
  for every group of a family; for operations in the basis of a lattice it is the group of their
  linear parts (ITA § 1.3.3.1, p. 28), in any basis of the lattice.
- **The setting** of a caller's Cartesian group is the first setting of the catalogue whose
  operations, in the frame of "Cartesian frame", it equals within the tolerance; a group in
  another orientation has none, a rule of the crate, since a Cartesian group meets the settings
  only through that frame. A group that every rotation leaves unchanged (`1` and `-1`, also with
  time reversal, the rotations of the plane, the groups of one dimension) has its setting in every
  orientation. A setting on rhombohedral axes has the same Cartesian operations as one on
  hexagonal axes, which stands before it. The setting of operations in the basis of a lattice is
  the first setting of the catalogue whose operations their linear parts are, each with its time
  reversal, and none where no setting has them, a rule of the crate.
- **The change of basis** P of the point group of operations in the basis of a lattice ℤᴺ, with
  P⁻¹WP their linear parts for the matrices W of the standard setting, is the change of the
  setting whose operations they are, where there is one ("Settings"), so that a setting and the
  identification of its operations agree; such a change is unique only up to the normaliser of the
  group, and the one of the setting is the one ITA prints. Else it is that of the smallest cell of
  the form of the standard setting in their lattice, a rule of the crate: the columns of
  Q = P⁻¹ are the basis vectors of the standard setting in the caller's basis, lattice vectors,
  so that Q is an integer matrix, and det Q > 0, so that the handedness is kept. Q has the least
  determinant, the number of lattice points in the cell, and of those its columns, one after
  another, are each the shortest (the least sum of the squares of its entries), then the first in
  reading order with 1 before 0 before −1: `m` in the basis (a, −10a + b, c) has Q with the
  columns (1, 0, 0), (10, 1, 0), (0, 0, 1). So a group in a primitive basis of a centred lattice
  has the conventional cell of ITA Table 1.5.1.1 (pp. 77–80): 2 lattice points for I, C, A and B,
  3 for R in hexagonal axes, 4 for F; and `31m` in another basis of its lattice, in the plane or
  in space, whose standard setting is `3m1`, a triple hexagonal cell H (Table 1.5.1.1, rows 25
  to 27). Such a P exists for every
  group, since two rational representations of a finite group with one character are equivalent
  over ℚ.
- **The orientation** R of a caller's Cartesian group, with R·C·Rᵀ its operations for the
  operations C of the standard setting, is found from axes, a rule of the crate: the axis of an
  operation W is the line that det(W)·W fixes where that has order 2 or more and fixes a line (in
  space the axis of the rotation part, for a reflection its normal; in the plane the normal of a
  reflection), turned for order n ≥ 3 so that the rotation is by +360°/n about it ("Axes of
  operations"). The last axis of highest order among the operations of the standard setting and
  the last of highest order not parallel to it are matched with axes of the same kind of the
  caller's group at the same angle, in the order of its elements, each twofold one with both
  signs. R carries the orthonormal frame of the one pair onto that of the other, each with its
  first row along the first axis, then rows by Gram–Schmidt from the second axis (or the basis
  vectors least along the first) up to N − 1 rows, and the last row normal to the others: in
  space the second row lies in the plane of the two axes, in the plane it is the first axis turned
  by +90°, so that the second axis only selects the candidates. The first R of determinant 1 that
  carries every operation onto one of the group is taken. A group without axes has R = I.
- **The space group** of a caller's operations in the basis of a lattice ℤᴺ, the group of the
  catalogue with a lattice of full rank (a line group, a plane group), is read in a conventional
  cell of their lattice (for the plane ITA Table 2.1.1.1, p. 143), or in another basis that the
  changes below reach, independently of the origin: it is the group of their point group whose
  standard setting a change of coordinates (P, p) carries onto the operations modulo ℤᴺ. P is the
  identity or else the first matrix of determinant 1 with entries from {−1, 0, 1}, in reading
  order (−1 < 0 < 1), with which some origin carries the standard setting onto the operations; p
  is the least such origin in [0, 1)ᴺ, by its coordinates in order. Two groups of the catalogue
  differ by more than a change of determinant 1, so that one group at most is carried. Its
  setting is given where the change is the identity. In the plane a rectangular group with its
  axes exchanged has P the quarter turn (a′, b′) = (b, −a), and `cm` in the basis (−a, −a − b)
  of its lattice has that basis as P. The choice of P and p is the crate's.
- **The point group of a site symmetry** is the point group of the operations of its
  site-symmetry group by the rules above, each with its time reversal, so that a site of a
  magnetic group has a magnetic point group: of a lattice direction, a face, a point of a point
  group and a Cartesian direction the operations themselves; of a point of a group with
  translations their linear parts (W, w + t) ↦ W (ITA § 1.3.3.1, p. 28), its change one of basis,
  (P, 0). The point group acts about the point, which the site symmetry gives, not about an origin
  moved into the change: a point operation with a shift of origin would gain a translation part
  (ITA § 1.5.2, p. 84) and be no point operation. The change (P, −P·x), with x the point, carries
  the standard setting written as affine operations (W, 0) onto the site-symmetry group. The point group of a site of a frieze group is a
  plane point group, that of a point of the line a point group of one dimension.
- **Two rules of change**, since the point group and the space group compare different things. The
  point group compares linear parts only, which do not see the lattice: every cell of it carries
  them alike, a centred one of several lattice points included, and the smallest cell of the form
  of the standard setting is taken: the conventional cell, primitive or of a centred lattice (I, C,
  A, B, F, R), or another cell of ITA Table 1.5.1.1 such as H. The space group compares
  translations modulo the lattice ℤᴺ of the caller's basis and has an origin: a change that keeps
  ℤᴺ has an integer P of determinant ±1 (1, so that the handedness is kept), and the origin p is
  found with it; a cell of more lattice points would read the operations modulo another lattice.

## Wyckoff positions

One rule in every dimension and for every rank of the lattice, the point groups (rank 0, the
lattice {0}) included: the Wyckoff positions are positions of points. A family whose letters or
first representatives the rule does not give brings them as convention data. The point groups are
those of ITA Table 3.2.3.2 (pp. 745–769) for the crystal classes and Table 3.2.3.1 (pp. 742–744)
for the plane point groups; their faces and edges are a question of the crystal forms ("Crystal
forms").

- **Special positions** are the orbits of the flats F = Fix(Stab F) modulo the lattice: the sets of
  points fixed by a site-symmetry group, found by intersecting, from the whole space on, a flat with
  the points an operation fixes with a lattice translation. The multiplicity is the order of the
  group, the centring included, over that of the site symmetry (ITA § 1.4.4.2, p. 63).
- **The origin of a point group** whose only fixed point it is (the fixed space of the whole group
  is {0}) is a position of its own, `o`, last: multiplicity 1, the site symmetry of the group, the
  coordinates 0,0,0 (0,0 in the plane, 0 on the line), as ITA Tables 3.2.3.1 and 3.2.3.2 print
  it. In a polar group the origin lies in the position of the fixed points of the group (`4mm` a,
  0,0,z); it has no position of its own.
- **Letters** run by multiplicity (ITA § 1.4.4.2, p. 63), then by dimension, then by a key: of a
  point position the point of its orbit lowest compared from the first coordinate (periodic
  coordinates in [0, 1)); of a flat position the least key of its flats: its pivots (the
  coordinates its parameters are named after), the number of non-zero components of its
  directions, their largest magnitude, their number of minus signs, and its constants at the
  coordinates that are no pivot, written as below. ITA states no rule beyond the multiplicity (its
  letters follow the order of its data file, § 2.1.4, p. 173; the letter "is merely a coding
  scheme", § 2.1.3.11 (ii), p. 162; § 3.2.1.2.3, p. 727); this rule, the crate's, gives the
  letters of the line, frieze and plane groups, of the plane point groups and of most crystal
  classes. Where it departs from ITA Table 3.2.3.2 among positions of equal multiplicity and
  dimension (`mmm`, `422`, `4mm`, `4/mmm`, `-6m2` in both settings, `6/mmm`), their oriented
  symbols in letter order are convention data (`LETTER_ORDER`), all positions of such a tie or
  none. The letters are `a` to `z`, then `α` (Pmmm 8α, ITA 2006 p. 263).
- **First representatives.** Of a point position the point of the orbit lowest compared from the
  last coordinate, its periodic coordinates in (−1/2, 1/2]; of a flat position the flat of the
  least key. ITA typed its first representatives by hand (§ 2.1.4, p. 173); where it chose
  otherwise, the family gives them as convention data (of the crystal classes
  `FIRST_POINT_EXCEPTIONS`; none in the plane).
- **Settings of a point group ITA does not print** (`2mm`, `m2m`, monoclinic unique axis a; `11m` in
  the plane) have the positions of the setting they are derived from carried into their frame, each
  with the letter it has there, a rule of the crate.
- **Coordinates.** A flat is written with each parameter named after its pivot, the first non-zero
  component of its direction in reduced echelon form, the constant 0 at each pivot (`x,x+1/2`,
  `1/2,y`, `x,2x,z`, `1/8,y,-y+1/4`); its other constants in [0, 1) in the periodic coordinates and
  as they are in the others. The further coordinates are the images of the first under the
  operations of the (0,…,0)+ set in their order, an image left out that repeats one before it
  modulo the lattice and the centring (§ 2.1.3.11 (iv), p. 162).
- **Oriented site-symmetry symbols** (§ 2.1.3.12, p. 163) are read along the symmetry directions of
  ITA Table 2.1.3.1 (p. 151), in the plane after the rotation point: per set of directions the
  entries of a full symbol along each orbit of its directions under the site-symmetry group (`m`,
  `2`, `-4`, `-3`, `-6`, `2/m`), a dot for a set without one; an entry `n/m` is written `m` where
  the short symbol of the site-symmetry group writes it so (§ 2.1.3.4, pp. 151–152: 2, and 4 where
  the site-symmetry group is cubic) and the elements the symbol then names generate the
  site-symmetry group (`m.mm`, but `2/m..`; `m-3m`, but `4/mm.m` for Pm3̄m 3c, ITA 2006 p. 673); a
  site-symmetry group of the inversion alone is `-1`. Within a set the entries of a group with
  translations stand as a point-group symbol orders them: the higher order first, of equal order a
  rotation, then `n/m`, then a rotoinversion, then `m` (`m.2m` for P4₂/mnm 4f and 4g, § 2.1.3.12, p.
  163); the positions of the crystal classes keep the order of the directions, as ITA Table 3.2.3.2
  prints them (`m.m2`, p. 752). Checked against ITA 2006, Part 7, for Pnma, P4₂/mnm, P6₃/mmc and
  Ia3̄d (`references/itc/vol-a-2006-space-group-operations.md`). The cubic space-group tables follow
  neither order within a set (Pm3̄m 12h `mm2..`, 12i `m.m2`, p. 673): a family of three dimensions
  brings the order of its symbols as convention data, as it brings its letters.
- **A point's position** is the one whose orbit holds the fixed set of its site-symmetry group. Its
  site-symmetry operations are those that fix its first coordinates.

## Points in floating point

In every dimension and for every rank of the lattice, a point group (the lattice {0}) included. A
point is taken modulo the lattice: its periodic coordinates modulo 1, the others as they are.

- **The distance per coordinate** of a point to a set of points is the least, over the points of
  the set and of its lattice translates, of the largest coordinate difference in the lattice basis:
  the maximum norm of the lattice coordinates, the metric of `Tolerance<Points>`. To a point it is
  the largest of the coordinate differences, to a line or a plane the least such amount over its
  points. This metric is the crate's.
- **Setting onto a set** without a basis is one projection: onto the point of the set at that
  distance, and where several are, onto the one nearest in the Euclidean norm of the lattice
  coordinates. Onto a point its coordinates; onto a line or a plane parallel to coordinate axes its
  fixed coordinates, the others the caller's; onto a line of the plane not along an axis both
  coordinates move by the same amount; onto the line x,x,x the point t,t,t, t halfway between the
  largest and the least coordinate. This projection is the crate's.
- **A point in floating point** is set onto the most special Wyckoff position (the smallest
  multiplicity) within the tolerance, of those of equal multiplicity the nearest, of those equally
  near the one whose point it is set onto is nearest in the Euclidean norm of the lattice
  coordinates, and of those the one whose point is least, modulo the lattice, compared from the
  first coordinate on; its site symmetry and orbit are those of the point set there, so that the
  three answers agree. The candidates are the fixed sets of the site-symmetry groups modulo the
  lattice, as "Wyckoff positions" finds them, intersections of elements included (a centre on a
  mirror plane, the point where axes meet). A caller's group sets the point onto the fixed set of
  one of its site-symmetry groups by the same rule. The tie rule is the crate's; print does not
  settle it.
- **Wyckoff distances** give, for every position in ITA's order, the nearest point of its point set
  (the fixed sets of its orbit, the centrings included, with all their lattice translates; the whole
  space for the general position) and the distance to it: per coordinate without a basis, Euclidean
  in the metric of a basis with one, which every operation of the group must keep ("Metric of a
  cell") within the tolerance, which is refused without a basis; of points equally near per
  coordinate the one nearest in the Euclidean norm of the lattice coordinates, and of points equally
  near (in that norm, or in the metric) the least, compared from the first coordinate on, a rule of
  the crate.

## Asymmetric units

The asymmetric unit of a group with translations is the one its family prints: the plane groups ITA
2016 Chapter 2.2 (pp. 176–192; § 2.1.3.8, pp. 159–160), the frieze groups ITC Vol. E (2010) Part 2
(pp. 32–38; § 1.2.8.1, p. 15), the line groups D. B. Litvin, _Magnetic Space Groups_ (2007), Table
3-1D. Its inequalities are convention data, in their printed order: a double inequality gives one
per bound, the lower first, a `min` or `max` one per argument. The region they bound is computed
from them in every dimension.

- **The text** of a unit is the printed one, its conditions separated by semicolons: `0 ≤ x ≤ 2/3; 0
  ≤ y ≤ 2/3; x ≤ 2y; y ≤ min(1 - x, 2x)` (p3m1). One rule gives it from the inequalities, for every
  plane group and frieze group that of print. An inequality is solved for the last coordinate with a
  positive coefficient, which it bounds from above (`x ≤ 2y`, `y ≤ 1/2 - x`), otherwise for the last
  coordinate it holds, bounded from below (`0 ≤ y`). A bound is written with the constant first and
  the positive terms before the negative ones, over one denominator where a coefficient is a
  fraction (`(1 + x)/2`, `x/2`). An upper bound joins the inequality before it where that one bounds
  the same coordinate, a lower bound to a double inequality, an upper one that closes none to a
  `min`. A direction without a bound is not mentioned, as in print (`0 ≤ x ≤ 1`, a strip). The unit
  `0 ≤ z ≤ 1` that Litvin prints for the line group `p1` is written in x, the coordinate of the
  line. A `max` (`max(x,-x,y,-y) ≤ z` of Ia-3d, ITA 2006 p. 716) is decided with a family of three
  dimensions. A unit is only written. A single inequality is read as well, with `≤` or `<=`, solved
  for any coordinate or for none, and brought to integers without a common factor.
- **Vertices and directions.** The region is the convex hull of its vertices plus the cone of its
  directions (Minkowski and Weyl). A region that holds whole lines (the strip 0 ≤ x ≤ 1 of a
  frieze group) has as vertices those of its section with the coordinate subspace through the
  origin on which the coordinates of the free columns of its inequalities are 0 (the strip:
  0,0 and 1,0), and among its directions both senses of the lines. A direction is the shortest
  integer vector along it. This choice of the section is the crate's.
- **Facets.** A facet is named by the first inequality, in printed order, that holds it with
  equality, so that an inequality that holds no facet (`x ≤ 2/3` of `p3`) names none.
- **Order.** In the plane the vertices run along the boundary counter-clockwise (from a towards b):
  a bounded unit from its lowest vertex (the smallest y, then the smallest x), an unbounded one
  from the vertex where the boundary comes in from infinity, the inside on its left; a strip,
  whose vertices share no edge, by the rule of the other dimensions. In every other dimension the
  vertices, and in every dimension the directions, are ordered by the last coordinate, then by the
  one before it. The order is the crate's; the order along the facets of a region in space is
  decided with a family of three dimensions.

## Plane groups

- **Wyckoff positions** as ITA Chapter 2.2 prints them, by the rule of "Wyckoff positions". The two first representatives of `c2mm` ITA chose otherwise are
  convention data (`0,1/2` and `1/4,1/4`): the orbit of `c2mm` b, {0,1/2; 1/2,0}, is also that of
  `p2gg` b, which ITA prints as 1/2,0, so that no rule on the orbit gives both.
- **The asymmetric unit** is ITA's printed block "Asymmetric unit" as convention data: its
  inequalities in printed order, each with integer coefficients without a common factor.

## Frieze groups

ITC Vol. E, 2nd ed. (2010), Part 2, pp. 32–38. One setting per group, (ab): the lattice
translations are ℤa, a along x. The symbols, origins, Wyckoff positions and asymmetric units are
those printed there.

- **Point group.** The point group of a frieze group is a plane point group (Vol. E Table 1.2.1.3,
  p. 6: 1, 2, m, 2mm) in the setting whose operations are its linear parts. The plane point group
  `m` has, besides its setting of ITA with the reflection x̄,y (that of `p1m1`, Vol. E p. 34), the
  setting `11m` with the reflection x,ȳ, that of `p11m` and `p11g` (pp. 35–36). The linear parts of
  `p2mm` and `p2mg` (pp. 37–38) are the setting of `2mm` of ITA.
- **Symmetry directions.** The oriented site-symmetry symbols of a frieze group read along the
  symmetry directions that Vol. E Table 1.2.4.1(b) (p. 8) gives by its crystal system, those of its
  conventional coordinate system (Table 1.2.1.3, p. 6; "Classifications"): the rotation point, then
  for the rectangular groups [10] and [01] of the conventional basis (ab); the oblique groups have
  the rotation point alone. The Hermann–Mauguin symbol of every frieze group has its positions along
  [10] and [01], the directions of the basis (ab), a convention of Vol. E: where no symmetry element
  lies along them it writes `1` there ("Crystallographic symmetry directions that carry no symmetry
  elements are denoted by the symbol '1'", § 1.2.4, p. 8), so that the oblique `p211` writes `1` at
  both; `p1`, with no symmetry beyond its translations, has the one entry `1` (p. 8).
- **A name in common use.** The symbol of the second group in the sense of ITC is `p211` (Vol. E
  Table 1.2.17.1, p. 22), and the crate writes no other. `p2`, common in the literature
  (F. M. Brückler, _Mathematische Grundlagen der Kristallographie_ (2019), Fig. 4.113, p. 179) and
  printed by Vol. E as the Patterson symmetry of `p1` (p. 32), is read as `p211`. Other such names
  are not read: some are ITC's symbols of another group, as `p1m1` for the group with the mirror
  line along a (ibid., Fig. 4.114), which is `p11m` in ITC.
- **Points.** A point is taken modulo ℤa: x modulo 1, y as it is, and a multiplicity counts the
  points per period a. The rules of "Plane groups" and "Points in floating point" hold with y kept
  as it is; in a basis (a, b) the Wyckoff distances are Euclidean in its metric.

## Groups of one dimension

ITA § 2.1.3.16, p. 172; D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D. One setting per
group: the lattice translations are ℤa, a along x. One dimension has one crystal family, one
crystal system and one Bravais lattice, which need no name ("No name or common symbol is required
for any of them"): the families have none, and their lattice letter is `p`.

- **Operations.** The point group `m` holds the reflection x̄ through the origin, which is −I:
  `m` ≡ `-1`, and `pm` ≡ `p-1`. The origin of `pm` is on a reflection point, its operations
  (1|0) and (m|0) (Litvin, Table 3-1D).
- **Symbols.** A symbol has one position, the direction [1] of the line, with `m` where the
  reflection is in the group and `1` where it is not; the full symbol of a line group spaces its
  lattice letter (`p m`), a rule of the crate, as print writes none. The spellings `-1` and `p-1` (`1̄`, `p1̄`) are read as `m` and `pm`; the
  crate writes `m` and `pm`.
- **Properties.** `m` (≡ `-1`, ITA § 2.1.3.16) is centrosymmetric and the Laue class of both point
  groups; `1` is polar and enantiomorphic.
- **Wyckoff positions of the point groups** are positions of points, by the rule of "Wyckoff
  positions": of `1` the general position `a`, `x`; of `m` the general position 2a `1` at `x`,
  `-x` and the origin 1o `m` at `0`. Print lists none for these groups: the positions follow the
  rule of two and three dimensions, a rule of the crate.
- **Crystal forms of the point groups** follow the rule of "Crystal forms", a rule of the crate
  as print lists none: a face is a point h ≠ 0 of the line, written `1`; of `1` the form 1a, a
  `pedion` (one point, eigensymmetry `1`); of `m` the form 2a, a `pinacoid` (the points h and −h,
  eigensymmetry `m`); the origin 1o is no position of faces.
- **Points of the line groups.** A point is taken modulo ℤa, x modulo 1. Its site symmetry and
  orbit are those of the operations of the group: in `pm` the points 0 and 1/2 have the site
  symmetry `m` and multiplicity 1, every other point the site symmetry `1` and multiplicity 2
  (Litvin, Table 3-1D: positions 1a, 1b, 2c). The Wyckoff positions follow the rule of "Wyckoff
  positions", which gives these letters: `pm` 1a `m` at `0`, 1b
  `m` at `1/2`, 2c `1` at `x`, `-x`; `p1` 1a `1` at `x`.

## Tensors

- **Kind of a tensor.** A rank from 0 to 4; polar (transforms with R) or axial (with det(R)·R); for
  a magnetic point group time-even or time-odd (the terms of ITC Vol. D: a time-odd tensor changes
  sign under an operation combined with time reversal); and its intrinsic symmetry, the symmetry
  under permutations of its own indices, named by what it is, with its Jahn symbol as Gallego et al.
  (_Acta Cryst._ A75, 438 (2019), pp. 439–440) write it. Their names in text, the crate's: `polar`,
  `axial`; `even`, `odd`; `general` (no intrinsic symmetry), `symmetric first pair`,
  `symmetric last pair` (rank 2 or more; at rank 2 both a symmetric tensor), `totally symmetric`
  (rank 2 or more), `antisymmetric` (rank 2), `symmetric pairs` (rank 4, both pairs symmetric, not
  exchangeable), `symmetric pairs exchangeable` (rank 4, the pairs exchangeable too). The crystal
  classes take time-even tensors only.
- **Order of kinds of tensors**, a rule of the crate wherever kinds of tensors are listed: by time
  parity (even before odd), then by rank, then polar before axial, then by intrinsic symmetry.
  Intrinsic symmetries are ordered by the criteria that apply to them: by the least rank at which
  they apply; within one rank a symmetry that implies another after it (`totally symmetric` after
  `symmetric first pair` and `symmetric last pair`, `symmetric pairs exchangeable` after
  `symmetric pairs`); where neither implies the other, symmetric before antisymmetric and the first
  pair before the last. This gives the order of the names above.
- **Components** of a tensor of rank n in N dimensions are numbered by the flat index
  i₁·Nⁿ⁻¹ + … + iₙ in base N, with x, y, z = 0, 1, 2, the first index varying slowest (in three
  dimensions xyz of rank 3 is 5), a numbering of the crate.
- **A form** is the space of allowed tensors as the rows of a basis in reduced row echelon form,
  one row per free parameter. The parameter of a row is its pivot, the lowest component that is
  independent of those before it. This rule is the crate's: the tables of ITC Vol. D name the
  components of a form by other criteria, sometimes others for the same space (Λ₂₂ where the rule
  gives xxy); the space, the number of parameters and every relation between components are the
  same. A form is Cartesian, so it depends on the setting.
- **Classes of components** of a form: components are in one class where they are proportional in
  every allowed tensor, each with its factor against the first of the class; a component in no class
  vanishes. A class begins with each parameter and is independent; every other is a sum of
  independent classes, with two terms or more. So ITC Vol. D § 1.1.4.10.6 (pp. 27–29) draws its
  forms: linked marks are a class, the mark ⊗ is a sum. Which class of a sum is the dependent one
  follows from the choice of the parameters, the crate's: xyyx = xxxx − xxyy − xyxy, where Birss,
  _Symmetry and Magnetism_ (1966), Table 4f, writes the sum as xxxx. In a totally symmetric tensor
  the three are equal, so that xxyy = xxxx/3, one class. The basis gives every component as a sum of
  the parameters. The smallest terms, in a tensor of length 1, that add up to at most the threshold
  of "Numbers" below, the one by which the parameters are chosen, are left out. A component vanishes
  where it is, in a tensor of length 1, at most the threshold, or where no term is left; with one
  term it is in the class of that parameter, with more it is in the class to which it is
  proportional within the threshold, or determined by the sum. The threshold is that of the errors
  of the operations of a caller's group, and at least about 10⁻⁸, by the residual of a group made
  exact: a smaller difference of two components is in the basis and not in the classes, and near the
  threshold two proportional components, equal ones too, can lie in two classes, where one is within
  the threshold of a class and the other is not, or each is nearer to another.
- **Numbers.** A form has as many parameters as the invariant tensors have dimensions, d, the trace
  of the projection P onto them, rounded. The components are taken in their order; a component is
  a pivot where its remainder after the pivots before it lies above one threshold. The remainder
  of a component c is |P·ρ|/|ρ| for its relation ρ = e_c − Σ βₐ·e_a to the pivots a before it,
  fitted by least squares: 0 where every allowed tensor keeps the relation, so that c depends on
  them. The threshold bounds the error of P and of the fit, derived from the deviation of the
  operations from an exact group, the precision of binary64, the rank and the dimension. For the
  catalogue the deviation is the rounding of its operations; for a caller's group it is the
  deviation of the caller's operations from the group made exact, as far as the exact group the
  caller means may lie from it, together with the residual to which that group is made exact
  ("Bounds"). A component independent of those before it by less than the threshold is no
  parameter, and a form whose pivots are not d is refused. An entry of a form of the catalogue
  within 10⁻⁹ of a multiple of 1/6 is that multiple, so that the forms of the point groups in
  their settings come out exact: 6 is the least common multiple of the denominators of their
  entries (0, ±1/3, ±1/2, ±1, ±2), and the bound 10⁻⁹ is the crate's. The entries of a form of a
  caller's group are kept as computed. The moments at the Wyckoff positions of a magnetic point
  group are no forms: they are exact, along the basis vectors ("Magnetic groups").
- **Voigt's notation** as ITC Vol. D § 1.1.4.10 (pp. 24–27) defines it: a symmetric pair ij
  becomes α = 1 … 6 for 11, 22, 33, 23, 31, 12 (eq. (1.1.4.6)). ITC fixes the factor of the
  components α = 4, 5, 6 per quantity, 2 (the strain, d, Λ, s, Q) or 1 (the stress, e, c, p), so
  the caller gives one factor per pair. A named property gives ITC's factors where they are
  unique: the piezomagnetic Λ `[2]` (eq. (1.5.7.4), p. 134); the piezoelectric tensor has none,
  since it is also the susceptibility of second-harmonic generation, which ITC contracts without
  the factor 2 (§ 1.7.2.2.1.3, p. 185, eq. (1.7.2.41)).
- **Time reversal.** A grey group contains time reversal, so its time-odd tensors vanish and its
  time-even forms are those of its class: it is the group of a crystal without magnetic order
  (ITC Vol. D eq. (1.5.2.1), p. 110). A white group has no operation with time reversal, so its
  time-odd forms equal its time-even ones: it is a group of a magnetically ordered crystal, as the
  black-and-white groups are. Birss, _Symmetry and Magnetism_ (1966), pp. 84, 102, reads the
  groups so, a second print check.

### Named properties

A property that a group has if and only if a tensor of a certain kind does not vanish is named
(`GUIDE.md` §5). The crystal classes have the four time-even properties, the magnetic point groups
all eight, in this order; the rustdoc of each states what it is. The table gives the print source of
the definition, in ITC Vol. D where no other is named. The crystal classes that are pyroelectric,
gyrotropic or piezoelectric are those of ITA Table 3.2.2.1 (p. 738); the magnetic point groups that
are ferromagnetic, piezomagnetic or magnetoelectric those of ITC Vol. D Tables 1.5.2.4 (p. 113),
1.5.7.1 (p. 135) and 1.5.8.1 (p. 139), the ferrotoroidic ones those of footnote 3 of § 1.5.8.1
(p. 140):

| Name              | Tensor                                 | Print source                                              |
| ----------------- | -------------------------------------- | --------------------------------------------------------- |
| `pyroelectric`    | rank 1, polar, even                    | § 1.1.4.4.2, p. 12                                        |
| `ferroaxial`      | rank 1, axial, even                    | Gallego et al., _Acta Cryst._ A**75**, 438 (2019), p. 440 |
| `gyrotropic`      | rank 2, axial, even, symmetric         | § 1.6.5.4, p. 171                                         |
| `piezoelectric`   | rank 3, polar, even, symmetric in j, k | § 1.1.4.4.3, p. 12, and § 1.1.4.10.1, p. 24               |
| `ferrotoroidic`   | rank 1, polar, odd                     | § 1.5.8.1, p. 140                                         |
| `ferromagnetic`   | rank 1, axial, odd                     | § 1.5.1.1, p. 107, and § 1.5.2, p. 110                    |
| `magnetoelectric` | rank 2, axial, odd                     | § 1.5.8, p. 139                                           |
| `piezomagnetic`   | rank 3, axial, odd, symmetric in j, k  | § 1.5.7.1, p. 134                                         |

- **Names** follow the terms of print: ITC Vol. D for the time-odd properties and for
  `gyrotropic` (ITA Table 3.2.2.1 titles the same classes "optical activity"), ITA and ITC Vol. D
  for `pyroelectric` and `piezoelectric`. `ferroaxial`, not a term of ITC, is the name of Hlinka,
  Privratska, Ondrejkovic & Janovec, _Phys. Rev. Lett._ **116**, 177602 (2016); Gallego et al.
  (2019, p. 440) call the vector the axial toroidal moment. "axial" alone already names a kind of
  tensor. Each kind of tensor has one name: second-harmonic generation has the tensor of
  `piezoelectric`.
- **Order.** The properties are ordered by their tensors, by the order of kinds of tensors
  ("Tensors" above); no two of them have the same kind. The time-even properties, those of the
  crystal classes, come first, so that the list of a crystal class is the beginning of the list of
  a magnetic point group. A property added later takes the place its tensor gives it.

## Magnetic groups

- **Point groups** carry the symbols of ITC Vol. D Table 1.5.2.3 (pp. 111–112).
- **Wyckoff positions of a magnetic point group** are those of its family group F: time reversal
  moves no point (ITA 2016 § 3.6.2.1, p. 852), so the orbits of points are those of F, with the
  letters, multiplicities and coordinates of F ("Wyckoff positions"). The site symmetry of a
  position is that of the magnetic group, the operations mapped onto those of F that fix its first
  coordinates, with or without time reversal.
- **Oriented site-symmetry symbols of a magnetic group** are those of F with a prime on each entry
  whose operation carries time reversal (`4'..`, `mm'2'`, `-1'`; in the plane the rotation point
  too, `4'm'm`); an entry `n/m` written `m` keeps the prime of its reflection. A grey site-symmetry
  group, which holds time reversal itself, is written as the symbol of F with `1'` appended, as the
  grey keys are (`m.m21'`, the general position `11'`). These are rules of the crate: the print
  sources of the crate's transcriptions (`references/`) give no Wyckoff positions of magnetic point
  groups, and the grey site-symmetry groups and the entries `n/m` are not checked against print.
  Checked against print are the oriented symbols of the positions through the origin of the
  symmorphic magnetic groups that D. B. Litvin, _Magnetic Space Groups_ (2007), prints with the
  origin on their point group, which are the positions of that point group: P6′, P3m′1 and P6′m′m,
  p4′mm′ in the plane, pm′ on the line.
- **The magnetic moment at a position** is given at each of its coordinates by its components
  along the basis vectors of the setting, carried by θ·det(W)·W as "Text form of operations"
  states, in the plane and on the line too: the moment M·(u, v, w), M a matrix of integers whose
  columns are the coefficients of the parameters u, v, w, as the coordinates of a position hold
  those of x, y, z. At the first coordinates the moment is the space of the vectors m with
  θ·det(W)·W·m = m for the operations of the site symmetry, written as a flat through the origin is
  ("Wyckoff positions": each parameter in the column of its pivot, `u,2u,0`, `0,v` in the plane);
  at the further coordinates it is the image of the first under an operation that carries the
  first coordinates onto them (ITA 2016 § 3.6.3.9, p. 862), the same for every such operation,
  since two of them differ by one of the site symmetry, which keeps the first moment. So Litvin
  (2007) prints them: `[u,2u,0]` at x,0,z and `[-2u,-u,0]` at 0,x,z in P6′m′m (No. 183.3.1417),
  `[0,v]` at x,0 in p4′mm′ (No. 11.4.56), `[u]` and `[-u]` at x and −x in pm′ (No. 2.3.6). With
  rhombohedral axes the moments are along a_R, b_R, c_R by the same rule, a rule of the crate:
  Litvin (2007), Table 3, gives the positions of the rhombohedral groups with hexagonal axes only
  (R3m′, No. 160.3.1297, with the centring (2/3,1/3,1/3)). At a
  point fixed by the whole group it is the ferromagnetic moment of the group, of the 31 groups of
  ITC Vol. D Table 1.5.2.4 only; in a grey group it vanishes.
- **Symmetry elements of a magnetic point group** are those of F ("Symmetry elements"), each
  carrying the time reversal of its defining operation, the operation of the highest n it is
  named after (the axis of `4'mm'` holds 4⁺′, 2 and 4⁻′ and is the axis `4'`; in `-6'm2'` the
  axis −6′ and the axis 3 = (−6′)² and the plane m′ = (−6′)³ are elements of their own, as in
  F). A grey group holds each operation of F with and without time reversal and lists the
  elements of F twice, the one without time reversal first. Rules of the crate: the print
  sources of the crate's transcriptions (`references/`) give no symmetry elements of magnetic
  point groups; the primes agree with those of the printed symbols (ITC Vol. D Table 1.5.2.3)
  where the symbol shows the element, and the others follow from the products of the operations
  (the centre −1′ = 2′·m of `2'/m`). The operation 1′ of a grey group has no element.
- **Groups with translations.** ITA 2016 Ch. 3.6 gives the Opechowski–Guccione symbols, built on
  the family group F (§ 3.6.2.2.4, pp. 854–855), and compares the Belov–Neronova–Smirnova symbols,
  built on the unitary subgroup D for the groups of type IV (§ 3.6.4). The crate has no family of
  magnetic groups with translations and no convention for their symbols. Its construction of
  F1′ and F(D) for a group F with translations, which tests check, gives the lattice translations
  and centrings of F their time reversal as generators of F and takes the group in the basis of F
  modulo the lattice of its translations without time reversal that are vectors of the lattice
  of F: that lattice, or a sublattice of index 2 where a vector of it is an anti-translation
  (`(1|1)'` an operation of `p_2a1`), as D. B. Litvin, _Magnetic Space Groups_ (2007), Table
  3 - 1D prints the magnetic line groups; an anti-centring is an operation of the group modulo
  the lattice of F. Its magnetic point group, the image under (W, w, θ) ↦ (W, θ), is grey for a
  group with an anti-translation.
