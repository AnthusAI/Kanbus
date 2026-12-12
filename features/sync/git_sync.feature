Feature: Share a board between clones with kbs sync
  As a team sharing one Kanbus board through a git repository
  I want one command that merges board changes from other clones
  So that nobody loses edits and nobody hand-merges issue JSON

  Background:
    Given a shared board remote with clones "alpha" and "beta"
    And I switch to clone "alpha"
    And an issue "kanbus-aaa" exists with title "Shared issue"
    And I run "kanbus commit"
    And I run "kanbus sync"
    And I switch to clone "beta"
    And I run "kanbus sync"

  Scenario: A comment added in another clone appears after sync
    Given I switch to clone "alpha"
    And I run "kanbus comment kanbus-aaa \"Note from alpha\" --no-agent-provenance"
    And I run "kanbus sync"
    When I switch to clone "beta"
    And I run "kanbus sync"
    And I run "kanbus show kanbus-aaa"
    Then the command should succeed
    And stdout should contain "Note from alpha"

  Scenario: Concurrent edits to one issue merge field by field
    Given I switch to clone "alpha"
    And I run "kanbus update kanbus-aaa --status in_progress"
    And I run "kanbus sync"
    And I switch to clone "beta"
    And I run "kanbus comment kanbus-aaa \"Note from beta\" --no-agent-provenance"
    When I run "kanbus sync"
    Then the command should succeed
    When I run "kanbus show kanbus-aaa"
    Then stdout should contain "Note from beta"
    And stdout should contain "in_progress"
    When I switch to clone "alpha"
    And I run "kanbus sync"
    And I run "kanbus show kanbus-aaa"
    Then stdout should contain "Note from beta"
    And stdout should contain "in_progress"

  Scenario: Syncing twice changes nothing the second time
    Given I switch to clone "alpha"
    And I run "kanbus comment kanbus-aaa \"Note from alpha\" --no-agent-provenance"
    And I run "kanbus sync"
    When I run "kanbus sync"
    Then the command should succeed
    And stdout should contain "Already up to date"

  Scenario: An uncommitted board change does not stop sync
    Given I switch to clone "alpha"
    And I run "kanbus comment kanbus-aaa \"Note from alpha\" --no-agent-provenance"
    And I run "kanbus sync"
    And I switch to clone "beta"
    And I run "kanbus update kanbus-aaa --title \"Renamed in beta\""
    When I run "kanbus sync"
    Then the command should succeed
    When I run "kanbus show kanbus-aaa"
    Then stdout should contain "Renamed in beta"
    And stdout should contain "Note from alpha"

  Scenario: A dry run reports what would merge and changes nothing
    Given I switch to clone "alpha"
    And I run "kanbus comment kanbus-aaa \"Note from alpha\" --no-agent-provenance"
    And I run "kanbus sync"
    When I switch to clone "beta"
    And I run "kanbus sync --dry-run"
    Then the command should succeed
    And stdout should contain "Would merge"
    When I run "kanbus show kanbus-aaa"
    Then stdout should not contain "Note from alpha"

  Scenario: Sync refuses to run over uncommitted changes to other files
    Given I switch to clone "beta"
    And the tracked file "README.md" has uncommitted changes
    When I run "kanbus sync"
    Then the command should fail with exit code 1
    And stderr should contain "README.md"

  Scenario: Resolve repairs a conflicted issue left by a plain git merge
    Given I switch to clone "alpha"
    And I run "kanbus update kanbus-aaa --status in_progress"
    And I run "kanbus sync"
    And I switch to clone "beta"
    And I run "kanbus comment kanbus-aaa \"Note from beta\" --no-agent-provenance"
    And I run "kanbus commit"
    And I run git "pull --no-rebase --no-edit"
    Then the command should fail with exit code 1
    When I run "kanbus resolve"
    Then the command should succeed
    And stdout should contain "Resolved 1 issue"
    When I run git "commit --no-edit"
    And I run "kanbus show kanbus-aaa"
    Then stdout should contain "Note from beta"
    And stdout should contain "in_progress"
