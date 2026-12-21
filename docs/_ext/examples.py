"""The examples of the guide: the directive ``example``, which shows the files of an example in
Rust, Python and TypeScript in tabs, each with what it printed when the site was built.

An example ``<name>`` is three programs in ``examples/``: ``<name>.rs``, a target of the package
``symcrys-guide`` (``examples/Cargo.toml``) run by Cargo; ``<name>.py``, run by the Python that
builds the site, into which the package of this checkout is installed; and ``<name>.ts``,
compiled by ``tsc`` under ``strict`` against the declarations of the npm package of this checkout
(``tsconfig.json``) and run by Node. A program that fails, or writes to its standard error, fails
the build; so does a file of ``examples/`` that no page shows, and a Rust file without its target
in ``examples/Cargo.toml`` that ``cargo test`` runs.
"""

from __future__ import annotations

import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

from docutils import nodes
from docutils.statemachine import StringList
from sphinx.errors import ExtensionError
from sphinx.util.docutils import SphinxDirective

if TYPE_CHECKING:
    from sphinx.application import Sphinx
    from sphinx.environment import BuildEnvironment


@dataclass(frozen=True)
class Language:
    """A language of the examples: the label of its tab, the suffix of its files and the name of
    its highlighting."""

    label: str
    suffix: str
    highlight: str


LANGUAGES = (
    Language("Rust", ".rs", "rust"),
    Language("Python", ".py", "python"),
    Language("TypeScript", ".ts", "typescript"),
)
#: A name of an example: the stem of its files and of its Cargo target.
NAME = re.compile(r"[a-z][a-z0-9_]*")
#: The group of the tabs of the examples: choosing a language in one tab set of a page chooses it
#: in every tab set of the group, those that a page writes with the same keys (`:sync:`) included.
SYNC_GROUP = "language"


def _examples(app: Sphinx) -> Path:
    return Path(app.srcdir) / "examples"


def _workspace(app: Sphinx) -> Path:
    return Path(app.srcdir).parent


def _run(command: list[str], cwd: Path, what: str) -> str:
    """The standard output of a command that succeeds without writing to its standard error."""
    result = subprocess.run(command, cwd=cwd, capture_output=True, text=True, check=False)
    if result.returncode != 0 or result.stderr:
        raise ExtensionError(
            f"{what} failed (exit status {result.returncode}):\n{result.stderr}{result.stdout}"
        )
    return result.stdout


class Runner:
    """Runs the programs of the examples, each once per build."""

    def __init__(self, app: Sphinx) -> None:
        self.app = app
        self.outputs: dict[Path, str] = {}
        self.typescript_compiled = False

    def output(self, path: Path) -> str:
        if path not in self.outputs:
            self.outputs[path] = self._run(path)
        return self.outputs[path]

    def _run(self, path: Path) -> str:
        what = f"the example {path.relative_to(_workspace(self.app))}"
        if path.suffix == ".rs":
            # `--quiet` keeps Cargo's report of the build off the standard error.
            command = ["cargo", "run", "--quiet", "--locked", "-p", "symcrys-guide"]
            return _run([*command, "--example", path.stem], _workspace(self.app), what)
        if path.suffix == ".py":
            return _run([sys.executable, str(path)], path.parent, what)
        site = Path(self.app.srcdir)
        if not self.typescript_compiled:
            tsc = site / "node_modules" / ".bin" / "tsc"
            _run([str(tsc), "-p", "tsconfig.json"], site, "tsc on the examples")
            self.typescript_compiled = True
        javascript = site / "_build" / "examples" / f"{path.stem}.js"
        return _run(["node", str(javascript)], site, what)


class ExampleDirective(SphinxDirective):
    """``example <name>``: the three files of the example in tabs, each with its output."""

    required_arguments = 1
    has_content = False

    def run(self) -> list[nodes.Node]:
        name = self.arguments[0]
        if not NAME.fullmatch(name):
            raise self.error(f"an example is named in lower case with digits and '_': {name!r}")
        runner: Runner = self.env.app.symcrys_examples  # type: ignore[attr-defined]
        directory = _examples(self.env.app)
        self.env.symcrys_example_docs.add(self.env.docname)  # type: ignore[attr-defined]
        tabs = []
        for language in LANGUAGES:
            path = directory / f"{name}{language.suffix}"
            if not path.is_file():
                raise self.error(f"the example {name!r} has no file {path.name} in examples/")
            self.env.note_dependency(str(path))
            tabs.append(_tab(language, path, runner.output(path)))
        # The directives of sphinx-design in the Markdown of MyST, which the page is written in
        # and which parses them in place; each fence is longer than the fences inside it.
        fence = "`" * (_longest_run("".join(tabs)) + 1)
        text = [f"{fence}{{tab-set}}", f":sync-group: {SYNC_GROUP}", "", *tabs, fence]
        container = nodes.container()
        self.state.nested_parse(
            StringList(text, source=self.get_source_info()[0]),
            self.content_offset,
            container,
            match_titles=False,
        )
        return container.children


