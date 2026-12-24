"""The references of the three languages beside the pages of the site, each made by the tool of its
language: rustdoc of the crate under ``rust/``, as docs.rs builds it (default features), below a bar
with the way back (``rustdoc/``); the reference of the Python package, a Sphinx project of its own
(``python/conf.py``), under ``python/``; and TypeDoc of the declarations of the npm package as built
from this checkout under ``ts/``.

The Python reference is built first, anew each time, so that it is that of the package installed
now; the pages name its items by the roles of Sphinx (``{py:class}``), which the inventory of that
build resolves. The addresses that the reference had within the guide lead to its pages, an item
that they name by a fragment to the page of the item.

Once all parts are there, each link to the published site by its address becomes relative, so that a
local build and the artefact of CI stay on their own pages; then every link of a page to a file of
the site is checked to resolve, in the pages of every part. The tools check their own
cross-references, Sphinx (``nitpicky``) with warnings as errors, rustdoc and TypeDoc likewise, but
not the links between the parts.
"""

from __future__ import annotations

import hashlib
import json
import os
import posixpath
import re
import shutil
import subprocess
import sys
from html.parser import HTMLParser
from pathlib import Path
from typing import TYPE_CHECKING
from urllib.parse import unquote, urlsplit

from project_site import ADDRESS
from python_pages import MODULES
from sphinx.errors import ExtensionError

if TYPE_CHECKING:
    from collections.abc import Iterator

    from sphinx.application import Sphinx
    from sphinx.config import Config

#: A page at an address that has none of its own, which leads to the page in its place. A fragment
#: that names an item, `#symcrys.Setting.orbit`, leads to the page of the item among `{items}`, or
#: to that of the class it belongs to; without scripts the page leads to the page in its place.
REDIRECT = """\
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="robots" content="noindex">
<title>symcrys</title>
<script>
const items = new Set({items});
let item = location.hash.slice(1);
while (item && !items.has(item)) item = item.slice(0, Math.max(item.lastIndexOf('.'), 0));
const page = item ? `../../python/api/${{item}}.html` : '{target}';
location.replace(page + location.hash);
</script>
<noscript><meta http-equiv="refresh" content="0; url={target}"></noscript>
</head>
<body><p>This page is <a href="{target}">{target}</a>.</p></body>
</html>
"""

# A link of a page to the published site by its address, or a picture of it: the attribute with its
# quote, the page and what follows it.
_ADDRESSED = re.compile(rf"""(\s(?:href|src)=(["']))({re.escape(ADDRESS)})([^"'#?]*)(?=["'#?])""")


def _run(command: list[str], cwd: Path, env: dict[str, str] | None = None) -> None:
    result = subprocess.run(command, cwd=cwd, env={**os.environ, **(env or {})}, check=False)
    if result.returncode != 0:
        raise ExtensionError(f"{' '.join(command)} failed (exit status {result.returncode})")


def _python(site: Path, out: Path) -> None:
    """The reference of the Python package: its pages are written into `_build/python/`."""
    build = site / "_build" / "python"
    pages = build / "pages"
    shutil.rmtree(build, ignore_errors=True)
    shutil.rmtree(out, ignore_errors=True)
    pages.mkdir(parents=True)
    options = ["-W", "--keep-going", "-q", "-b", "html", "-d", str(build / "doctrees")]
    _run(
        [sys.executable, "-m", "sphinx", *options, "-c", "python", str(pages), str(out)],
        site,
    )


def _redirects(outdir: Path) -> None:
    """The addresses of the Python reference within the guide, one page for each module; and the
    front page of rustdoc, which it links from its pages of settings and help and does not make."""
    items = sorted(page.stem for page in (outdir / "python" / "api").glob("*.html"))
    targets: dict[str, tuple[str, list[str]]] = {"rust/index.html": ("symcrys/index.html", [])}
    for page in ("index", *MODULES):
        own = [item for item in items if item.startswith(f"{page}.")]
        targets[f"reference/python/{page}.html"] = (f"../../python/{page}.html", own)
    for address, (target, own) in targets.items():
        path = outdir / address
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(REDIRECT.format(target=target, items=json.dumps(own)), encoding="utf-8")


