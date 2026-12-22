"""The overbar of a digit (3̄, a digit followed by U+0304 or U+0305) drawn by the style sheet of the
site. Text fonts, among them the usual ones of Linux, place a combining mark over a letter but
beside a digit, so that the bar of ``3̄m`` stands between 3 and m. Each such digit becomes a span of
the class ``overbar``, over which ``_static/overbars.css`` draws the bar; the mark stays in the text,
without a size, so that a copied symbol keeps it.
"""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, Any

from docutils import nodes
from sphinx.transforms.post_transforms import SphinxPostTransform

if TYPE_CHECKING:
    from sphinx.application import Sphinx

_OVERBAR = re.compile("([0-9])([̄̅])")


class Overbars(SphinxPostTransform):
    """A digit with a combining overbar, in text and in inline code, as a span."""

    default_priority = 900
    formats = ("html",)

    def run(self, **kwargs: Any) -> None:
        for text in list(self.document.findall(nodes.Text)):
            parent = text.parent
            if isinstance(parent, nodes.literal_block) or not _OVERBAR.search(text):
                continue
            # The text before a digit, the digit, its mark, and so on; the text after the last mark.
            parts = _OVERBAR.split(text)
            new: list[nodes.Node] = []
            for before, digit, mark in zip(parts[0::3], parts[1::3], parts[2::3], strict=False):
                bar = nodes.inline("", mark, classes=["overbar-mark"])
                new += [nodes.Text(before), nodes.inline("", digit, bar, classes=["overbar"])]
            new.append(nodes.Text(parts[-1]))
            parent.replace(text, [node for node in new if node.astext()])


def setup(app: Sphinx) -> dict[str, object]:
    app.add_post_transform(Overbars)
    app.add_css_file("overbars.css")
    return {"version": "1", "parallel_read_safe": True, "parallel_write_safe": True}
