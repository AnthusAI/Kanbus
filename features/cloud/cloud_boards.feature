Feature: Cloud boards and members
  As an owner of a cloud board
  I want to create boards and manage their members from the command line
  So that my team can use the board without anyone needing cloud credentials

  Background:
    Given a cloud deployment at "https://boards.example.com" that publishes its sign-in values
    And the member is signed in to the deployment

  Scenario: Create a board
    When the member creates the board "acme/crm" with key "crm"
    Then the deployment should have received "PUT /acme/crm/api/config" with a bearer access token
    And that request should carry an operation id
    And that request should configure the project key "crm"
    And the cloud output should be "Created board acme/crm with key crm."

  Scenario: A board needs a tenant and a project
    When the member creates the board "acme" with key "crm"
    Then the cloud command should fail with "A board is named <tenant>/<project>, for example acme/crm."

  Scenario: List the members of a board
    Given the board "acme/crm" has the member "ann@example.test" with handle "ann" and role "member"
    When the member lists the members of "acme/crm"
    Then the deployment should have received "GET /acme/crm/api/members" with a bearer access token
    And the cloud output should contain "ann (member) ann@example.test"

  Scenario: Add a member by email
    When the member adds "ann@example.test" to "acme/crm" as "member" with handle "ann"
    Then the deployment should have received "PUT /acme/crm/api/members/ann@example.test" with a bearer access token
    And that request body should have role "member" and handle "ann"
    And the cloud output should be "Added ann@example.test to acme/crm as member."

  Scenario: Remove a member
    When the member removes "ann@example.test" from "acme/crm"
    Then the deployment should have received "DELETE /acme/crm/api/members/ann@example.test" with a bearer access token
    And the cloud output should be "Removed ann@example.test from acme/crm."

  Scenario: The deployment refuses a request
    Given the deployment refuses every board request with status 403 "forbidden" and message "This needs the board_owner role."
    When the member removes "ann@example.test" from "acme/crm"
    Then the cloud command should fail with "The deployment refused the request (403 forbidden): This needs the board_owner role."
