"""The form of the docstrings (GUIDE.md §5, "Bindings"): the sections of numpydoc in their
order, the parameters of the signature, the errors by their classes, a sentence before each example,
and no citation. That the items which a docstring names exist is checked by the build of the
reference (`docs/_ext/docstring_names.py`).
"""

from __future__ import annotations

import builtins
import doctest
import enum
import inspect
import re

import symcrys
from docstrings import SECTIONS, entries, sections
from test_package import documented

#: The classes and modules whose docstrings have the form, a class with its members, by the name
#: under which the package exports them.
CONVERTED = {
    # The groups of a caller and the tensors.
    "symcrys.AffineGroup",
    "symcrys.AffineIdentified",
    "symcrys.CartesianGroup",
    "symcrys.CartesianIdentified",
    "symcrys.CartesianOp",
    "symcrys.CartesianOperationDescription",
    "symcrys.Identified",
    "symcrys.IntrinsicSymmetry",
    "symcrys.MagneticTensorProperty",
    "symcrys.MagneticTensorSpec",
    "symcrys.OrthogonalMatrix",
    "symcrys.PointGroupMap",
    "symcrys.Tensor",
    "symcrys.TensorForm",
    "symcrys.TensorKind",
    "symcrys.TensorProperty",
    "symcrys.TensorRank",
    "symcrys.TensorSpec",
    "symcrys.TimeParity",
    "symcrys.VoigtFactor",
    # The settings and what is asked of them.
    "symcrys.Setting",
    "symcrys.SiteSymmetry",
    "symcrys.OrbitEntry",
    "symcrys.WyckoffPosition",
    "symcrys.MagneticWyckoffPosition",
    "symcrys.WyckoffDistance",
    "symcrys.FamilyGroupMap",
    "symcrys.crystal_classes",
    "symcrys.crystal_classes.CrystalClass",
    "symcrys.crystal_classes.CrystalFamily",
    "symcrys.crystal_classes.CrystalFormType",
    "symcrys.crystal_classes.CrystalSystem",
    "symcrys.crystal_classes.Eigensymmetry",
    "symcrys.crystal_classes.HhlCondition",
    "symcrys.magnetic_point_groups",
    "symcrys.magnetic_point_groups.BlackWhitePointGroup",
    "symcrys.magnetic_point_groups.MagneticPointGroup",
    "symcrys.plane_point_groups",
    "symcrys.plane_point_groups.PlaneCrystalFamily",
    "symcrys.plane_point_groups.PlaneCrystalFormType",
    "symcrys.plane_point_groups.PlaneCrystalSystem",
    "symcrys.plane_point_groups.PlanePointGroup",
    "symcrys.plane_groups",
    "symcrys.plane_groups.PlaneGroup",
    "symcrys.frieze_groups",
    "symcrys.frieze_groups.FriezeGroup",
    "symcrys.line_point_groups",
    "symcrys.line_point_groups.LineCrystalFormType",
    "symcrys.line_point_groups.LinePointGroup",
    "symcrys.line_groups",
    "symcrys.line_groups.LineGroup",
    "symcrys.SymOp",
    "symcrys.OperationDescription",
    "symcrys.AffineOperationDescription",
    "symcrys.OperationKind",
    "symcrys.AffineOperationKind",
    "symcrys.Sense",
    "symcrys.CoordinateChange",
    "symcrys.Coordinates",
    "symcrys.Uvw",
    "symcrys.Hkl",
    "symcrys.Uvtw",
    "symcrys.Hkil",
    "symcrys.SymbolicIndex",
    "symcrys.SymbolicIndices",
    "symcrys.CrystalForm",
    "symcrys.SymmetryElement",
    "symcrys.SymmetryElementKind",
    "symcrys.AsymmetricUnit",
    "symcrys.Inequality",
    "symcrys.Facet",
    "symcrys.SymbolPosition",
    "symcrys.DirectionElements",
    "symcrys.lattices",
    "symcrys.lattices.AxialSystem",
    "symcrys.lattices.BodyCentredTetragonalCell",
    "symcrys.lattices.BravaisLattice",
    "symcrys.lattices.CellAngle",
    "symcrys.lattices.CellAngles",
    "symcrys.lattices.CellChoice",
    "symcrys.lattices.CellParameter",
    "symcrys.lattices.CellParameters",
    "symcrys.lattices.CellRestrictions",
    "symcrys.lattices.CentredCubicCell",
    "symcrys.lattices.CentredOrthorhombicCell",
    "symcrys.lattices.HexagonalCell",
    "symcrys.lattices.LatticeBasis",
    "symcrys.lattices.LatticeCell",
    "symcrys.lattices.LatticeSystem",
    "symcrys.lattices.MonoclinicCell",
    "symcrys.lattices.OrthorhombicSetting",
    "symcrys.lattices.PlaneBravaisLattice",
    "symcrys.lattices.PlaneCellParameters",
    "symcrys.lattices.PlaneLatticeSystem",
    "symcrys.lattices.PrimitiveTetragonalCell",
    "symcrys.lattices.RhombohedralCell",
    "symcrys.lattices.RhombohedralSetting",
    "symcrys.lattices.TripleHexagonalCell",
    "symcrys.lattices.UniqueAxis",
}

