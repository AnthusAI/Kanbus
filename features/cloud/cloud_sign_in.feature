Feature: Cloud sign-in
  As a member of a cloud board
  I want to sign in from either Kanbus command line
  So that I can use the board without any AWS credentials

  Background:
    Given a cloud deployment at "https://boards.example.com" that publishes its sign-in values

  Scenario: Sign in locally
    When the member signs in and approves in the browser
    Then the cloud output should be "Signed in to boards.example.com as person@example.test."
    And no token should appear in any cloud output
    When the member asks who they are
    Then the cloud output should contain "Deployment: https://boards.example.com"
    And the cloud output should contain "Subject: person-1"
    And the cloud output should contain "Email: person@example.test"
    And no token should appear in any cloud output

  Scenario: Sign in from a machine with no browser
    When the member signs in remotely expecting "person@example.test" and that person approves
    Then the cloud output should contain "To approve this sign-in, open https://boards.example.com/cli/approve"
    And the cloud output should contain "Signed in to boards.example.com as person@example.test."
    And no token should appear in any cloud output
    And the member should be signed in

  Scenario: A different approver is refused and nothing is stored
    When the member signs in remotely expecting "person@example.test" and "someone@example.test" approves
    Then the cloud command should fail with "Someone other than the expected person approved this sign-in; nothing was saved."
    And the member should not be signed in

  Scenario: An expected email needs a remote sign-in
    When the member signs in locally expecting "person@example.test"
    Then the cloud command should fail with "--expect-email only applies to a remote sign-in."

  Scenario: Every request to the deployment carries the access token
    Given the member is signed in to the deployment
    When the member asks who they are
    Then the deployment should have received "GET /api/me" with a bearer access token

  Scenario: Asking who you are without a session names the login command
    When the member asks who they are
    Then the cloud command should fail with "No session; run `kbs login https://boards.example.com`."

  Scenario: Both command lines share one session per deployment
    Then the session for "https://boards.example.com" should use namespace "kanbus" and key "cloud-boards.example.com"
    And the session for "https://boards.example.com:8443" should use namespace "kanbus" and key "cloud-boards.example.com_8443"

  Scenario: Logout removes the session and revokes the refresh token
    Given the member is signed in to the deployment
    When the member signs out
    Then the cloud output should be "Signed out of boards.example.com. The refresh token was revoked."
    And the member should not be signed in

  Scenario: Logout reports a failure to revoke the refresh token
    Given the member is signed in to the deployment
    And the identity provider cannot revoke tokens
    When the member signs out
    Then the cloud output should be "Signed out of boards.example.com. The refresh token could not be revoked and stays valid until it expires."
    And the member should not be signed in

  Scenario: Logout without a session
    When the member signs out
    Then the cloud output should be "Not signed in to boards.example.com."

  Scenario: A deployment that publishes no sign-in values
    Given a cloud deployment at "https://plain.example.com" that publishes no sign-in values
    When the member signs in to "https://plain.example.com"
    Then the cloud command should fail with "The deployment at https://plain.example.com publishes no sign-in values (it answered 404)."

  Scenario: A deployment must use https
    When the member signs in to "http://boards.example.com"
    Then the cloud command should fail with "A deployment must be an https URL such as https://boards.example.com."

  Scenario: A discovery document may not point at another API
    Given a cloud deployment at "https://odd.example.com" that publishes sign-in values for the API "https://elsewhere.example.com"
    When the member signs in to "https://odd.example.com"
    Then the cloud command should fail with "The sign-in values at https://odd.example.com name a different API, https://elsewhere.example.com; refusing to sign in."
