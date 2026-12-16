# Upstream Reference Data

The print transcriptions under `references/` and the regression pins/fixtures under `tests/pins/`
are copied from [`manganite/symcrys`](https://github.com/manganite/symcrys):

- **Baseline pins & references version:** `0.17.0` (`bd24f9cc12f77f3cdc0a067b56432f04cd9f8993`; `references/` unchanged since `0.16.0`)
- **References after the release:** `references/itc/vol-d-table-1.5.8.3.md` and `references/itc/vol-d-table-1.5.2.1.md` from `main` at `7ac7b4a8365830cc7f5033356bc8a99242cf065a` (symcrys#348), and `references/itc/vol-a-table-2.1.3.2.md` from `main` at `60d1b31e6190f28bf730b2f164fa184331365f5e` (symcrys#352), both after `0.17.0`; every other change of symcrys between `0.17.0` and `60d1b31` checked: documentation and tests only, and the comment on `OLD_SHORT_SYMBOLS`; no pin
- **Latest synced upstream release:** `0.17.0` (`bd24f9cc12f77f3cdc0a067b56432f04cd9f8993`; includes `#316`/`#317`/`#319` `ResidualOperations` & closure check, `#318` exact integer `site_symmetry`/`wyckoff_position`, `#333` line-shift message, and `#285` pin updates)
- **Not taken over:** `references/hoshi/` (Hoshi et al. 1995, an SHG source term of a film: an application, not a question of the crate, `GUIDE.md` §1); a sync does not copy it.

File mapping in `tests/pins/`:

- `api.pins.json` <- `packages/ts/src/api.pins.json`
- `point_groups_itc_baseline.pins.json` <- `packages/ts/src/pointGroups/itcBaseline.pins.json`
- `point_groups_itc_settings.fixtures.json` <- `packages/ts/src/pointGroups/itcSettings.fixtures.json`
- `space_groups_itc_baseline.pins.json` <- `packages/ts/src/spaceGroups/itcBaseline.pins.json`
- `tensors_itc_baseline.pins.json` <- `packages/ts/src/tensors/itcBaseline.pins.json`