def _rustdoc(site: Path, out: Path) -> None:
    """rustdoc of the crate alone, in a directory of its own within the target directory of
    Cargo, so that the documentation of other crates built there stays out of the site."""
    workspace = site.parent
    metadata = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"],
        cwd=workspace,
        capture_output=True,
        text=True,
        check=True,
    )
    target = Path(json.loads(metadata.stdout)["target_directory"]) / "site"
    # Cargo runs rustdoc again where its flags change, not where a file that they name does: the
    # flags name copies of the files of the bar by their content.
    flags = ["-D", "warnings"]
    target.mkdir(parents=True, exist_ok=True)
    for option, name in (("--html-before-content", "bar.html"), ("--extend-css", "bar.css")):
        content = (site / "rustdoc" / name).read_bytes()
        copy = target / f"{hashlib.sha256(content).hexdigest()[:16]}-{name}"
        copy.write_bytes(content)
        flags += [option, str(copy)]
    _run(
        ["cargo", "doc", "--no-deps", "--locked", "-p", "symcrys", "--target-dir", str(target)],
        workspace,
        {"CARGO_ENCODED_RUSTDOCFLAGS": "\x1f".join(flags)},
    )
    shutil.rmtree(out, ignore_errors=True)
    shutil.copytree(target / "doc", out, ignore=shutil.ignore_patterns(".lock"))


def _typedoc(site: Path, out: Path) -> None:
    typedoc = site / "node_modules" / ".bin" / "typedoc"
    _run([str(typedoc), "--options", "typedoc.json", "--out", str(out)], site)


def _pages(outdir: Path) -> Iterator[tuple[Path, str]]:
    """The pages of every part of the site; the files that a theme has in `_static` are none."""
    for page in sorted(outdir.rglob("*.html")):
        if "_static" in page.relative_to(outdir).parts:
            continue
        yield page, page.read_text(encoding="utf-8")


def relative_links(html: str, root: str) -> str:
    """The HTML of a page with its links to the published site relative to `root`, the way from the
    page to the start page of the site; a directory is named by its index, which a file opened
    without a server needs.

    >>> relative_links(f'<a href="{ADDRESS}">, <a href="{ADDRESS}numbers.html#errors">', "../..")
    '<a href="../../index.html">, <a href="../../numbers.html#errors">'
    >>> relative_links(f'<img src="{ADDRESS}_static/favicon.svg">', "..")
    '<img src="../_static/favicon.svg">'
    """

    def relative(link: re.Match[str]) -> str:
        path = link[4]
        if not path or path.endswith("/"):
            path += "index.html"
        return f"{link[1]}{posixpath.normpath(posixpath.join(root, path))}"

    return _ADDRESSED.sub(relative, html)


def _make_links_relative(outdir: Path) -> None:
    for page, html in _pages(outdir):
        root = Path(os.path.relpath(outdir, page.parent)).as_posix()
        changed = relative_links(html, root)
        if changed != html:
            page.write_text(changed, encoding="utf-8")


class _Links(HTMLParser):
    """The targets of the links (`href`) and of the resources (`src`) of a page."""

    def __init__(self) -> None:
        super().__init__()
        self.targets: set[str] = set()

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        self.targets.update(v for k, v in attrs if k in ("href", "src") and v is not None)


def _check_links(outdir: Path) -> None:
    missing = []
    for page, html in _pages(outdir):
        links = _Links()
        links.feed(html)
        for target in sorted(links.targets):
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


def _config_inited(app: Sphinx, config: Config) -> None:
    # Links to the Python reference are relative to the page, as those to another page of the site.
    inventory = Path(app.outdir) / "python" / "objects.inv"
    config.intersphinx_mapping["symcrys"] = ("python", str(inventory))


def _builder_inited(app: Sphinx) -> None:
    _python(Path(app.srcdir), Path(app.outdir) / "python")


def _build_finished(app: Sphinx, exception: Exception | None) -> None:
    if exception is not None or app.builder.format != "html":
        return
    site, outdir = Path(app.srcdir), Path(app.outdir)
    _rustdoc(site, outdir / "rust")
    _typedoc(site, outdir / "ts")
    _redirects(outdir)
    _make_links_relative(outdir)
    _check_links(outdir)


def setup(app: Sphinx) -> dict[str, object]:
    # Before intersphinx checks its mapping (priority 800) and reads the inventories (500).
    app.connect("config-inited", _config_inited, priority=700)
    app.connect("builder-inited", _builder_inited, priority=400)
    app.connect("build-finished", _build_finished)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
