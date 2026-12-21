"""The Python examples of the guide of the documentation site (`docs/examples/*.py`): each runs with
the installed package and succeeds without writing to its standard error, as the site runs it for
the output it shows; `mypy --strict` checks them with the package (`README.md`, "Development")."""

import os
import subprocess
import sys
from pathlib import Path

import pytest

EXAMPLES = Path(__file__).resolve().parents[3] / "docs" / "examples"


def test_the_guide_has_examples_in_python() -> None:
    assert sorted(EXAMPLES.glob("*.py")), f"Python examples in {EXAMPLES}"


@pytest.mark.parametrize("example", sorted(EXAMPLES.glob("*.py")), ids=lambda path: path.stem)
def test_an_example_of_the_guide_runs(example: Path) -> None:
    # Written and read as UTF-8 on every platform, as the site reads it.
    result = subprocess.run(
        [sys.executable, str(example)],
        env={**os.environ, "PYTHONIOENCODING": "utf-8"},
        capture_output=True,
        encoding="utf-8",
        check=False,
    )
    assert (result.returncode, result.stderr) == (0, ""), result.stderr
