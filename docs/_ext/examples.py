"""The examples of the guide: the directive ``example``, which shows the files of an example in
Rust, Python and TypeScript in tabs, each with what it printed when the site was built.

An example ``<name>`` is three programs in ``examples/``: ``<name>.rs``, a binary of the package
``symcrys-guide`` (``examples/Cargo.toml``) run by Cargo; ``<name>.py``, run by the Python that
builds the site, into which the package of this checkout is installed; and ``<name>.ts``,
compiled by ``tsc`` under ``strict`` against the declarations of the npm package of this checkout
(``tsconfig.json``) and run by Node. Their output is read as UTF-8.

The build fails where a program exits with a failure or writes to its standard error, where a file
of ``examples/`` is shown by no page, and where the three programs of an example print different
texts. An example whose outputs differ by the nature of the languages states why, in the option
``:outputs-differ: <reason>``, which the page shows below the tabs; the option on an example whose
outputs agree fails the build as well, so that no reason outlives its difference.

The tools of each language check the same programs in CI by the same rule, a failure or a word on
the standard error failing the check: Cargo (``examples/tests/examples.rs``), pytest
(``crates/symcrys-py/tests/test_guide_examples.py``) and Node
(``crates/symcrys-wasm/tests/guide.test.js``).

Writing an example: each of its three files begins with a line on what it shows (``//!`` in Rust,
the docstring in Python, a comment in TypeScript); the Rust file is a ``[[bin]]`` of
``examples/Cargo.toml`` and an entry of ``EXAMPLES`` in ``examples/tests/examples.rs``. The
programs print what the three languages write alike: the text forms of symcrys (``Display`` in
Rust, ``str()`` in Python, ``toString()`` in TypeScript), integers and fractions, and an
enumeration without a text form by the name of its member (``{:?}`` in Rust, ``.name`` in Python,
the string in TypeScript). A boolean, which Python writes ``True``, and a floating-point number,
which Python writes ``1.0`` where Rust and TypeScript write ``1``, are printed as a text of the
program's own.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

from docutils import nodes
from docutils.parsers.rst import directives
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
#: A name of an example: the stem of its files and the name of its Rust binary.
NAME = re.compile(r"[a-z][a-z0-9_]*")
#: The group of the tabs of the examples: choosing a language in one tab set of a page chooses it
#: in every tab set of the group, those that a page writes with the same keys (`:sync:`) included.
SYNC_GROUP = "language"
#: The attribute of the environment that holds the pages with examples, kept between builds.
EXAMPLE_DOCS = "symcrys_example_docs"
#: The attribute of the application that holds the runner of the build.
RUNNER = "symcrys_examples"


def _examples(app: Sphinx) -> Path:
    return Path(app.srcdir) / "examples"


def _workspace(app: Sphinx) -> Path:
    return Path(app.srcdir).parent


def _example_docs(env: BuildEnvironment) -> set[str]:
    docs: set[str] = vars(env).setdefault(EXAMPLE_DOCS, set())
    return docs


def _runner(app: Sphinx) -> Runner:
    runner: Runner = vars(app)[RUNNER]
    return runner


def _run(command: list[str], cwd: Path, what: str) -> str:
    """The standard output of a command that succeeds without writing to its standard error, read
    as UTF-8, which a Python program writes as well."""
    result = subprocess.run(
        command,
        cwd=cwd,
        env={**os.environ, "PYTHONIOENCODING": "utf-8"},
        capture_output=True,
        encoding="utf-8",
        check=False,
    )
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
            return _run([*command, "--bin", path.stem], _workspace(self.app), what)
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
    """``example <name>``: the three files of the example in tabs, each with its output;
    ``:outputs-differ: <reason>`` where the outputs differ, and why."""

    required_arguments = 1
    has_content = False
    option_spec = {"outputs-differ": directives.unchanged_required}

    def run(self) -> list[nodes.Node]:
        name = self.arguments[0]
        if not NAME.fullmatch(name):
            raise self.error(f"an example is named in lower case with digits and '_': {name!r}")
        runner = _runner(self.env.app)
        directory = _examples(self.env.app)
        _example_docs(self.env).add(self.env.docname)
        outputs = {}
        for language in LANGUAGES:
            path = directory / f"{name}{language.suffix}"
            if not path.is_file():
                raise self.error(f"the example {name!r} has no file {path.name} in examples/")
            self.env.note_dependency(str(path))
            outputs[language] = runner.output(path)
        reason = self.options.get("outputs-differ")
        differ = len(set(outputs.values())) > 1
        if differ and reason is None:
            printed = "".join(f"{lang.label}:\n{out}\n" for lang, out in outputs.items())
            raise self.error(
                f"the programs of the example {name!r} print different texts; state why with "
                f"the option :outputs-differ: <reason>, or make them agree.\n{printed}"
            )
        if reason is not None and not differ:
            raise self.error(
                f"the programs of the example {name!r} print the same text: the option "
                ":outputs-differ: states a difference that is not there"
            )
        tabs = [
            _tab(language, directory / f"{name}{language.suffix}", output)
            for language, output in outputs.items()
        ]
        # The directives of sphinx-design in the Markdown of MyST, which the page is written in
        # and which parses them in place; each fence is longer than the fences inside it.
        fence = "`" * (_longest_run("".join(tabs)) + 1)
        text = [f"{fence}{{tab-set}}", f":sync-group: {SYNC_GROUP}", "", *tabs, fence]
        if reason is not None:
            text += ["", f"The outputs differ: {reason}"]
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


def _builder_inited(app: Sphinx) -> None:
    vars(app)[RUNNER] = Runner(app)
    _example_docs(app.env)


def _outdated(
    app: Sphinx, env: BuildEnvironment, added: set[str], changed: set[str], removed: set[str]
) -> list[str]:
    # A page with examples is read again on every build, so that it shows what the programs print
    # now, after a change of the crate or of a binding.
    return sorted(_example_docs(env) - removed)


def _purge(app: Sphinx, env: BuildEnvironment, docname: str) -> None:
    _example_docs(env).discard(docname)


def _all_shown(app: Sphinx, exception: Exception | None) -> None:
    """Every file of an example in `examples/` is shown by a page."""
    if exception is not None:
        return
    shown = {p.name for p in _runner(app).outputs}
    suffixes = {language.suffix for language in LANGUAGES}
    files = {p.name for p in _examples(app).iterdir() if p.suffix in suffixes}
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
