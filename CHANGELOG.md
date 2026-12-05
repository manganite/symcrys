# Changelog

All notable changes to the crate `symcrys` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) as described in `GUIDE.md`.

## [Unreleased]

### Added

- The crate `symcrys`: the 32 crystal classes (`symcrys`), the 122 magnetic point groups
  (`symcrys::magnetic`), the 17 plane groups and 10 plane point groups (`symcrys::plane`), cell
  geometry and changes of coordinates, and the forms of property tensors of rank 0 to 4, with the
  domain of symcrys 0.17.0, for Rust 1.88 or later. Differences in computed results from
  symcrys: `tests/pins/DEVIATIONS.md`.

[Unreleased]: https://github.com/manganite/symcrys_rust/commits/main
