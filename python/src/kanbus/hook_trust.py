"""Per-clone trust for hooks that a repository defines.

Hooks run arbitrary commands, so a freshly cloned repository must not execute
them until the user approves the exact hook configuration. Approval is recorded
outside the repository, keyed by repository path and a fingerprint of the
configuration, so a changed hook needs approval again. The fingerprint and the
trust file are shared with the Rust implementation.
"""

from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path

from kanbus.models import HooksConfiguration

TRUST_STORE_PATH_ENVIRONMENT_VARIABLE = "KANBUS_HOOK_TRUST_FILE"
TRUST_ALL_ENVIRONMENT_VARIABLE = "KANBUS_TRUST_HOOKS"


def trust_store_path() -> Path:
    """Return the path of the file that records trusted repositories."""
    explicit_path = os.environ.get(TRUST_STORE_PATH_ENVIRONMENT_VARIABLE, "").strip()
    if explicit_path:
        return Path(explicit_path)
    return Path.home() / ".kanbus" / "trusted-hooks.json"


def hooks_trusted_by_environment() -> bool:
    """Return whether the environment declares every repository's hooks trusted."""
    raw_value = os.environ.get(TRUST_ALL_ENVIRONMENT_VARIABLE, "").strip().lower()
    return raw_value in {"1", "true", "yes", "on"}


def _compact_json(value: object) -> str:
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False, sort_keys=True)


def hook_configuration_fingerprint(configuration: HooksConfiguration) -> str:
    """Return a stable digest of every command the configuration can run."""
    fingerprint_lines: list[str] = []
    for phase_name, hooks_by_event in (
        ("before", configuration.before),
        ("after", configuration.after),
    ):
        for event_name in sorted(hooks_by_event):
            for hook in hooks_by_event[event_name]:
                fingerprint_lines.append(
                    "\t".join(
                        [
                            phase_name,
                            event_name,
                            hook.id,
                            _compact_json(hook.command),
                            hook.cwd or "",
                            _compact_json(hook.env),
                        ]
                    )
                )
    return hashlib.sha256("\n".join(fingerprint_lines).encode("utf-8")).hexdigest()


def _repository_key(repository_root: Path) -> str:
    return str(repository_root.resolve())


def _read_trust_store() -> dict[str, str]:
    try:
        stored = json.loads(trust_store_path().read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}
    return stored if isinstance(stored, dict) else {}


def _write_trust_store(store: dict[str, str]) -> None:
    path = trust_store_path()
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(store, indent=2, sort_keys=True), encoding="utf-8")


def hooks_are_trusted(repository_root: Path, configuration: HooksConfiguration) -> bool:
    """Return whether this exact hook configuration is approved for the repository."""
    if hooks_trusted_by_environment():
        return True
    approved = _read_trust_store().get(_repository_key(repository_root))
    return approved == hook_configuration_fingerprint(configuration)


def trust_repository_hooks(
    repository_root: Path, configuration: HooksConfiguration
) -> None:
    """Approve the repository's current hook configuration."""
    store = _read_trust_store()
    store[_repository_key(repository_root)] = hook_configuration_fingerprint(
        configuration
    )
    _write_trust_store(store)


def untrust_repository_hooks(repository_root: Path) -> bool:
    """Withdraw approval and return whether the repository had been trusted."""
    store = _read_trust_store()
    removed = store.pop(_repository_key(repository_root), None) is not None
    if removed:
        _write_trust_store(store)
    return removed
