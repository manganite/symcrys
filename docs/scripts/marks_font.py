"""Makes ``_static/dejavu/DejaVuSans-marks.woff2``, the font of the letters and digits with a
combining mark (``_ext/combining_marks.py``), from ``DejaVuSans.ttf`` of DejaVu 2.37, whose licence
stands beside the result:

    python docs/scripts/marks_font.py DejaVuSans.ttf

with ``fonttools`` 4.69.1 and ``brotli`` 1.2.1 installed. No tool of the site needs them, and no gate
runs this script: the font is kept in the repository.

It keeps the letters A–Z and a–z, the digits, the three marks and the anchors by which the marks are
placed, without hinting. DejaVu Sans offers these anchors for text in Latin script and not for text of
no script, which a digit with its mark in an element of its own is to some browsers (Firefox): the
script gives them to both.
"""

import sys
from pathlib import Path
from string import ascii_letters, digits

from fontTools import subset

OUT = Path(__file__).parents[1] / "_static" / "dejavu" / "DejaVuSans-marks.woff2"

options = subset.Options()
options.layout_scripts = ["DFLT", "latn"]
options.layout_features = ["ccmp", "mark", "mkmk"]
options.hinting = False
options.flavor = "woff2"
options.drop_tables += ["FFTM"]
font = subset.load_font(sys.argv[1], options)
kept = subset.Subsetter(options)
kept.populate(text=ascii_letters + digits, unicodes=[0x0304, 0x0305, 0x0332])
kept.subset(font)

scripts = {r.ScriptTag: r.Script for r in font["GPOS"].table.ScriptList.ScriptRecord}
scripts["DFLT"].DefaultLangSys = scripts["latn"].DefaultLangSys
subset.save_font(font, str(OUT), options)
