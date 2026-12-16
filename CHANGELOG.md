# Changelog

All notable changes to the crate `symcrys` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) as described in `GUIDE.md`.

## [Unreleased]

### Added

- The crate `symcrys`, the first published Rust version: crystallographic symmetry following the
  International Tables for Crystallography on one exact core, generic in the dimension.
  - The 32 crystal classes (`symcrys::crystal_classes`), the 122 magnetic point groups
    (`symcrys::magnetic_point_groups`), the 10 plane point groups and 17 plane groups
    (`symcrys::plane_point_groups`, `symcrys::plane_groups`), the 7 frieze groups
    (`symcrys::frieze_groups`), and the 2 point groups and 2 space groups of one dimension
    (`symcrys::line_point_groups`, `symcrys::line_groups`), each with the settings, operations,
    generators and symbols as ITC prints them, and for one dimension as Litvin's tables print
    them.
  - Wyckoff positions, site symmetry, orbits and crystal forms of directions, faces and points,
    for point groups and groups with translations alike; the magnetic Wyckoff positions with their
    moments; descriptions of operations and symmetry directions; symmetry elements, asymmetric
    units, cell restrictions and Wyckoff distances.
  - The group of a site symmetry: `SiteSymmetry` holds the operations of its site-symmetry group
    (`group`), and `SiteSymmetry::point_group` identifies it as a point group of the catalogue,
    magnetic included, with the change of basis from its default setting: the magnetic point
    group of a face (hkl), whose tensor forms are those of the surface. The largest orders of the
    families of point groups, which bound it, are public in `tolerances`.
  - Lattices, cells and their parameters, Miller indices and four-index notation, cell
    transformations and changes of coordinates, exact in rationals wherever the input is.
  - Groups of affine and Cartesian operations given by a caller: identification, site symmetry,
    orbits, and the operations of the Bravais group of a lattice.
  - The forms of property tensors of rank 0 to 4, with a time parity for the magnetic point groups,
    their rotation and Voigt's notation.
  - The optional feature `serde`: `Serialize` and `Deserialize` for the value types, keys and
    numbers in their text forms, every value with an invariant read through its constructor.

  The computed results are checked against all 9006 API pins of symcrys 0.17.0, its predecessor,
  as a regression test; deliberate differences are listed in `tests/pins/DEVIATIONS.md`. Rust
  1.88 or later.

- A text form of an operation (`SymOp`: `Display` and `FromStr`), read back as the same operation
  in one, two and three dimensions: the coordinates of the image of a point as ITA writes a
  general position (`-x,y,-z+1/2`), and for an operation of a magnetic group after them the image
  of the magnetic moment, as ITA 2016 Table 3.6.3.2 prints it (`-x,y,-z [u,-v,w]` for 2′ along
  b). Read also with the overbars of print (`x̄, y, z̄ [u, v̄, w]`) and with the time reversal as a
  last entry ±1 (`-x,y,-z,-1`); a moment that is not the image of `[u,v,w]` is refused.

[Unreleased]: https://github.com/manganite/symcrys_rust/commits/main
