"""Behave steps for configuration loading."""

from __future__ import annotations

import copy
import os
import sys
from pathlib import Path
from types import SimpleNamespace

import yaml
from behave import given, then, when

from kanbus.config import DEFAULT_CONFIGURATION
from kanbus.config_loader import (
    ConfigurationError,
    load_project_configuration,
    load_repository_environment,
)

from features.steps.shared import ensure_git_repository, initialize_default_project


def _track_env_restore(context: object, name: str) -> None:
    tracked = context.__dict__.get("_tracked_env_vars")
    if tracked is None:
        tracked = set()
        context._tracked_env_vars = tracked
    if name in tracked:
        return
    if not hasattr(context, "_unset_env_vars"):
        context._unset_env_vars = []
    context._unset_env_vars.append((name, os.environ.get(name)))
    tracked.add(name)


@given("a Kanbus project with an invalid configuration containing unknown fields")
def given_invalid_config_unknown_fields(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["unknown_field"] = "value"
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )
    if getattr(context, "original_discover_kanbus_projects", None) is None:
        import kanbus.project as project

        context.original_discover_kanbus_projects = project.discover_kanbus_projects

        def fake_discover(_root: Path) -> list[Path]:
            return []

        project.discover_kanbus_projects = fake_discover


@given(
    "a Kanbus repository with a .kanbus.yml file containing the default configuration"
)
def given_repo_with_default_configuration(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(copy.deepcopy(DEFAULT_CONFIGURATION), sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus repository with an empty .kanbus.yml file")
def given_repo_with_empty_configuration(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    (repository / ".kanbus.yml").write_text("", encoding="utf-8")


@given("a Kanbus repository with a .kanbus.yml file containing null")
def given_repo_with_null_configuration(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    (repository / ".kanbus.yml").write_text("null\n", encoding="utf-8")


@given(
    "a Kanbus repository with a .kanbus.yml file containing unknown configuration fields"
)
def given_repo_with_unknown_fields(context: object) -> None:
    given_invalid_config_unknown_fields(context)


@given("a Kanbus repository with a .kanbus.yml file containing an empty hierarchy")
def given_repo_with_empty_hierarchy(context: object) -> None:
    given_invalid_config_empty_hierarchy(context)


@given("the Kanbus configuration file contains malformed YAML")
def given_configuration_file_contains_malformed_yaml(context: object) -> None:
    repository = Path(context.working_directory)
    (repository / ".kanbus.yml").write_text(
        "project_key: [unclosed\n", encoding="utf-8"
    )


@given("a Kanbus repository with a .kanbus.yml file that is not a mapping")
def given_repo_with_non_mapping_config(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    (repository / ".kanbus.yml").write_text("- not-a-map\n", encoding="utf-8")


@given(
    "a Kanbus repository with a .kanbus.yml file containing an empty project directory"
)
def given_repo_with_empty_project_directory(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["project_directory"] = ""
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus repository with a .kanbus.yml file containing duplicate types")
def given_repo_with_duplicate_types(context: object) -> None:
    given_invalid_config_duplicate_types(context)


@given("a Kanbus repository with a .kanbus.yml file missing the default workflow")
def given_repo_missing_default_workflow(context: object) -> None:
    given_invalid_config_missing_default_workflow(context)


@given("a Kanbus repository with a .kanbus.yml file missing the default priority")
def given_repo_missing_default_priority(context: object) -> None:
    given_invalid_config_missing_default_priority(context)


@given("a Kanbus repository with a .kanbus.yml file containing wrong field types")
def given_repo_with_wrong_field_types(context: object) -> None:
    given_invalid_config_wrong_field_types(context)


@given("a Kanbus repository with an unreadable .kanbus.yml file")
def given_repo_with_unreadable_config(context: object) -> None:
    given_project_with_unreadable_configuration_file(context)


@given("a Kanbus project with a configuration file")
def given_project_with_configuration_file(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(copy.deepcopy(DEFAULT_CONFIGURATION), sort_keys=False),
        encoding="utf-8",
    )


@given('the Kanbus configuration sets default assignee "{assignee}"')
def given_kanbus_configuration_default_assignee(context: object, assignee: str) -> None:
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    payload = yaml.safe_load(config_path.read_text(encoding="utf-8"))
    if payload is None:
        payload = {}
    payload["assignee"] = assignee
    config_path.write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given('a Kanbus override file sets default assignee "{assignee}"')
def given_override_default_assignee(context: object, assignee: str) -> None:
    repository = Path(context.working_directory)
    override_path = repository / ".kanbus.override.yml"
    override_path.write_text(
        yaml.safe_dump({"assignee": assignee}, sort_keys=False),
        encoding="utf-8",
    )


@given('a Kanbus override file sets time zone "{time_zone}"')
def given_override_time_zone(context: object, time_zone: str) -> None:
    repository = Path(context.working_directory)
    override_path = repository / ".kanbus.override.yml"
    override_path.write_text(
        yaml.safe_dump({"time_zone": time_zone}, sort_keys=False),
        encoding="utf-8",
    )


@given('the Kanbus configuration has a virtual project "{label}" at path "{path}"')
def given_configuration_virtual_project(context: object, label: str, path: str) -> None:
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    payload = yaml.safe_load(config_path.read_text(encoding="utf-8")) or {}
    virtual_projects = payload.get("virtual_projects") or {}
    virtual_projects[label] = {"path": path}
    payload["virtual_projects"] = virtual_projects
    config_path.write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given('a Kanbus override file adds a virtual project "{label}" at path "{path}"')
def given_override_virtual_project(context: object, label: str, path: str) -> None:
    repository = Path(context.working_directory)
    override_path = repository / ".kanbus.override.yml"
    payload = {}
    if override_path.exists():
        payload = yaml.safe_load(override_path.read_text(encoding="utf-8")) or {}
    virtual_projects = payload.get("virtual_projects") or {}
    virtual_projects[label] = {"path": path}
    payload["virtual_projects"] = virtual_projects
    override_path.write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus override file that is not a mapping")
def given_override_not_mapping(context: object) -> None:
    repository = Path(context.working_directory)
    override_path = repository / ".kanbus.override.yml"
    override_path.write_text("- item\n", encoding="utf-8")


@given("a Kanbus override file containing invalid YAML")
def given_override_invalid_yaml(context: object) -> None:
    repository = Path(context.working_directory)
    override_path = repository / ".kanbus.override.yml"
    override_path.write_text("invalid: [", encoding="utf-8")


@given("an empty .kanbus.override.yml file")
def given_empty_override_file(context: object) -> None:
    repository = Path(context.working_directory)
    override_path = repository / ".kanbus.override.yml"
    override_path.write_text("", encoding="utf-8")


@given("an unreadable .kanbus.override.yml file")
def given_unreadable_override_file(context: object) -> None:
    repository = Path(context.working_directory)
    override_path = repository / ".kanbus.override.yml"
    override_path.write_text("assignee: blocked@example.com\n", encoding="utf-8")
    original_mode = override_path.stat().st_mode
    override_path.chmod(0)
    context.unreadable_path = override_path
    context.unreadable_mode = original_mode


@given(
    'a Kanbus repository with a .kanbus.yml file pointing to "tracking" as the project directory'
)
def given_project_with_custom_project_directory(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["project_directory"] = "tracking"
    (repository / "tracking" / "issues").mkdir(parents=True, exist_ok=True)
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given(
    "a Kanbus repository with a .kanbus.yml file pointing to an absolute project directory"
)
def given_project_with_absolute_project_directory(context: object) -> None:
    initialize_default_project(context)
    abs_project = Path(context.temp_dir) / "abs-project"
    (abs_project / "issues").mkdir(parents=True, exist_ok=True)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["project_directory"] = str(abs_project)
    repository = Path(context.working_directory)
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )
    context.expected_project_directory = str(abs_project)


@given("a Kanbus repository without a .kanbus.yml file")
def given_project_without_configuration_file(context: object) -> None:
    repository = Path(context.temp_dir) / "missing-config"
    repository.mkdir(parents=True, exist_ok=True)
    ensure_git_repository(repository)
    context.working_directory = repository


@given("a Kanbus project with a minimal configuration file")
def given_project_with_minimal_configuration(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = {"project_key": "tsk"}
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus project with an unreadable configuration file")
def given_project_with_unreadable_configuration_file(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    config_path.write_text(
        yaml.safe_dump(copy.deepcopy(DEFAULT_CONFIGURATION), sort_keys=False),
        encoding="utf-8",
    )
    config_path.chmod(0)


@given('a Kanbus project with a file "kanbus.yml" containing:')
def given_project_with_kanbus_yml_containing(context: object) -> None:
    """Create kanbus.yml merging default config with the given YAML (context.text)."""
    if not getattr(context, "working_directory", None):
        initialize_default_project(context)
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    config_path.parent.mkdir(parents=True, exist_ok=True)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["project_key"] = "KAN"
    payload["hierarchy"] = ["initiative", "epic", "issue", "subtask"]
    payload["types"] = []
    custom = yaml.safe_load(context.text) if context.text else {}
    if custom:
        payload.update(custom)
    config_path.write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given('the environment variable "{name}" is not set')
def given_env_var_not_set(context: object, name: str) -> None:
    if not hasattr(context, "environment_overrides"):
        context.environment_overrides = {}
    context.environment_overrides.pop(name, None)
    _track_env_restore(context, name)
    os.environ.pop(name, None)


@given('the environment variable "{name}" is set to "{value}"')
def given_env_var_set(context: object, name: str, value: str) -> None:
    if not hasattr(context, "environment_overrides"):
        context.environment_overrides = {}
    context.environment_overrides[name] = value
    _track_env_restore(context, name)
    os.environ[name] = value


@given("the environment variable {name} is not set")
def given_env_var_not_set_unquoted(context: object, name: str) -> None:
    given_env_var_not_set(context, name)


@given('the environment variable {name} is set to "{value}"')
def given_env_var_set_unquoted(context: object, name: str, value: str) -> None:
    given_env_var_set(context, name, value)


@given("a Kanbus project with an invalid configuration containing empty hierarchy")
def given_invalid_config_empty_hierarchy(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["hierarchy"] = []
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus project with an invalid configuration containing duplicate types")
def given_invalid_config_duplicate_types(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["types"] = ["bug", "task"]
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus project with an invalid configuration missing the default workflow")
def given_invalid_config_missing_default_workflow(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["workflows"] = {"epic": {"open": ["in_progress"]}}
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus project with an invalid configuration missing the default priority")
def given_invalid_config_missing_default_priority(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["default_priority"] = 99
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given(
    "a Kanbus project with an invalid configuration containing unknown initial status"
)
def given_invalid_config_unknown_initial_status(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["initial_status"] = "ghost"
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus repository with a .kanbus.yml file containing empty statuses")
def given_invalid_config_empty_statuses(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["statuses"] = []
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus repository with a .kanbus.yml file containing duplicate status names")
def given_invalid_config_duplicate_statuses(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["statuses"] = [
        {
            "key": "open",
            "name": "Open",
            "category": "To do",
            "semantic_category": "todo",
            "collapsed": False,
        },
        {
            "key": "open_duplicate",
            "name": "Open",
            "category": "To do",
            "semantic_category": "todo",
            "collapsed": False,
        },
    ]
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given(
    "a Kanbus repository with a .kanbus.yml file containing workflow statuses not in the status list"
)
def given_invalid_config_workflow_statuses(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["statuses"] = [
        {
            "key": "open",
            "name": "Open",
            "category": "To do",
            "semantic_category": "todo",
            "collapsed": False,
        }
    ]
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given(
    "a Kanbus repository with a .kanbus.yml file containing valid sort_order presets"
)
def given_valid_sort_order_presets(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["sort_order"] = {
        "open": "priority-first",
        "categories": {
            "To do": "fifo",
        },
    }
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given(
    "a Kanbus repository with a .kanbus.yml file containing an invalid sort_order preset"
)
def given_invalid_sort_order_preset(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["sort_order"] = {
        "open": "newest-first",
    }
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given(
    "a Kanbus repository with a .kanbus.yml file containing an invalid sort_order raw rule"
)
def given_invalid_sort_order_raw_rule(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["sort_order"] = {
        "open": [
            {"field": "rank", "direction": "up"},
        ]
    }
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given(
    "a Kanbus repository with a .kanbus.yml file containing a bright white status color"
)
def given_repo_with_bright_white_status_color(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    for status in payload.get("statuses", []):
        if status.get("name") == "open":
            status["color"] = "bright_white"
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus repository with a .kanbus.yml file containing an invalid status color")
def given_repo_with_invalid_status_color(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    for status in payload.get("statuses", []):
        if status.get("name") == "open":
            status["color"] = "invalid-color"
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("a Kanbus project with an invalid configuration containing wrong field types")
def given_invalid_config_wrong_field_types(context: object) -> None:
    initialize_default_project(context)
    repository = Path(context.working_directory)
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    payload["priorities"] = "high"
    (repository / ".kanbus.yml").write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@when("I load the configuration")
@when("the configuration is loaded")
def when_configuration_loaded(context: object) -> None:
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    try:
        context.configuration = load_project_configuration(config_path)
        context.result = SimpleNamespace(exit_code=0, stdout="", stderr="")
    except ConfigurationError as error:
        context.configuration = None
        context.result = SimpleNamespace(exit_code=1, stdout="", stderr=str(error))


@given('a ".env" file that sets {name} to "{value}"')
def given_dotenv_file_sets_variable(context: object, name: str, value: str) -> None:
    repository = Path(context.working_directory)
    (repository / ".env").write_text(f"{name}={value}\n", encoding="utf-8")


@when("I load the configuration with the repository environment")
def when_load_configuration_with_repository_environment(context: object) -> None:
    load_repository_environment(Path(context.working_directory))
    when_configuration_loaded(context)


@given('the Kanbus configuration has name "{name}"')
def given_kanbus_configuration_has_name(context: object, name: str) -> None:
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    payload = yaml.safe_load(config_path.read_text(encoding="utf-8")) or {}
    payload["name"] = name
    config_path.write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("the Kanbus configuration disables events")
def given_kanbus_configuration_disables_events(context: object) -> None:
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    payload = yaml.safe_load(config_path.read_text(encoding="utf-8")) or {}
    payload["events"] = False
    config_path.write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@given("the Kanbus configuration has no project_id")
def given_kanbus_configuration_has_no_project_id(context: object) -> None:
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    payload = yaml.safe_load(config_path.read_text(encoding="utf-8")) or {}
    payload.pop("project_id", None)
    config_path.write_text(
        yaml.safe_dump(payload, sort_keys=False),
        encoding="utf-8",
    )


@then("events should be enabled")
def then_events_should_be_enabled(context: object) -> None:
    assert context.configuration.events is True


@then("events should be disabled")
def then_events_should_be_disabled(context: object) -> None:
    assert context.configuration.events is False


@then('the project name should be "{expected}"')
def then_project_name_should_be(context: object, expected: str) -> None:
    configuration = getattr(context, "configuration", None)
    if configuration is None:
        raise AssertionError("No configuration loaded")
    assert (
        configuration.name == expected
    ), f"Expected project name '{expected}', got '{configuration.name}'"


@then('the hierarchy should be "initiative, epic, task, sub-task"')
def then_hierarchy_should_match(context: object) -> None:
    hierarchy = ", ".join(context.configuration.hierarchy)
    assert hierarchy == "initiative, epic, task, sub-task"


@then('the non-hierarchical types should be "bug, story, chore"')
def then_types_should_match(context: object) -> None:
    types_text = ", ".join(context.configuration.types)
    assert types_text == "bug, story, chore"


@then('the initial status should be "open"')
def then_initial_status_should_match(context: object) -> None:
    assert context.configuration.initial_status == "open"


@then("the default priority should be 2")
def then_default_priority_should_match(context: object) -> None:
    assert context.configuration.default_priority == 2


@then('the project directory should be "{value}"')
def then_project_directory_should_match(context: object, value: str) -> None:
    assert context.configuration.project_directory == value


@then('the hierarchy should include "{value}"')
def then_hierarchy_should_include(context: object, value: str) -> None:
    assert value in context.configuration.hierarchy


@then("the project directory should match the configured absolute path")
def then_project_directory_should_match_absolute(context: object) -> None:
    expected = getattr(context, "expected_project_directory", None)
    assert expected is not None
    assert context.configuration.project_directory == expected


@then("beads compatibility should be false")
def then_beads_compatibility_should_be_false(context: object) -> None:
    assert context.configuration.beads_compatibility is False


@then('the default assignee should be "{assignee}"')
def then_default_assignee_should_match(context: object, assignee: str) -> None:
    assert context.configuration.assignee == assignee


@then('the time zone should be "{time_zone}"')
def then_time_zone_should_match(context: object, time_zone: str) -> None:
    assert context.configuration.time_zone == time_zone


@then('the realtime transport should be "{transport}"')
def then_realtime_transport_should_match(context: object, transport: str) -> None:
    assert context.configuration.realtime.transport == transport


@then('the realtime broker should be "{broker}"')
def then_realtime_broker_should_match(context: object, broker: str) -> None:
    assert context.configuration.realtime.broker == broker


@then("the realtime autostart should be false")
def then_realtime_autostart_false(context: object) -> None:
    assert context.configuration.realtime.autostart is False


@then("the overlay enabled should be false")
def then_overlay_enabled_false(context: object) -> None:
    assert context.configuration.overlay.enabled is False


@then("the overlay ttl should be 120")
def then_overlay_ttl_should_be_120(context: object) -> None:
    assert context.configuration.overlay.ttl_s == 120


@then('the configuration should have virtual project "{label}"')
def then_configuration_has_virtual_project(context: object, label: str) -> None:
    assert label in context.configuration.virtual_projects


@then('the sort_order for status "{status}" should be preset "{preset}"')
def then_sort_order_status_preset(context: object, status: str, preset: str) -> None:
    assert context.configuration.sort_order.get(status) == preset


@then('the sort_order for category "{category}" should be preset "{preset}"')
def then_sort_order_category_preset(
    context: object,
    category: str,
    preset: str,
) -> None:
    categories = context.configuration.sort_order.get("categories") or {}
    assert categories.get(category) == preset


# Configuration standardization steps


def given_kanbus_project_key_not_set(context: object) -> None:
    """Ensure KANBUS_PROJECT_KEY environment variable is not set."""
    import os

    if "KANBUS_PROJECT_KEY" in os.environ:
        del os.environ["KANBUS_PROJECT_KEY"]


@when('I update issue "{identifier}" to status "{status}"')
def when_update_issue_to_status(context: object, identifier: str, status: str) -> None:
    """Update issue to a new status."""
    from features.steps.shared import run_cli

    try:
        run_cli(context, f"kanbus update {identifier} --status {status}")
    except Exception as error:
        # Capture error for validation
        context.result = SimpleNamespace(exit_code=1, stdout="", stderr=str(error))


@then('the project key should be "{expected}"')
def then_project_key_matches(context: object, expected: str) -> None:
    """Verify project key matches expected value."""
    if not getattr(context, "configuration", None):
        raise AssertionError("No configuration loaded")
    actual = context.configuration.project_key

    assert actual == expected, f"Expected project key '{expected}', got '{actual}'"


@given('the Kanbus configuration uses AI provider "{provider}" with model "{model}"')
def given_kanbus_configuration_uses_ai_provider(
    context: object, provider: str, model: str
) -> None:
    """Configure AI provider settings in .kanbus.yml.

    :param context: Behave context object.
    :type context: object
    :param provider: AI provider identifier.
    :type provider: str
    :param model: Model identifier.
    :type model: str
    """
    repository = Path(context.working_directory)
    config_path = repository / ".kanbus.yml"
    payload = copy.deepcopy(DEFAULT_CONFIGURATION)
    if config_path.exists():
        loaded = yaml.safe_load(config_path.read_text(encoding="utf-8"))
        if isinstance(loaded, dict):
            payload.update(loaded)
    payload["ai"] = {"provider": provider, "model": model}
    config_path.write_text(yaml.safe_dump(payload, sort_keys=False), encoding="utf-8")


@then('the AI provider should be "{expected}"')
def then_ai_provider_matches(context: object, expected: str) -> None:
    """Verify AI provider matches expected value."""
    configuration = getattr(context, "configuration", None)
    if configuration is None:
        raise AssertionError("No configuration loaded")
    if configuration.ai is None:
        raise AssertionError("No AI configuration in .kanbus.yml")
    assert (
        configuration.ai.provider == expected
    ), f"Expected AI provider '{expected}', got '{configuration.ai.provider}'"


@then('the AI model should be "{expected}"')
def then_ai_model_matches(context: object, expected: str) -> None:
    """Verify AI model matches expected value."""
    configuration = getattr(context, "configuration", None)
    if configuration is None:
        raise AssertionError("No configuration loaded")
    if configuration.ai is None:
        raise AssertionError("No AI configuration in .kanbus.yml")
    assert (
        configuration.ai.model == expected
    ), f"Expected AI model '{expected}', got '{configuration.ai.model}'"


@given("litellm is not installed")
def given_litellm_is_not_installed(context: object) -> None:
    """Simulate a uv tool install environment without litellm."""
    context.original_litellm_module = sys.modules.get("litellm")
    sys.modules["litellm"] = None
