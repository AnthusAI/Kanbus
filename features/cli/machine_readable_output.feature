Feature: Machine-readable command output
  As an agent driving Kanbus from a script
  I want commands to print JSON on request
  So that I do not have to parse human-formatted text

  Background:
    Given a Kanbus project with default configuration

  Scenario: Create prints the new issue as JSON
    When I run "kanbus create Machine readable task --type task --json"
    Then the command should succeed
    And stdout should contain "\"title\": \"Machine readable task\""
    And stdout should contain "\"status\": \"open\""

  Scenario: List prints a JSON array
    Given an issue "kanbus-json01" of type "task" with status "open"
    When I run "kanbus list --json"
    Then the command should succeed
    And stdout should contain "\"id\": \"kanbus-json01\""

  Scenario: Update prints the updated issue as JSON
    Given an issue "kanbus-json02" of type "task" with status "open"
    When I run "kanbus update kanbus-json02 --status in_progress --json"
    Then the command should succeed
    And stdout should contain "\"status\": \"in_progress\""

  Scenario: Close prints the closed issue as JSON
    Given an issue "kanbus-json03" of type "task" with status "open"
    When I run "kanbus close kanbus-json03 --json"
    Then the command should succeed
    And stdout should contain "\"status\": \"closed\""

  Scenario: Comment prints the new comment as JSON
    Given an issue "kanbus-json04" of type "task" with status "open"
    When I run "kanbus comment kanbus-json04 Machine comment --json"
    Then the command should succeed
    And stdout should contain "\"text\": \"Machine comment\""

  Scenario: Validate reports a valid project as JSON
    When I run "kanbus validate --json"
    Then the command should succeed
    And stdout should contain "\"valid\": true"

  Scenario: A failing command with --json reports the error as a JSON object on stderr
    When I run "kanbus update kanbus-missing --status open --json"
    Then the command should fail with exit code 1
    And stderr should contain "{\"error\":\""
