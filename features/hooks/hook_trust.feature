Feature: Hooks run only in repositories the machine owner has approved
  As someone who clones repositories I did not write
  I want hooks defined in a repository to stay inert until I approve them
  So that cloning and using a repository never executes code I have not reviewed

  Background:
    Given a Kanbus project with default configuration
    And a lifecycle hook recorder script at "test-hooks/record-hook.sh"

  Scenario: Hooks defined in an unapproved repository are skipped with a notice
    Given the Kanbus hooks configuration is not yet approved:
      """
      enabled: true
      default_timeout_ms: 5000
      after:
        issue.create:
          - id: after-create
            command: ["./test-hooks/record-hook.sh", "after-create"]
            env:
              HOOK_LOG_PATH: "./hook.log"
      """
    When I run "kanbus create \"Untrusted hook task\" --type task"
    Then the command should succeed
    And hook log "hook.log" should not contain "after-create"
    And stderr should contain "not trusted on this machine"
    And stderr should contain "kbs hooks trust"

  Scenario: Approving the hooks lets them run
    Given the Kanbus hooks configuration is not yet approved:
      """
      enabled: true
      default_timeout_ms: 5000
      after:
        issue.create:
          - id: after-create
            command: ["./test-hooks/record-hook.sh", "after-create"]
            env:
              HOOK_LOG_PATH: "./hook.log"
      """
    When I run "kanbus hooks trust"
    Then the command should succeed
    When I run "kanbus create \"Trusted hook task\" --type task"
    Then the command should succeed
    And hook log "hook.log" should contain "after-create"

  Scenario: Changing an approved hook requires approval again
    Given the Kanbus hooks configuration is:
      """
      enabled: true
      default_timeout_ms: 5000
      after:
        issue.create:
          - id: after-create
            command: ["./test-hooks/record-hook.sh", "after-create"]
            env:
              HOOK_LOG_PATH: "./hook.log"
      """
    And the Kanbus hooks configuration is not yet approved:
      """
      enabled: true
      default_timeout_ms: 5000
      after:
        issue.create:
          - id: after-create
            command: ["./test-hooks/record-hook.sh", "after-create-edited"]
            env:
              HOOK_LOG_PATH: "./hook.log"
      """
    When I run "kanbus create \"Edited hook task\" --type task"
    Then the command should succeed
    And hook log "hook.log" should not contain "after-create-edited"
    And stderr should contain "not trusted on this machine"

  Scenario: Withdrawing approval stops the hooks again
    Given the Kanbus hooks configuration is:
      """
      enabled: true
      default_timeout_ms: 5000
      after:
        issue.create:
          - id: after-create
            command: ["./test-hooks/record-hook.sh", "after-create"]
            env:
              HOOK_LOG_PATH: "./hook.log"
      """
    When I run "kanbus hooks untrust"
    Then the command should succeed
    When I run "kanbus create \"Withdrawn hook task\" --type task"
    Then the command should succeed
    And hook log "hook.log" should not contain "after-create"
