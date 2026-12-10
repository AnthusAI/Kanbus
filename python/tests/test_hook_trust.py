from __future__ import annotations

from pathlib import Path

import pytest

from kanbus.hook_trust import (
    hook_configuration_fingerprint,
    hooks_are_trusted,
    trust_repository_hooks,
    untrust_repository_hooks,
)
from kanbus.models import HookDefinition, HooksConfiguration

FINGERPRINT_SHARED_WITH_RUST_IMPLEMENTATION = (
    "3ea7184572c15fbdbbf7f2b50bd99d9c6ce57f8859a8c5fdb45c7be76766f55d"
)


def build_configuration(command_word: str = "record") -> HooksConfiguration:
    return HooksConfiguration(
        after={
            "issue.create": [
                HookDefinition(
                    id="after-create",
                    command=["./record.sh", command_word],
                    env={"HOOK_LOG_PATH": "./hook.log", "A": "é"},
                )
            ]
        }
    )


@pytest.fixture(autouse=True)
def isolated_trust_store(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("KANBUS_HOOK_TRUST_FILE", str(tmp_path / "trust.json"))
    monkeypatch.delenv("KANBUS_TRUST_HOOKS", raising=False)


def test_fingerprint_matches_the_rust_implementation() -> None:
    assert (
        hook_configuration_fingerprint(build_configuration())
        == FINGERPRINT_SHARED_WITH_RUST_IMPLEMENTATION
    )


def test_fingerprint_changes_when_a_command_changes() -> None:
    assert hook_configuration_fingerprint(
        build_configuration("record")
    ) != hook_configuration_fingerprint(build_configuration("other"))


def test_trust_round_trip_and_invalidation(tmp_path: Path) -> None:
    repository = tmp_path / "repo"
    repository.mkdir()
    assert not hooks_are_trusted(repository, build_configuration())
    trust_repository_hooks(repository, build_configuration())
    assert hooks_are_trusted(repository, build_configuration())
    assert not hooks_are_trusted(repository, build_configuration("other"))
    assert untrust_repository_hooks(repository)
    assert not untrust_repository_hooks(repository)
    assert not hooks_are_trusted(repository, build_configuration())


def test_environment_declares_every_repository_trusted(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("KANBUS_TRUST_HOOKS", "1")
    assert hooks_are_trusted(tmp_path, build_configuration())
