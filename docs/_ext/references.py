"""The references of the crate and of the npm package beside the pages of the site: rustdoc of the
crate under ``rust/``, as docs.rs builds it (default features), and TypeDoc of the declarations
of the npm package as built from this checkout under ``ts/``; the reference of the Python package
is a part of the site itself (autodoc). Both tools refuse a link that does not resolve. Then every
link of a page of the site to a file of the site is checked to resolve, those to the two
references included: Sphinx checks its cross-references (``nitpicky``), not the plain links.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
from html.parser import HTMLParser
from pathlib import Path
from typing import TYPE_CHECKING
from urllib.parse import unquote, urlsplit

from sphinx.errors import ExtensionError

if TYPE_CHECKING:
    from sphinx.application import Sphinx


def _run(command: list[str], cwd: Path, env: dict[str, str] | None = None) -> None:
    result = subprocess.run(command, cwd=cwd, env={**os.environ, **(env or {})}, check=False)
    if result.returncode != 0:
        raise ExtensionError(f"{' '.join(command)} failed (exit status {result.returncode})")


def _rustdoc(app: Sphinx, workspace: Path, out: Path) -> None:
    """rustdoc of the crate alone, in a directory of its own within the target directory of
    Cargo, so that the documentation of other crates built there stays out of the site."""
    metadata = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"],
        cwd=workspace,
        capture_output=True,
        text=True,
        check=True,
    )
    target = Path(json.loads(metadata.stdout)["target_directory"]) / "site"
    _run(
        ["cargo", "doc", "--no-deps", "--locked", "-p", "symcrys", "--target-dir", str(target)],
        workspace,
        {"RUSTDOCFLAGS": "-D warnings"},
    )
    shutil.rmtree(out, ignore_errors=True)
    shutil.copytree(target / "doc", out, ignore=shutil.ignore_patterns(".lock"))


def _typedoc(app: Sphinx, out: Path) -> None:
    site = Path(app.srcdir)
    typedoc = site / "node_modules" / ".bin" / "typedoc"
    _run([str(typedoc), "--options", "typedoc.json", "--out", str(out)], site)


class _Links(HTMLParser):
    """The targets of the links (`href`) and of the resources (`src`) of a page."""

    def __init__(self) -> None:
        super().__init__()
        self.targets: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        self.targets.extend(v for k, v in attrs if k in ("href", "src") and v is not None)


def _check_links(app: Sphinx) -> None:
    outdir = Path(app.outdir)
    missing = []
    for docname in sorted(app.env.found_docs):
        page = outdir / app.builder.get_target_uri(docname)
        links = _Links()
        links.feed(page.read_text(encoding="utf-8"))
        for target in links.targets:
            parts = urlsplit(target)
            if parts.scheme or parts.netloc or not parts.path:
                continue
            path = (page.parent / unquote(parts.path)).resolve()
            if path.is_dir():
                path /= "index.html"
            if not path.is_file():
                missing.append(f"{page.relative_to(outdir)}: {target}")
    if missing:
        raise ExtensionError("links to files that the site does not have:\n" + "\n".join(missing))


def _build_finished(app: Sphinx, exception: Exception | None) -> None:
    if exception is not None or app.builder.format != "html":
        return
    outdir = Path(app.outdir)
    _rustdoc(app, Path(app.srcdir).parent, outdir / "rust")
    _typedoc(app, outdir / "ts")
    _check_links(app)


def setup(app: Sphinx) -> dict[str, object]:
    app.connect("build-finished", _build_finished)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
