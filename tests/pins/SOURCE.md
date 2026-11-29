# Upstream Reference Data

The print transcriptions under `references/` and the regression pins/fixtures under `tests/pins/`
are copied from [`manganite/symcrys`](https://github.com/manganite/symcrys):

- **Baseline pins & references version:** `0.16.0` (`2dce596c741abfb85496f01f972fd59e30ffe0ab`)
- **Latest synced upstream release:** `0.16.1` (`ef9e4ecd`; includes PRs #320–#332 / `#309`–`#315` and `#330`; `references/` and `tests/pins/` unchanged since `0.16.0`)
- **Latest checked upstream `main`:** `af5332d5f854815f6e5558262473bdee97b683b8` (PRs #334–#335: ESLint BigInt docs and pending tests for `#316`/`#317`, not yet implemented upstream)

File mapping in `tests/pins/`:

- `api.pins.json` <- `packages/ts/src/api.pins.json`
- `point_groups_itc_baseline.pins.json` <- `packages/ts/src/pointGroups/itcBaseline.pins.json`
- `point_groups_itc_settings.fixtures.json` <- `packages/ts/src/pointGroups/itcSettings.fixtures.json`
- `space_groups_itc_baseline.pins.json` <- `packages/ts/src/spaceGroups/itcBaseline.pins.json`
- `tensors_itc_baseline.pins.json` <- `packages/ts/src/tensors/itcBaseline.pins.json`
