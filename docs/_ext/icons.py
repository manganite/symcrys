"""The icons of a page beside the favicon of the theme, and what a link to the page shows where it is
shared (Open Graph): the picture of the project, the title of the page and one sentence.

The files lie in ``logo/`` and in ``_static/`` of the site, the one place for the page of the project
and the Python reference.
"""

from __future__ import annotations

import re
from html import escape, unescape
from typing import TYPE_CHECKING, Any

from project_site import ADDRESS

if TYPE_CHECKING:
    from docutils import nodes
    from sphinx.application import Sphinx

DESCRIPTION = (
    "Crystallographic symmetry for Rust, Python and TypeScript, following the International Tables."
)


def tags(title: str) -> str:
    """The elements of the head of a page with the title `title`."""
    files = f"{ADDRESS}_static/"
    return f"""
<link rel="icon" type="image/svg+xml" href="{files}favicon.svg">
<link rel="apple-touch-icon" href="{files}apple-touch-icon.png">
<meta property="og:type" content="website">
<meta property="og:site_name" content="symcrys">
<meta property="og:title" content="{escape(title)}">
<meta property="og:description" content="{escape(DESCRIPTION)}">
<meta property="og:image" content="{files}social-preview.png">
<meta property="og:image:width" content="1280">
<meta property="og:image:height" content="640">
<meta name="twitter:card" content="summary_large_image">
"""


def _head(
    app: Sphinx, pagename: str, templatename: str, context: dict[str, Any], doctree: nodes.document
) -> None:
    # The title of a page is HTML, from which its elements are taken out.
    title = unescape(re.sub(r"<[^>]*>", "", context.get("title") or ""))
    if pagename == app.config.root_doc or not title:
        title = app.config.html_title
    context["metatags"] = context.get("metatags", "") + tags(title)


def setup(app: Sphinx) -> dict[str, object]:
    app.connect("html-page-context", _head)
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
