# Upstream Reference Data

The print transcriptions under `references/` and the regression pins/fixtures under `tests/pins/`
are copied from [`manganite/symcrys`](https://github.com/manganite/symcrys):

- **Baseline pins & references version:** `0.17.0` (`bd24f9cc12f77f3cdc0a067b56432f04cd9f8993`; `references/` unchanged since `0.16.0`)
- **Latest synced upstream release:** `0.17.0` (`bd24f9cc12f77f3cdc0a067b56432f04cd9f8993`; includes `#316`/`#317`/`#319` `ResidualOperations` & closure check, `#318` exact integer `site_symmetry`/`wyckoff_position`, `#333` line-shift message, and `#285` pin updates)

File mapping in `tests/pins/`:

- `api.pins.json` <- `packages/ts/src/api.pins.json`
- `point_groups_itc_baseline.pins.json` <- `packages/ts/src/pointGroups/itcBaseline.pins.json`
- `point_groups_itc_settings.fixtures.json` <- `packages/ts/src/pointGroups/itcSettings.fixtures.json`
- `space_groups_itc_baseline.pins.json` <- `packages/ts/src/spaceGroups/itcBaseline.pins.json`
- `tensors_itc_baseline.pins.json` <- `packages/ts/src/tensors/itcBaseline.pins.json`
