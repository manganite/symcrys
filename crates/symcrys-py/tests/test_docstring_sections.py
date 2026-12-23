"""The form of the docstrings (GUIDE.md §5, "Bindings") of everything that the package documents:
the sections of numpydoc in their order, the parameters of the signature, the attributes of an
error, the constants of a module, the errors by their classes, a sentence before each example, and
no citation. That the items which a docstring names exist is checked by the build of the
reference (`docs/_ext/docstring_names.py`).
"""

from __future__ import annotations

import builtins
import doctest
import enum
import inspect
import re

import symcrys
from symcrys import _arrays, _types
from docstrings import SECTIONS, entries, sections
from test_package import documented

# A place in print: a table, a page, a chapter, a part, a figure, a section or an equation with its
# number. In lower case a part is one of an operation ("the translation part 0,0,1/2"). The npm
# package has the same pattern (`crates/symcrys-wasm/tests/terms.test.js`).
CITATION = re.compile(
    r"\b(?:[Tt]ables?|[Tt]ab\.|[Pp]p?\.|[Pp]ages?|[Cc]hapters?|[Cc]h\.|[Ss]ections?|Parts?|[Ff]igures?"
    r"|[Ff]igs?\.|[Vv]ol\.)\s*(?:[A-E]\d?|\d+)(?![\w/])|\b[Ee]qs?\.\s*\(?\d|§|\b[Pp]rinted source\b"
)


def items() -> list[tuple[str, object, dict[str, str]]]:
    """What the package documents, with the variants nested in its classes, each with its name and
    its sections."""
    found = [(name, item) for name, item, _ in documented()]
    found += [
        (f"{name}.{variant.__name__}", variant)
        for name, item in found
        if isinstance(item, type)
        for variant in vars(item).values()
        if isinstance(variant, type) and variant.__qualname__.startswith(f"{item.__qualname__}.")
    ]
    return [(name, item, dict(sections(item, name))) for name, item in found]


def signature_of(item: object) -> list[inspect.Parameter] | None:
    """What a caller passes to a method or a class, nothing to an attribute, a module or a class
    that only the package makes, as the errors are; `None` where the signature does not name it:
    ``*args``, and that of `enum`, which is another in each version of Python."""
    if not callable(item) or (isinstance(item, type) and issubclass(item, Exception)):
        return []
    if isinstance(item, type) and issubclass(item, enum.Enum):
        return None
    try:
        signature = inspect.signature(item)
    except ValueError:
        return []
    taken = [p for name, p in signature.parameters.items() if name not in ("self", "cls")]
    return None if any(p.kind in (p.VAR_POSITIONAL, p.VAR_KEYWORD) for p in taken) else taken


def test_the_sections_are_those_of_numpydoc_in_their_order() -> None:
    for name, item, found in items():
        names = [section for section, _ in sections(item, name)[1:]]
        assert names == [s for s in SECTIONS if s in names], f"{name}: {names}"
        assert all(text.strip() for text in found.values()), f"{name}: an empty section"
        assert "Examples" in names, f"{name}: no examples"
        # A method and an attribute say of what type their value is.
        has_value = not (isinstance(item, type) or inspect.ismodule(item))
        assert ("Returns" in names) == has_value, f"{name}: the section Returns"


def test_the_parameters_are_those_of_the_signature() -> None:
    checked = 0
    for name, item, found in items():
        described = {}
        for line, text in entries(found.get("Parameters", ""), name):
            names, colon, kind = line.partition(" : ")
            assert colon and kind and text, f"{name}: {line}: a name, a type and a description"
            described.update(dict.fromkeys(names.split(", "), kind))
            # Leaving an argument out need not be the same as passing its default: a tolerance is
            # refused where nothing is compared within it.
            if kind.endswith(", optional"):
                assert re.search("where (it is|they are) not given", text, re.I), (
                    f"{name}: {line}: what holds where it is not given"
                )
        taken = signature_of(item)
        if taken is None:
            continue
        assert list(described) == [p.name for p in taken], f"{name}: {list(described)}"
        for p in taken:
            optional = p.default is not inspect.Parameter.empty
            assert described[p.name].endswith(", optional") == optional, f"{name}: {p.name}"
        checked += len(taken)
    assert checked


