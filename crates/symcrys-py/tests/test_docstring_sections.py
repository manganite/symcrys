"""The form of the docstrings (GUIDE.md §5, "Bindings"): the sections of numpydoc in their
order, the parameters of the signature, the errors by their classes, and a sentence before each
example. That the items which a docstring names exist is checked by the build of the reference
(`docs/_ext/docstring_names.py`).
"""

from __future__ import annotations

import builtins
import doctest
import inspect
import re

import symcrys
from docstrings import SECTIONS, entries, sections
from test_package import documented

#: The classes whose docstrings, those of their members included, have the form, by the name under
#: which the package exports them.
CONVERTED = {
    "symcrys.Setting",
    "symcrys.SiteSymmetry",
    "symcrys.OrbitEntry",
    "symcrys.WyckoffPosition",
    "symcrys.MagneticWyckoffPosition",
    "symcrys.WyckoffDistance",
}


def converted() -> list[tuple[str, object]]:
    """The items whose docstrings have the form: the classes of `CONVERTED` and their members."""
    found = [
        (name, item)
        for name, item, _ in documented()
        if name in CONVERTED or name.rpartition(".")[0] in CONVERTED
    ]
    assert CONVERTED <= {name for name, _ in found}
    return found


def parameters(item: object) -> list[inspect.Parameter]:
    """What a caller passes to a method or a class; nothing for an attribute, and for a class that
    only the package makes, which has no signature."""
    if not callable(item):
        return []
    try:
        signature = inspect.signature(item)
    except ValueError:
        return []
    return [p for name, p in signature.parameters.items() if name not in ("self", "cls")]


def test_the_sections_are_those_of_numpydoc_in_their_order() -> None:
    for name, item in converted():
        found = sections(item)
        names = [section for section, _ in found[1:]]
        assert names == [s for s in SECTIONS if s in names], name
        assert all(text.strip() for _, text in found), f"{name}: no section is empty"
        assert "Examples" in names, name
        # A method and an attribute say of what type their value is.
        assert ("Returns" in names) is not isinstance(item, type), name


def test_the_parameters_are_those_of_the_signature() -> None:
    checked = 0
    for name, item in converted():
        described = {}
        for line, text in entries(dict(sections(item)).get("Parameters", "")):
            names, colon, kind = line.partition(" : ")
            assert colon and kind and text, f"{name}: {line}: a name, a type and a description"
            described.update(dict.fromkeys(names.split(", "), (kind, text)))
        taken = parameters(item)
        assert list(described) == [p.name for p in taken], name
        for p in taken:
            kind, text = described[p.name]
            optional = p.default is not inspect.Parameter.empty
            assert kind.endswith(", optional") == optional, f"{name}: {p.name}"
            # A tolerance that is given is refused where nothing is compared within it, so that
            # leaving it out is not the same as passing `EPSILON`.
            if p.name == "tolerance":
                assert re.search(r"\bonly: .*`EPSILON`\) where it is not given\b", text), name
        checked += len(taken)
    assert checked


def test_the_errors_are_classes_and_have_a_section() -> None:
    for name, item in converted():
        found = dict(sections(item))
        raised = entries(found.get("Raises", ""))
        for error, text in raised:
            value = getattr(symcrys, error, getattr(builtins, error, None))
            assert isinstance(value, type) and issubclass(value, Exception), f"{name}: {error}"
            assert text, f"{name}: {error}: the cases for which it is raised"
        assert len({error for error, _ in raised}) == len(raised), name
        assert raised or not parameters(item), f"{name}: what takes an argument raises an error"
        assert not re.search(r"\bRaises\s", "\n".join(found.values())), f"{name}: in a sentence"


def test_what_is_returned_and_seen_also_is_described() -> None:
    for name, item in converted():
        found = dict(sections(item))
        assert len(entries(found.get("Returns", ""))) == ("Returns" in found), name
        for line, text in entries(found.get("See Also", "")):
            assert re.match(r"[\w.]+ : \S", f"{line} {text}"), f"{name}: {line}: a word on it"


def test_a_sentence_stands_before_every_example() -> None:
    for name, item in converted():
        *before, (_, examples) = sections(item)
        assert not any(">>> " in text for _, text in before), f"{name}: the examples come last"
        sentence = False
        for block in re.split(r"\n\s*\n", examples):
            if block.startswith(">>> "):
                assert sentence, f"{name}: no sentence before the example\n{block}"
                # As wide as the column of the reference shows.
                assert max(map(len, block.splitlines())) <= 75, f"{name}: a long line\n{block}"
                sentence = False
            else:
                assert re.match(r"[A-Z0-9`]", block) and block.endswith((":", ".")), block
                sentence = True
        assert not sentence, f"{name}: the last sentence has an example"


def test_the_examples_of_an_item_run_by_themselves() -> None:
    # Copied into a notebook: what an example uses is imported in the docstring.
    runner = doctest.DocTestRunner()
    for name, item in converted():
        text = dict(sections(item))["Examples"]
        runner.run(doctest.DocTestParser().get_doctest(text, {}, name, None, None))
    result = runner.summarize(verbose=False)
    assert result.attempted and not result.failed