def _tab(language: Language, path: Path, output: str) -> str:
    """The tab of one language: the file of the example and what it printed."""
    inner = "`" * max(3, _longest_run(output) + 1)
    fence = f"{inner}`"
    return "\n".join(
        [
            f"{fence}{{tab-item}} {language.label}",
            f":sync: {language.highlight}",
            "",
            f"{inner}{{literalinclude}} /examples/{path.name}",
            f":language: {language.highlight}",
            inner,
            "",
            "Output:",
            "",
            f"{inner}text",
            output.rstrip("\n"),
            inner,
            fence,
            "",
        ]
    )


def _longest_run(text: str) -> int:
    """The length of the longest run of backticks in a text."""
    return max((len(m) for m in re.findall(r"`+", text)), default=0)


def _check_files(app: Sphinx) -> None:
    """Every Rust example is a target of `examples/Cargo.toml` that `cargo test` runs, and every
    target is a file of an example."""
    directory = _examples(app)
    manifest = tomllib.loads((directory / "Cargo.toml").read_text(encoding="utf-8"))
    targets = {t["name"]: t for t in manifest.get("example", [])}
    files = {p.stem for p in directory.glob("*.rs")}
    errors = []
    for stem in sorted(files - targets.keys()):
        errors.append(f"examples/{stem}.rs has no [[example]] in examples/Cargo.toml")
    for name in sorted(targets.keys() - files):
        errors.append(f"the [[example]] {name} of examples/Cargo.toml has no file {name}.rs")
    for name, target in sorted(targets.items()):
        wanted = {"path": f"{name}.rs", "test": True, "harness": False}
        if any(target.get(k) != v for k, v in wanted.items()):
            errors.append(
                f"the [[example]] {name} of examples/Cargo.toml is not "
                f'path = "{name}.rs", test = true, harness = false'
            )
    if errors:
        raise ExtensionError("\n".join(errors))


def _builder_inited(app: Sphinx) -> None:
    app.symcrys_examples = Runner(app)  # type: ignore[attr-defined]
    if not hasattr(app.env, "symcrys_example_docs"):
        app.env.symcrys_example_docs = set()  # type: ignore[attr-defined]
    _check_files(app)


def _outdated(
    app: Sphinx, env: BuildEnvironment, added: set[str], changed: set[str], removed: set[str]
) -> list[str]:
    # A page with examples is read again on every build, so that it shows what the programs print
    # now, after a change of the crate or of a binding.
    return sorted(env.symcrys_example_docs - removed)  # type: ignore[attr-defined]


def _purge(app: Sphinx, env: BuildEnvironment, docname: str) -> None:
    env.symcrys_example_docs.discard(docname)  # type: ignore[attr-defined]


def _all_shown(app: Sphinx, exception: Exception | None) -> None:
    """Every file of an example in `examples/` is shown by a page."""
    if exception is not None:
        return
    directory = _examples(app)
    shown = {p.name for p in app.symcrys_examples.outputs}  # type: ignore[attr-defined]
    suffixes = {language.suffix for language in LANGUAGES}
    files = {p.name for p in directory.iterdir() if p.suffix in suffixes}
    unshown = sorted(files - shown)
    # Every build reads the pages with examples again (`_outdated`), so `shown` holds them all.
    if unshown:
        raise ExtensionError(f"files of examples/ that no page shows: {', '.join(unshown)}")


def setup(app: Sphinx) -> dict[str, object]:
    app.add_directive("example", ExampleDirective)
    app.connect("builder-inited", _builder_inited)
    app.connect("env-get-outdated", _outdated)
    app.connect("env-purge-doc", _purge)
    app.connect("build-finished", _all_shown)
    return {"version": "1", "parallel_read_safe": False, "parallel_write_safe": True}
