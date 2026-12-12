Feature: Concurrent writers to one issue
  As an agent running next to other agents
  I want simultaneous writes to the same issue to all succeed
  So that nobody has to retry a command by hand

  Scenario: Concurrent comments on one issue are all saved
    Given a Kanbus project with default configuration
    And an issue "kanbus-race01" of type "task" with status "open"
    When 3 comments are added to "kanbus-race01" at the same time
    Then every concurrent command should have succeeded
    And issue "kanbus-race01" should have 3 comments

  Scenario: Listed identifiers stay unambiguous when two issues share a short prefix
    Given a Kanbus project with default configuration
    And an issue "kanbus-abcdef1" of type "task" with status "open"
    And an issue "kanbus-abcdef2" of type "task" with status "open"
    When I run "kanbus list"
    Then the command should succeed
    And stdout should contain "abcdef1"
    And stdout should contain "abcdef2"
    When I run "kanbus show abcdef2"
    Then the command should succeed