# A place in print: a table, a page, a chapter, a part, a figure or a section with its number.
CITATION = re.compile(
    # A fraction after a word ("a part 1/2 of the cell") is no number of a part.
    r"\b(?:tables?|pp?\.|pages?|chapters?|ch\.|sections?|parts?|figures?|figs?\.|vol\.)"
    r"\s*(?:(?-i:[A-E])\d?|\d+)(?![\w/])|§|\bprinted source\b",
    re.IGNORECASE,
)


def converted() -> list[tuple[str, object, dict[str, str]]]:
    """The items whose docstrings have the form, `CONVERTED`, the members of its classes and the
    variants nested in them, each with its name and its sections."""
    found = [
        (name, item, dict(sections(item, name)))
        for name, item, _ in documented()
        if name in CONVERTED
        or (name.rpartition(".")[0] in CONVERTED and not isinstance(item, type))
    ]
    assert CONVERTED <= {name for name, _, _ in found}
    variants = [
        (f"{name}.{variant.__name__}", variant)
        for name, item, _ in found
        if isinstance(item, type)
        for variant in vars(item).values()
        if isinstance(variant, type) and variant.__qualname__.startswith(f"{item.__qualname__}.")
    ]
    return found + [(name, item, dict(sections(item, name))) for name, item in variants]


def signature_of(item: object) -> list[inspect.Parameter] | None:
    """What a caller passes to a method or a class, nothing to an attribute, a module or a class
    that only the package makes; `None` where the signature does not name it: ``*args``, and that of
    `enum`, which is another in each version of Python."""
    if not callable(item):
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
    for name, item, found in converted():
        names = [section for section, _ in sections(item, name)[1:]]
        assert names == [s for s in SECTIONS if s in names], f"{name}: {names}"
        assert all(text.strip() for text in found.values()), f"{name}: an empty section"
        assert "Examples" in names, f"{name}: no examples"
        # A method and an attribute say of what type their value is.
        has_value = not (isinstance(item, type) or inspect.ismodule(item))
        assert ("Returns" in names) == has_value, f"{name}: the section Returns"


def test_the_parameters_are_those_of_the_signature() -> None:
    checked = 0
    for name, item, found in converted():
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


def test_the_errors_are_classes_and_have_a_section() -> None:
    for name, _, found in converted():
        raised = entries(found.get("Raises", ""), name)
        for error, text in raised:
            value = getattr(symcrys, error, getattr(builtins, error, None))
            assert isinstance(value, type) and issubclass(value, Exception), f"{name}: {error}"
            assert text, f"{name}: {error}: the cases for which it is raised"
        assert len({error for error, _ in raised}) == len(raised), f"{name}: an error twice"
        assert not re.search(r"\bRaises\s", "\n".join(found.values())), f"{name}: in a sentence"


def test_what_is_returned_and_seen_also_is_described() -> None:
    for name, _, found in converted():
        assert len(entries(found.get("Returns", ""), name)) == ("Returns" in found), name
        for line, text in entries(found.get("See Also", ""), name):
            assert re.match(r"[\w.]+ : \S", f"{line} {text}"), f"{name}: {line}: a word on it"


def test_a_sentence_stands_before_every_example() -> None:
    for name, _, found in converted():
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
        for name, _, found in converted()
        for citation in CITATION.finditer(" ".join("\n".join(found.values()).split()))
    ]
    assert not cited, "\n".join(cited)


def test_the_examples_of_an_item_run_by_themselves() -> None:
    # Copied into a notebook: what an example uses is imported in the docstring.
    runner = doctest.DocTestRunner()
    for name, _, found in converted():
        runner.run(doctest.DocTestParser().get_doctest(found["Examples"], {}, name, None, None))
    result = runner.summarize(verbose=False)
    assert result.attempted and not result.failed
