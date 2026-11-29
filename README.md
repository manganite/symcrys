# symcrys

Crystallographic symmetry calculations in TypeScript: point groups, both crystallographic and
magnetic, with their settings, symbols and properties, and the property tensors they allow. A
library without runtime dependencies that runs unbundled in browsers and in Node, and a Python
package of the same version that runs it in an embedded JavaScript engine.

| Package                 | Folder                               | Install               |
| ----------------------- | ------------------------------------ | --------------------- |
| TypeScript / JavaScript | [`packages/ts`](packages/ts)         | `npm install symcrys` |
| Python ≥ 3.10           | [`packages/python`](packages/python) | `pip install symcrys` |

> **Status: pre-release.** So far: the 32 crystal classes and the 122 magnetic point groups, with
> their settings, symbols, symmetry elements, site symmetry, the forms of property tensors of rank 0
> to 4 and named properties (piezoelectric, ferroaxial, ferromagnetic, …); for the crystal classes
> also Wyckoff positions and crystal forms; the 17 plane groups with their operations, Wyckoff
> positions, asymmetric unit and symmetry elements, and the ten plane point groups with their Wyckoff
> positions and edge forms. Until 1.0.0 a MINOR version may change the API; every
> change to the API or to calculated results is recorded in [`CHANGELOG.md`](CHANGELOG.md).

## Scope

symcrys holds calculations, not presentation. It has:

1. Point groups: the 32 crystallographic and the 122 magnetic point groups as data (generators),
   group generation, settings, Hermann–Mauguin and Schoenflies symbols, derived properties
   (centrosymmetric, polar, enantiomorphic, the named tensor properties), site symmetry, Wyckoff positions,
   crystal forms, orbits, and the point group of any list of operations.
2. Plane groups and plane point groups (`symcrys/plane`).

Planned: space groups (`symcrys/space`).

Property tensors: the symmetry-reduced form of a tensor of rank 0 to 4 under a point group or any
set of operations; results are numbers (coefficient matrices). Rendering (LaTeX,
SVG, relation strings, view models) and translated display names stay in the applications that use
symcrys.

**Conventions.** Point groups follow the _International Tables for Crystallography_ (ITC);
Birss, _Symmetry and Magnetism_ (1966), is a second print check. **Two entry points:**
`symcrys` for the 32 crystal classes, `symcrys/magnetic` for the 122 magnetic point groups, under the
same function names; the import decides how a key such as `'32'` is read. A third, `symcrys/plane`,
holds the plane groups and plane point groups.

