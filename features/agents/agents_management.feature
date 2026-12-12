Feature: Manage AGENTS.md Kanbus instructions
  As a Kanbus user
  I want a command that ensures AGENTS.md contains Kanbus guidance
  So that task management requirements are enforced consistently

  Scenario: Create AGENTS.md when missing
    Given a Kanbus repository without AGENTS.md
    When I run "kanbus setup agents"
    Then AGENTS.md should exist
    And AGENTS.md should contain the Kanbus section
    And CONTRIBUTING_AGENT.md should exist
    And CONTRIBUTING_AGENT.md should contain "This is The Way."
    And CONTRIBUTING_AGENT.md should contain "As a <role>, I want <capability>, so that <benefit>."
    And CONTRIBUTING_AGENT.md should contain "Agent provenance metadata"
    And CONTRIBUTING_AGENT.md should contain "Title Case"
    And CONTRIBUTING_AGENT.md should contain "--no-agent-provenance"
    And CONTRIBUTING_AGENT.md should contain "Complete provenance is platform + model + name"
    And CONTRIBUTING_AGENT.md should contain "KANBUS_AGENT_PLATFORM"
    And CONTRIBUTING_AGENT.md should contain "## Git commits and pull requests"
    And CONTRIBUTING_AGENT.md should contain "live in this repository's **AGENTS.md**"

  Scenario: Insert Kanbus section after H1 when missing
    Given a Kanbus repository with AGENTS.md without a Kanbus section
    When I run "kanbus setup agents"
    Then AGENTS.md should contain the Kanbus section
    And the Kanbus section should appear after the H1 heading
    And CONTRIBUTING_AGENT.md should exist

  Scenario: Prompt and decline overwrite
    Given a Kanbus repository with AGENTS.md containing a Kanbus section
    When I run "kanbus setup agents" and respond "n"
    Then AGENTS.md should be unchanged
    And CONTRIBUTING_AGENT.md should exist

  Scenario: Prompt and accept overwrite
    Given a Kanbus repository with AGENTS.md containing a Kanbus section
    When I run "kanbus setup agents" and respond "y"
    Then AGENTS.md should contain the Kanbus section
    And CONTRIBUTING_AGENT.md should exist

  Scenario: Non-interactive overwrite requires force
    Given a Kanbus repository with AGENTS.md containing a Kanbus section
    When I run "kanbus setup agents" non-interactively
    Then the command should fail
    And stderr should contain "Kanbus section already exists in AGENTS.md. Re-run with --force to overwrite."

  Scenario: Non-interactive mode ignores a piped confirmation
    Given a Kanbus repository with AGENTS.md containing a Kanbus section
    When I run "kanbus setup agents" with stdin "y\n" in non-interactive mode
    Then the command should fail
    And stderr should contain "Kanbus section already exists in AGENTS.md. Re-run with --force to overwrite."

  Scenario: Piped stdin without forced interactivity refuses to prompt
    Given a Kanbus repository with AGENTS.md containing a Kanbus section
    When I run "kanbus setup agents" with stdin "y\n" without forced interactivity
    Then the command should fail
    And stderr should contain "Kanbus section already exists in AGENTS.md. Re-run with --force to overwrite."

  Scenario: Forced interactivity accepts a piped confirmation
    Given a Kanbus repository with AGENTS.md containing a Kanbus section
    When I run "kanbus setup agents" with stdin "y\n" with forced interactivity
    Then AGENTS.md should contain the Kanbus section
    And CONTRIBUTING_AGENT.md should exist

  Scenario: Force overwrite without prompt
    Given a Kanbus repository with AGENTS.md containing a Kanbus section
    When I run "kanbus setup agents --force"
    Then AGENTS.md should contain the Kanbus section
    And CONTRIBUTING_AGENT.md should exist

  Scenario: Force on an up-to-date repository leaves AGENTS.md unchanged
    Given a Kanbus repository with an up-to-date AGENTS.md containing project-owned sections
    When I run "kanbus setup agents --force"
    Then AGENTS.md should match the up-to-date fixture
    And CONTRIBUTING_AGENT.md should exist
