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

  Scenario: Both clones changing the same field is reported and settled
    Given I switch to clone "alpha"
    And I run "kanbus update kanbus-aaa --title \"Title from alpha\""
    And I run "kanbus sync"
    And I switch to clone "beta"
    And I run "kanbus update kanbus-aaa --title \"Title from beta\""
    When I run "kanbus sync"
    Then the command should succeed
    And stdout should contain "Both sides changed title"

  Scenario: Sync can merge without pushing
    Given I switch to clone "alpha"
    And I run "kanbus comment kanbus-aaa \"Note from alpha\" --no-agent-provenance"
    And I run "kanbus sync"
    And I switch to clone "beta"
    And I run "kanbus comment kanbus-aaa \"Note from beta\" --no-agent-provenance"
    When I run "kanbus sync --no-push"
    Then the command should succeed
    And stdout should contain "Merged 1 commit"
    And stdout should not contain "Pushed"
    When I run "kanbus sync --dry-run"
    Then stdout should contain "Would push"

  Scenario: A branch that only takes pull requests keeps the local merge
    Given the remote refuses direct pushes as a protected branch
    And I switch to clone "alpha"
    And I run "kanbus comment kanbus-aaa \"Note from alpha\" --no-agent-provenance"
    When I run "kanbus sync"
    Then the command should succeed
    And stdout should contain "open a pull request"

  Scenario: Sync with no upstream has nothing to do
    Given a Kanbus project with default configuration
    When I run "kanbus sync"
    Then the command should succeed
    And stdout should contain "No upstream is configured"

  Scenario: Resolve with nothing conflicted does nothing
    Given I switch to clone "alpha"
    When I run "kanbus resolve"
    Then the command should succeed
    And stdout should contain "No conflicted issue files"

  Scenario: Sync stops cleanly on a conflict outside the board
    Given I switch to clone "alpha"
    And the file "README.md" contains "alpha edit"
    And I run git "commit -am readme-from-alpha"
    And I run git "push"
    And I switch to clone "beta"
    And the file "README.md" contains "beta edit"
    And I run git "commit -am readme-from-beta"
    When I run "kanbus sync"
    Then the command should fail with exit code 1
    And stderr should contain "conflicts outside the board"

  Scenario: Resolve leaves conflicts outside the board for you
    Given I switch to clone "alpha"
    And the file "README.md" contains "alpha edit"
    And I run git "commit -am readme-from-alpha"
    And I run git "push"
    And I switch to clone "beta"
    And the file "README.md" contains "beta edit"
    And I run git "commit -am readme-from-beta"
    And I run git "pull --no-rebase --no-edit"
    When I run "kanbus resolve"
    Then the command should succeed
    And stdout should contain "Left for you to resolve: README.md"
    When I run "kanbus sync"
    Then the command should fail with exit code 1
    And stderr should contain "A merge is in progress"

  Scenario: The optional merge driver can be configured per clone
    Given I switch to clone "alpha"
    When I run "kanbus resolve --configure-driver"
    Then the command should succeed
    And stdout should contain "Configured the Kanbus merge driver"
    When I run "kanbus resolve --configure-driver"
    Then the command should succeed

  Scenario: Sync gives up when the remote keeps rejecting pushes as out of date
    Given the remote rejects every push as out of date
    And I switch to clone "alpha"
    And I run "kanbus comment kanbus-aaa \"Note from alpha\" --no-agent-provenance"
    When I run "kanbus sync"
    Then the command should fail with exit code 1
    And stderr should contain "The remote kept changing during sync"