symcrys is the computational core of the crystallography teaching apps
([stereography](https://github.com/manganite/stereography),
[plane-groups](https://github.com/manganite/plane-groups)) and of
[birss-app](https://github.com/manganite/birss-app).

## Documentation

**[manganite.github.io/symcrys](https://manganite.github.io/symcrys/)**: getting started in
TypeScript and Python, the two readings of a key, the conventions, tensors and named properties,
examples (second-harmonic generation at surfaces) and the reference for both languages. The
conventions with their print sources are kept in [`docs/conventions.md`](docs/conventions.md),
which the site includes.

```ts
import { allowedProperties, symbol, tensorForm } from 'symcrys';

symbol('32'); // '321': ITC short symbol of the default setting
tensorForm('mm2', { rank: 3, kind: 'polar', intrinsic: 'symmetric-last-pair' }).parameters; // xxz, yyz, zxx, zyy, zzz
allowedProperties('32'); // ['piezoelectric', 'gyrotropic']: quartz
```

```python
import symcrys

symcrys.tensor_form("mm2", {"rank": 3, "kind": "polar", "intrinsic": "symmetric-last-pair"})["parameters"]
symcrys.magnetic.allowed_properties("321'")  # ['piezoelectric', 'gyrotropic']: quartz, the grey group
```

## Development

Development requires Node 22 (22.13 or later) or 24; CI runs on both. The library itself needs only
an ES2022 runtime with ES modules. All commands run in the root of the repository (an npm
workspace with `packages/ts`).

```bash
npm install
npm run typecheck      # TypeScript 6: tests and scripts with Node types, library code without
npm run typecheck:ts7  # the same with TypeScript 7
npm run lint           # ESLint and the wording check (scripts/check-wording.mjs)
npm run format:check   # Prettier (npm run format fixes)
npm test               # vitest
npm run build          # packages/ts/dist/: JavaScript, .d.ts, source maps
npm run check:dist     # dist/ loads, imports only relative .js paths, has no test-only code
npm run api:check      # the API reports in packages/ts/api/ are current (npm run api:report writes them)
npm run check:package  # the packed tarball in an empty project: Node, TypeScript, headless Chrome (CHROME=path)
npm run benchmark      # times the heavy calls of dist/, to compare with the previous version
npm run test:coverage  # the tests with a coverage report in build/coverage/ (not a gate)
```

The Python package (Python 3.10 or later) needs the built `dist/`, bundled into one script:

```bash
npm run build && npm run bundle:python   # packages/python/src/symcrys/_bundle.js
cd packages/python
pip install -e ".[test]"
mypy                                     # type check, strict
pytest                                   # reads the same references/ and pins as the TypeScript tests
```

The documentation site (`docs/`, Sphinx with MyST; the TypeScript reference by TypeDoc) needs
the built package installed in Python and the documentation tools (`docs/requirements.txt`, not
dependencies of the packages):

```bash
npm run build && npm run bundle:python
PIP_CONSTRAINT=docs/constraints.txt python -m pip install -e packages/python -r docs/requirements.txt
npm run docs:check     # TypeDoc (fails on warnings), Python docstrings current, examples type-check
npm run docs:site      # build/docs/html: every example and notebook executed, every reference resolved
npm run docs:linkcheck # external links (CI: workflow Links, not a gate)
```

The docstrings of the Python package are written from the TSDoc comments: after changing a TSDoc
comment or an export, run `npm run build && npm run docs:python` and commit the result (the
generator reads the build for the values of literal types): `scripts/python-api.mjs`
writes the Python modules `symcrys`, `symcrys.magnetic` and `symcrys.plane` from the TypeScript
entry points; what the types do not say is in `packages/python/api.json` and
`packages/python/docstrings.json`.

Audits under `audit/` are run by hand. `npm run audit:wyckoff-2006`, `audit:forms-2006` and
`audit:plane-groups-2006` compare with the 5th edition of ITA as transcribed in
[stereography](https://github.com/manganite/stereography) and
[plane-groups](https://github.com/manganite/plane-groups), checked out next to this repository.
stereography takes these data from symcrys, so the two audits of its catalogue read its own
transcription at a fixed revision (`audit/stereography-2006.ts`); a full clone is needed.
`npm run audit:itc-baseline` captures the ITC baseline pins (GUIDE.md, "Correctness and tests").

CI runs these nine gates on every pull request, on Node 22 and 24, the gate `python` (bundle,
build sdist and wheel, install the wheel, `mypy`, `pytest`) on Python 3.10 and the newest, on Linux
x86-64 and, with the wheel built there, on Windows x86-64, macOS arm64 and Linux arm64, and the
gate `docs` (`docs:check` and `docs:site` above); the external links (`docs:linkcheck`) are
checked by the workflow Links, which is not a gate, and the job `coverage` keeps a coverage report
of the tests (`npm run test:coverage`, `build/coverage/`) as an artefact, not a gate either. Tests sit next to their
module (`foo.ts`, `foo.test.ts`). The rules for code and documentation: `GUIDE.md`; the working
process for contributors, human or agent: `CLAUDE.md`.

## Releases

1. Release PR: version in `packages/ts/package.json`, `package-lock.json` (`npm install
--package-lock-only`), `packages/ts/src/version.ts` and `packages/python/pyproject.toml`, and the stored output of
   `symcrys.VERSION` in `packages/python/examples/surface-shg.ipynb`; the API reports, which show `VERSION`
   (`npm run build && npm run api:report`); move the `Unreleased` entries of `CHANGELOG.md` under
   `## [X.Y.Z] - YYYY-MM-DD` and update the link definitions at the bottom (`[Unreleased]` compares
   `vX.Y.Z...HEAD`, `[X.Y.Z]` compares the previous tag with `vX.Y.Z`).
2. After the merge: `git fetch origin`, check that `origin/main` is the merge commit of the release PR,
   then `git tag -a vX.Y.Z -m "symcrys X.Y.Z" origin/main && git push origin vX.Y.Z`.
3. The tag runs `.github/workflows/release.yml`: it checks that the tagged commit is on `main` and that the tag matches both packages,
   runs all gates, and creates the GitHub release with the `CHANGELOG.md` section as notes and the
   `npm pack` tarball, the Python sdist and the wheel attached. Check that the workflow is green
   and the release carries `symcrys-X.Y.Z.tgz`, `symcrys-X.Y.Z.tar.gz` and
   `symcrys-X.Y.Z-py3-none-any.whl`, and after the job `attach-site` also `symcrys-site-X.Y.Z.tar.gz`.

**Documentation site.** The job `site` of `release.yml` builds the site from the tag, the job
`attach-site` attaches it to the GitHub release as `symcrys-site-X.Y.Z.tar.gz` once npm and PyPI are
approved, and the job `pages` assembles the sites of all
releases (the newest at the root, the newest PATCH of each MINOR under `/X.Y/`, from 0.14 on;
`scripts/assemble-site.mjs`) and publishes them on GitHub Pages (environment `github-pages`, no
approval). Afterwards the site shows the new version in its title and in its version menu:
[manganite.github.io/symcrys](https://manganite.github.io/symcrys/).
This rests on two repository settings: Settings › Pages, source "GitHub Actions"; Settings ›
Environments › `github-pages`, a deployment rule for tags `v*.*.*` (without it the deployment from
a tag is refused).

**npm.** The `npm` job of `release.yml` submits the same tarball to npm as a staged version
(trusted publishing, no token). Its log shows the tarball's shasum and integrity and the stage id. The version
goes live only after approval with two-factor authentication (npm 11.15 or later):

1. `npm stage list symcrys`, then `npm stage view <stage-id>`: version and shasum must match the log
   of the `npm` job (or "Staged Packages" on npmjs.com).
2. `npm stage approve <stage-id>`. npm first runs an automated review of the staged version; until
   it has finished, approval fails with `E409 … automated review hasn't finished`. Then approve again
   a little later (the review can take a few minutes).
3. `npm view symcrys` shows the version as `latest`.

If staging fails, re-run the `npm` job (a staged version cannot be staged twice, so check
`npm stage list` first). An authentication error usually means the trusted publisher on npmjs.com
does not match (repository, workflow `release.yml`); the stage step runs with `--loglevel verbose`,
so its log shows the OIDC exchange. As a fallback, stage the release asset by hand:
`npm stage publish ./symcrys-X.Y.Z.tgz` (then without provenance, which only CI can attest).

**PyPI.** The `pypi` job of `release.yml` waits for approval in the GitHub environment `pypi`
(Actions › the run › "Review deployments"), then publishes the same sdist and wheel by trusted
publishing (no token). Check `pip index versions symcrys` afterwards.

What this rests on:

1. GitHub, Settings › Environments: the environment `pypi` with a required reviewer,
   deployment branches and tags limited to tags `v*.*.*`.
2. pypi.org, project `symcrys` › Publishing: the trusted publisher with owner `manganite`,
   repository `symcrys`, workflow `release.yml`, environment `pypi`.
3. The checks of the gate `python` among the required checks of the ruleset `main` (`CLAUDE.md`,
   "Repository settings").

## Licence

[MIT](LICENSE) © 2026 Thomas Lottermoser
