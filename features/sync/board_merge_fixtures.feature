Feature: Field-level merge of one issue
  As a Kanbus user
  I want concurrent edits to one issue merged by documented rules
  So that both implementations produce identical issue files

  Scenario Outline: The fixture merges to the expected bytes in either order
    When I merge the board fixture "<case>"
    Then the merged issue should match the fixture expectation
    And the merge conflicts should match the fixture expectation

    Examples:
      | case                            |
      | status_vs_comment               |
      | title_event_time_wins           |
      | title_updated_at_decides        |
      | title_canonical_tie             |
      | labels_set_merge                |
      | comments_both_added             |
      | comment_deleted_stays_deleted   |
      | dependencies_set_merge          |
      | closed_at_follows_status        |
      | right_now_newer_pair            |
      | unknown_fields_and_custom       |
      | unchanged_one_side              |
