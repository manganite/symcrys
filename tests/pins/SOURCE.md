# Upstream Reference Data

The print transcriptions under `references/` and the regression pins/fixtures under `tests/pins/`
are copied from [`manganite/symcrys-ts`](https://github.com/manganite/symcrys-ts), the archived
repository of the predecessor `symcrys`, at its last release and state, so that nothing is left to
sync; a file of `references/` that symcrys does not have is transcribed here:

- **Baseline pins & references version:** `0.17.0` (`bd24f9cc12f77f3cdc0a067b56432f04cd9f8993`; `references/` unchanged since `0.16.0`)
- **References after the release:** `references/itc/vol-d-table-1.5.8.3.md` and `references/itc/vol-d-table-1.5.2.1.md` from `main` at `7ac7b4a8365830cc7f5033356bc8a99242cf065a` (symcrys#348), and `references/itc/vol-a-table-2.1.3.2.md` from `main` at `60d1b31e6190f28bf730b2f164fa184331365f5e` (symcrys#352), both after `0.17.0`; every other change of symcrys between `0.17.0` and `60d1b31` checked: documentation and tests only, and the comment on `OLD_SHORT_SYMBOLS`; no pin
- **Latest synced upstream release:** `0.17.0` (`bd24f9cc12f77f3cdc0a067b56432f04cd9f8993`; includes `#316`/`#317`/`#319` `ResidualOperations` & closure check, `#318` exact integer `site_symmetry`/`wyckoff_position`, `#333` line-shift message, and `#285` pin updates)
- **Local additions to copied files:** these files carry sections or fields transcribed here from
  print on top of the copy from symcrys; a sync keeps them (merges the upstream file into them, it
  does not overwrite them): `references/birss/table-7.md` (the corrections as a table, and in the
  head how the tests find the group of a row), `references/itc/vol-a-2016-1.5-transformations.md`
  (section 8, the concise notation of (P, p)), `references/itc/vol-a-table-2.1.1.1.md` (the
  one-dimensional row), `references/itc/vol-a-table-3.2.2.1.md` (the numbers of the title and
  the caption), `references/itc/vol-a-table-3.2.2.2.md` (the field `Read as` of anomaly (b)),
  `references/itc/vol-d-1.1.4.10-voigt.md` (the orientations of the diagrams of § 1.1.4.10.4),
  `references/itc/vol-d-1.1.4.10.6-rank-4-forms.md` (its note on the orientations),
  `references/itc/vol-d-1.1.4.10.7-axial-rank-2.md` (the classes the section does not list),
  `references/itc/vol-d-table-1.5.2.4.md`, `references/itc/vol-d-table-1.5.7.1.md` and
  `references/itc/vol-d-table-1.5.8.1.md` (the printed numbers and the statements of the tensors),
  `references/newnham/tables-12.2-30.1-30.2.md` (the diagram of Table 30.2) and
  `references/newnham/tables-8.1-9.1-13.1-14.3-14.4-14.5.md` (the printed numbers of Tables
  14.3–14.5).
- **Not taken over:** `references/hoshi/` (Hoshi et al. 1995, an SHG source term of a film: an application, not a question of the crate, `GUIDE.md` §1); a sync does not copy it.

File mapping in `tests/pins/`:

- `api.pins.json` <- `packages/ts/src/api.pins.json`
- `point_groups_itc_baseline.pins.json` <- `packages/ts/src/pointGroups/itcBaseline.pins.json`
- `point_groups_itc_settings.fixtures.json` <- `packages/ts/src/pointGroups/itcSettings.fixtures.json`
- `space_groups_itc_baseline.pins.json` <- `packages/ts/src/spaceGroups/itcBaseline.pins.json`
- `tensors_itc_baseline.pins.json` <- `packages/ts/src/tensors/itcBaseline.pins.json`
