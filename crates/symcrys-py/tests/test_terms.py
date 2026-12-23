"""The texts of the package speak the terms of Python (GUIDE.md §5, "Documentation"): the
docstrings of what it documents, its stubs and the texts it writes itself, in the layer and in the
native module (its refusals), name no item, type or spelling of Rust, and the docstrings and the
strings of the layer and the stubs name no document for the development of the bindings. The texts
of the crate are held by the crate's own test (`src/error/tests/items_of_rust.rs`).
"""

from __future__ import annotations

import ast
import re
from importlib import resources
from pathlib import Path

from test_package import documented

# The sources of the native module, in the checkout.
SOURCES = Path(__file__).resolve().parents[1] / "src"

# The spellings of Rust, each with what it is: a path; the primitive types; the generic types of
# the standard library and of the crate, and its parameter `N`; references and `self`; items of
# the language. A link (a URL of docs.rs) is removed before, so that its path is not taken for one.
RUST = [
    (re.compile(r"::"), "a path"),
    (re.compile(r"\b(?:[iu](?:8|16|32|64|128|size)|f32|f64)\b"), "a primitive type"),
    (
        re.compile(r"\b(?:Vec|Option|Result|Box|Cow|HashMap|BTreeMap|Vector|Matrix)<"),
        "a generic type of Rust",
    ),
    (re.compile(r"<(?:N|\d)\b|, N>|; N\]"), "the dimension as a parameter of a type"),
    (re.compile(r"&(?:str|self|mut)\b|\bSelf\b|'static"), "a reference or self"),
    (
        re.compile(r"\bimpl\s|\bpub\s|\bfn\s|#\[|\bSome\(|\.unwrap\(|\.expect\("),
        "an item of the language",
    ),
]

# In a message the library is symcrys, not the crate (GUIDE.md §5); so it is in a docstring.
CRATE = re.compile(r"\bcrates?\b")


# What names a document for the development of the bindings, or a rule or a decision of one.
DEVELOPMENT = re.compile(
    r"\b(?:MAPPING|GUIDE|AGENTS|CLAUDE)\.md\b|\bdocs/process/|\brules? [A-Z]\b|\bdecisions? \d"
)


def spellings_of_rust(text: str) -> list[str]:
    """The spellings of Rust in `text`, each as what it is and the line where it stands."""
    found = []
    for line in re.sub(r"https?://\S+", "", text).splitlines():
        for pattern, what in RUST:
            m = pattern.search(line)
            if m is not None:
                found.append(f"{what} ({m.group(0)}): {line.strip()}")
    return found


def strings_of_the_layer() -> list[tuple[str, str]]:
    """Every string of the modules of the layer and of the stubs, docstrings included, with the
    name of its file."""
    found = []
    for entry in sorted(resources.files("symcrys").iterdir(), key=lambda e: e.name):
        if not entry.name.endswith((".py", ".pyi")):
            continue
        tree = ast.parse(entry.read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            if isinstance(node, ast.Constant) and isinstance(node.value, str):
                found.append((entry.name, node.value))
    return found


def messages_of_the_layer() -> list[tuple[str, str]]:
    """Every string that a statement `raise` of the modules of the layer holds, with the name of its
    file."""
    found = []
    for entry in sorted(resources.files("symcrys").iterdir(), key=lambda e: e.name):
        if not entry.name.endswith(".py"):
            continue
        for raised in ast.walk(ast.parse(entry.read_text(encoding="utf-8"))):
            if isinstance(raised, ast.Raise):
                found += [
                    (entry.name, node.value)
                    for node in ast.walk(raised)
                    if isinstance(node, ast.Constant) and isinstance(node.value, str)
                ]
    assert found
    return found


def test_the_docstrings_name_no_item_of_rust() -> None:
    found = [
        f"{name}: {s}"
        for name, item, _ in documented()
        for s in spellings_of_rust(item.__doc__ or "")
    ]
    assert not found, "\n".join(found)


def test_the_stubs_and_the_layer_name_no_item_of_rust() -> None:
    found = [
        f"{file}: {s}" for file, string in strings_of_the_layer() for s in spellings_of_rust(string)
    ]
    assert not found, "\n".join(found)


def test_the_docstrings_and_the_layer_name_no_document_for_the_development() -> None:
    texts = [(name, item.__doc__ or "") for name, item, _ in documented()]
    found = [
        f"{name}: {m.group(0)}"
        for name, text in texts + strings_of_the_layer()
        for m in DEVELOPMENT.finditer(" ".join(text.split()))
    ]
    assert not found, "\n".join(found)


def test_the_docstrings_and_the_messages_call_the_library_symcrys() -> None:
    texts = [(name, item.__doc__ or "") for name, item, _ in documented()]
    texts += strings_of_the_native_module() + messages_of_the_layer()
    found = [f"{name}: {text}" for name, text in texts if CRATE.search(text)]
    assert not found, "\n".join(found)


def test_single_backticks_hold_a_name_of_python() -> None:
    # One rule for the docstrings: a name of Python (a class, a function, an argument, a module) in
    # single backticks, anything else, code, a text, a symbol or a formula, in double ones.
    name = re.compile(r"[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*")
    texts = [(n, item.__doc__ or "") for n, item, _ in documented()]
    found = []
    for item, text in texts + strings_of_the_layer():
        prose = re.sub(r"^\s*(?:>>>|\.\.\.).*$", "", text, flags=re.M)
        prose = re.sub(r"``.*?``", "", prose, flags=re.S)
        found += [
            f"{item}: {held}" for held in re.findall(r"`([^`]*)`", prose) if not name.fullmatch(held)
        ]
    assert not found, "\n".join(found)


def strings_of_the_native_module() -> list[tuple[str, str]]:
    """Every string literal of the native module, its refusals and the names it reads, with the
    name of its file."""
    found = []
    literal = re.compile(r'"((?:[^"\\]|\\.)*)"', re.S)
    for source in sorted(SOURCES.glob("*.rs")):
        code = "\n".join(
            line
            for line in source.read_text(encoding="utf-8").splitlines()
            if not line.lstrip().startswith("//")
        )
        found += [
            (source.name, re.sub(r"\\\n\s*", "", m.group(1))) for m in literal.finditer(code)
        ]
    return found


def test_the_texts_of_the_native_module_name_no_item_of_rust() -> None:
    found = [
        f"{file}: {s}"
        for file, text in strings_of_the_native_module()
        for s in spellings_of_rust(text)
    ]
    assert not found, "\n".join(found)
