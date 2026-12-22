"""The combining marks of symbols, the overbar (3̄, x̄: U+0304 or U+0305) and the underline of
Shubnikov's notation (1̲: U+0332), shown on their letter or digit.

A font places a combining mark by an anchor of the character it stands on. Many fonts have none for
digits, and some none for letters either, and the mark then stands beside the character: the bar of
``3̄m`` between 3 and m, that of ``x̄,y`` over the comma. Which font a reader has is not known, so
that every letter or digit with such a mark, in text, inline code and code blocks alike, becomes a
span of the class ``marked``, to which ``_static/combining_marks.css`` gives a font shipped with the
site that has the anchors: DejaVu Sans, reduced by ``scripts/marks_font.py``.

Other ways do not serve. A rule of the style sheet alone cannot select a character within a text. A
bar drawn by the style sheet needs the mark in an element of its own to hide it, which separates it
from its character for a screen reader. One such font for the whole site would change its look, and
its monospaced companion, DejaVu Sans Mono, places U+0305 beside digits too.

The spans are written into the HTML of a page, not into its document tree, so that the search index
is the one without them; the character and its mark stay together in one text.
"""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from docutils import nodes
    from sphinx.application import Sphinx

# A tag, which is kept as it is, or a letter or digit with its marks.
_TAG_OR_MARKED = re.compile(r"(<[^>]*>)|([^\W_][\u0304\u0305\u0332]+)")


def mark(html: str) -> str:
    """The HTML with each letter or digit that carries a combining mark in a span.

    >>> mark("<p>P3̄m1</p>") == '<p>P<span class="marked">3̄</span>m1</p>'
    True
    """
    return _TAG_OR_MARKED.sub(lambda m: m[1] or f'<span class="marked">{m[2]}</span>', html)


def _mark_page(
    app: Sphinx, pagename: str, templatename: str, context: dict[str, Any], doctree: nodes.document
) -> None:
    for part in ("body", "toc"):
        if part in context:
            context[part] = mark(context[part])


def setup(app: Sphinx) -> dict[str, object]:
    app.connect("html-page-context", _mark_page)
    app.add_css_file("combining_marks.css")
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
