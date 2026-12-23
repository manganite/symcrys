# Releases

The release pull request is merged, the tag set and each registry approved only on the maintainer's
OK. Claude Code on the maintainer's computer may set the tag; it approves no registry and publishes
nothing by hand. There are no placeholder releases.

**What the workflow `release` needs** is in place before a tag is set. GitHub makes an environment
that is missing without any rule, so that nothing would wait for an approval; the workflow checks
the environments first.

| Where                | What                                                                                                    |
| -------------------- | ------------------------------------------------------------------------------------------------------- |
| GitHub, Environments | `crates-io` and `pypi` with a required reviewer, `npm` without; these and `github-pages` for the tags `v*.*.*` only |
| GitHub, Pages        | the source "GitHub Actions"                                                                             |
| crates.io, PyPI      | a trusted publisher: this repository, the workflow `release.yml`, the environment `crates-io` or `pypi`; at crates.io once the first version is there (below) |
| npm                  | a trusted publisher: this repository, the workflow `release.yml`, the environment `npm`, allowed to stage only; a new one expires unless it publishes within two days, so it is made shortly before the tag |

1. Before it: the check of symcrys (below); for 0.18.0 the audits, for a later release only where the
   maintainer asks for them ([`audits.md`](audits.md)); their findings fixed or recorded in issues.
2. Release pull request: `version` in `[workspace.package]` of `Cargo.toml` (and `Cargo.lock` by
   `cargo update --workspace`) and in `crates/symcrys-wasm/package.json` (and its
   `package-lock.json` by `npm version X.Y.Z --no-git-tag-version` there, and
   `docs/package-lock.json`, which records the package it links, by `npm install` in `docs`);
   move the `Unreleased` entries of `CHANGELOG.md` under `## [X.Y.Z] - YYYY-MM-DD` and update the
   link definitions at the bottom.

   `python3 .github/scripts/release_check.py --tag vX.Y.Z` checks that these agree and that no page
   says that the packages are not published (Python 3.11 or later), and
   `gh workflow run release.yml --ref <branch>` rehearses the release: all of step 4 but what
   publishes.
3. After the merge: `git fetch origin`, check that `origin/main` is the merge commit of the release
   pull request, then, on the maintainer's OK and with the address of `AGENTS.md`,
   `git tag -a vX.Y.Z -m "symcrys X.Y.Z" origin/main && git push origin vX.Y.Z`.
4. The tag starts the workflow `release` (`.github/workflows/release.yml`): every gate, the wheels,
   the source distribution and the npm tarball, built and tested. It then publishes by trusted
   publishing, without a stored token, each registry on an approval of its own:
   - crates.io and PyPI: approve the environments `crates-io` and `pypi` on the page of the run;
   - npm: the version is staged; compare its checksum with that in the log of the job `npm`, then
     approve it with the second factor, on npmjs.com ("Staged Packages") or by `npm stage list` and
     `npm stage approve <id>`.

   Once crates.io and PyPI have the version and npm has it staged, the workflow publishes the
   documentation site on GitHub Pages and the release on GitHub, with the section of
   `CHANGELOG.md` and the packages.

A published version cannot be replaced; a mistake is corrected by the next version. A job that
failed on the way is run again by "Re-run failed jobs" on the page of the run, never by "Re-run all
jobs": that builds the packages anew, and PyPI refuses another file of the same name.

**The first version on crates.io** is published by hand, as crates.io lets a workflow publish only a
crate that exists: with the jobs of the tag green and before the environment `crates-io` is
approved, `cargo publish --locked` from a clean checkout of the tag, with a token of crates.io that
may publish new crates. Then the trusted publisher is added there and the token revoked; the job
finds the version and leaves it as it is.

## The check of symcrys

`tests/pins/SOURCE.md` records the symcrys version and commit from which the transcriptions and the
pins were taken, and the newest release whose changes were checked. Before each release, or when
asked: read symcrys's `CHANGELOG.md` since the recorded version, its `references/` and its pins. A
corrected transcription or a changed result is taken over in a pull request of its own
(`chore(sync): …`) that copies the new files, updates `SOURCE.md` and `DEVIATIONS.md`, and lists
each changed result with its reason.
