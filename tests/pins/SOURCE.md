# Upstream Reference Data

The print transcriptions under `references/` and the regression pins/fixtures under `tests/pins/`
are copied from [`manganite/symcrys`](https://github.com/manganite/symcrys):

- **Baseline pins & references version:** `0.16.0` (`2dce596c741abfb85496f01f972fd59e30ffe0ab`)
- **Latest synced upstream `main`:** `cf48aef02bbdaf0fac3bea5ab7c323dcd5dd979d` (PRs #320–#328: `#309`–`#315` fixes; `references/` and `tests/pins/` unchanged since `0.16.0`)
- **Latest checked upstream `main`:** `af5332d5f854815f6e5558262473bdee97b683b8` (`0.16.1` release `ef9e4ecd` + PRs #334–#335; `references/` and `tests/pins/` still unchanged since `0.16.0`; open follow-ups from upstream: `#330` power-of-two scaling / extreme-aspect-ratio plane `wyckoff_distances`, and `#316`/`#317` once implemented upstream)

File mapping in `tests/pins/`:

- `api.pins.json` <- `packages/ts/src/api.pins.json`
- `point_groups_itc_baseline.pins.json` <- `packages/ts/src/pointGroups/itcBaseline.pins.json`
- `point_groups_itc_settings.fixtures.json` <- `packages/ts/src/pointGroups/itcSettings.fixtures.json`
- `space_groups_itc_baseline.pins.json` <- `packages/ts/src/spaceGroups/itcBaseline.pins.json`
- `tensors_itc_baseline.pins.json` <- `packages/ts/src/tensors/itcBaseline.pins.json`
