"""Tests for tools/check_test_switch_gating.py."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from types import ModuleType

REPOSITORY_ROOT = Path(__file__).resolve().parents[2]


def load_checker_module() -> ModuleType:
    """
    Load the checker tool as a module.

    :return: The imported tool module.
    :rtype: ModuleType
    """
    specification = importlib.util.spec_from_file_location(
        "check_test_switch_gating",
        REPOSITORY_ROOT / "tools" / "check_test_switch_gating.py",
    )
    assert specification is not None and specification.loader is not None
    module = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(module)
    return module


def test_a_python_read_split_across_lines_is_a_violation(
    tmp_path: Path, monkeypatch
) -> None:
    checker = load_checker_module()
    source_directory = tmp_path / "kanbus"
    source_directory.mkdir()
    (source_directory / "offender.py").write_text(
        "import os\n\nvalue = os.getenv(\n    'KANBUS_TEST_SWITCH'\n)\n",
        encoding="utf-8",
    )
    monkeypatch.setattr(checker, "PYTHON_SOURCE_DIRECTORY", tmp_path)
    monkeypatch.setattr(checker, "PYTHON_GATE_FILE", tmp_path / "unused.py")

    assert checker.find_python_violations() != []


def test_a_rust_read_split_across_lines_is_a_violation(
    tmp_path: Path, monkeypatch
) -> None:
    checker = load_checker_module()
    (tmp_path / "offender.rs").write_text(
        'fn read() {\n    let value = std::env::var(\n        "KANBUS_TEST_SWITCH",\n    );\n}\n',
        encoding="utf-8",
    )
    monkeypatch.setattr(checker, "RUST_SOURCE_DIRECTORY", tmp_path)
    monkeypatch.setattr(checker, "RUST_GATE_FILE", tmp_path / "unused.rs")

    assert checker.find_rust_violations() != []


def test_an_unrelated_environment_read_is_not_a_violation(
    tmp_path: Path, monkeypatch
) -> None:
    checker = load_checker_module()
    (tmp_path / "fine.py").write_text(
        "import os\n\nvalue = os.getenv(\n    'HOME'\n)\n", encoding="utf-8"
    )
    monkeypatch.setattr(checker, "PYTHON_SOURCE_DIRECTORY", tmp_path)
    monkeypatch.setattr(checker, "PYTHON_GATE_FILE", tmp_path / "unused.py")

    assert checker.find_python_violations() == []
