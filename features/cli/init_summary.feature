Feature: Init explains what it created
  A person trying Kanbus for the first time learns what appeared in their
  repository and what to do next, before being asked about anything else.

  Scenario: Init lists each thing it created and the next step
    Given an empty git repository
    When I run "kanbus init"
    Then the command should succeed
    And stdout should contain "Initialized Kanbus in this repository."
    And stdout should contain "project/"
    And stdout should contain "your board: issues, their history and a wiki"
    And stdout should contain ".claude/, .vscode/, .cursorignore"
    And stdout should contain "keep AI assistants and editors out of the raw board files"
    And stdout should contain "CONTRIBUTING_AGENT.template.md"
    And stdout should contain "Next: create your first issue"