def test_the_attributes_are_those_of_an_error_and_the_constants_of_a_module() -> None:
    # The constants and type aliases of the package are described where they are defined.
    modules = {"symcrys": (symcrys, _types, _arrays)}
    documented_names = {name for name, _, _ in items()}
    checked = 0
    for name, item, found in items():
        described = [
            line.partition(" : ")
            for source in modules.get(name, (item,))
            for line, text in entries(dict(sections(source, name)).get("Attributes", ""), name)
            if text
        ]
        names = [n for n, _, _ in described]
        assert all(kind for _, _, kind in described), f"{name}: a type"
        if isinstance(item, type) and issubclass(item, symcrys.SymcrysError):
            assert names == list(item._fields), f"{name}: {names}"
        elif inspect.ismodule(item):
            source = inspect.getsource(item)
            # The union of the symbols of a family has a comment before it instead.
            data = [
                n for n in item.__all__
                if f"{name}.{n}" not in documented_names
                and not re.search(rf"^#: .+\n{n}: ", source, re.M)
            ]
            assert sorted(names) == sorted(data), f"{name}: {set(names) ^ set(data)}"
        else:
            assert "Attributes" not in found, name
        checked += len(names)
    assert checked > 100


def test_the_errors_are_classes_and_have_a_section() -> None:
    for name, _, found in items():
        raised = entries(found.get("Raises", ""), name)
        for error, text in raised:
            value = getattr(symcrys, error, getattr(builtins, error, None))
            assert isinstance(value, type) and issubclass(value, Exception), f"{name}: {error}"
            assert text, f"{name}: {error}: the cases for which it is raised"
        assert len({error for error, _ in raised}) == len(raised), f"{name}: an error twice"
        assert not re.search(r"\bRaises\s", "\n".join(found.values())), f"{name}: in a sentence"


def test_what_is_returned_and_seen_also_is_described() -> None:
    for name, _, found in items():
        assert len(entries(found.get("Returns", ""), name)) == ("Returns" in found), name
        for line, text in entries(found.get("See Also", ""), name):
            assert re.match(r"[\w.]+ : \S", f"{line} {text}"), f"{name}: {line}: a word on it"


def test_a_sentence_stands_before_every_example() -> None:
    for name, _, found in items():
        examples = found["Examples"]
        before = "\n".join(text for section, text in found.items() if section != "Examples")
        assert ">>> " not in before, f"{name}: the examples come last"
        sentence = False
        for block in re.split(r"\n\s*\n", examples):
            if block.startswith(">>> "):
                assert sentence, f"{name}: no sentence before the example\n{block}"
                # As wide as the column of the reference shows.
                assert max(map(len, block.splitlines())) <= 75, f"{name}: a long line\n{block}"
                sentence = False
            else:
                assert block.endswith((":", ".")), f"{name}: no sentence\n{block}"
                sentence = True
        assert not sentence, f"{name}: the last sentence has an example"


def test_no_docstring_cites_a_place_in_print() -> None:
    # The sources are in the conventions, which a class or module links.
    cited = [
        f"{name}: {citation[0]}"
        for name, _, found in items()
        for citation in CITATION.finditer(" ".join("\n".join(found.values()).split()))
    ]
    assert not cited, "\n".join(cited)
    for text in ["ITA 2016 Table 3.2.3.2", "(pp. 742–769)", "ITC Vol. D", "Chapter 2.2", "Part 2 (",
                 "Tab. 2.9", "Eq. (21)", "eq. (1.5.2.2)", "its footnote §"]:
        assert CITATION.search(text), text
    for text in ["the translation part 0,0,1/2", "the rotation part 3", "the tables of Litvin"]:
        assert not CITATION.search(text), text


def test_the_examples_of_an_item_run_by_themselves() -> None:
    # Copied into a notebook: what an example uses is imported in the docstring.
    runner = doctest.DocTestRunner()
    for name, _, found in items():
        runner.run(doctest.DocTestParser().get_doctest(found["Examples"], {}, name, None, None))
    result = runner.summarize(verbose=False)
    assert result.attempted and not result.failed
