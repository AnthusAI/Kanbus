"""Behave steps for cloud sign-in, boards and members."""

from __future__ import annotations

import base64
import json
import tempfile
import urllib.parse
import uuid
from typing import Any, Dict, List, Optional

import yaml
from behave import given, then, when
from cli_login.errors import AuthError
from cli_login.session import Session
from cli_login.testing import (
    CLIENT_ID,
    ISSUER,
    FakeClock,
    FakeProvider,
    FakeStore,
    make_access_token,
)

from kanbus.cloud_sign_in import (
    CLOUD_PRODUCT_NAMESPACE,
    DISCOVERY_DOCUMENT_PATH,
    CloudApiResponse,
    CloudEnvironment,
    CloudSignInError,
    add_cloud_board_member,
    create_cloud_board,
    describe_signed_in_identity,
    list_cloud_board_members,
    parse_deployment_address,
    remove_cloud_board_member,
    sign_in_to_cloud_deployment,
    sign_out_of_cloud_deployment,
)

FORBIDDEN_TOKEN_FRAGMENTS = ("refresh-secret", "fixture-signature")
DEFAULT_DEPLOYMENT_ADDRESS = "https://boards.example.com"
BROKER_ADDRESS = "https://broker.example.com"


class FakeDeploymentTransport:
    """Answers discovery and API requests from in-memory behavior."""

    def __init__(self) -> None:
        self.published_documents: Dict[str, Dict[str, Any]] = {}
        self.requests: List[Dict[str, Any]] = []
        self.members: List[Dict[str, Any]] = []
        self.refusal: Optional[tuple] = None

    def send(
        self, method: str, url: str, headers: Dict[str, str], body: Optional[Any]
    ) -> CloudApiResponse:
        """Answer one request.

        :param method: HTTP method.
        :type method: str
        :param url: Absolute URL.
        :type url: str
        :param headers: Request headers.
        :type headers: Dict[str, str]
        :param body: JSON body or None.
        :type body: Optional[Any]
        :return: The scripted answer.
        :rtype: CloudApiResponse
        """
        parsed = urllib.parse.urlsplit(url)
        origin = f"https://{parsed.netloc}"
        path = parsed.path
        if path == DISCOVERY_DOCUMENT_PATH:
            document = self.published_documents.get(origin)
            if document is None:
                return CloudApiResponse(status=404, body=None)
            return CloudApiResponse(status=200, body=document)
        self.requests.append(
            {"method": method, "path": path, "headers": dict(headers), "body": body}
        )
        if path != "/api/me" and self.refusal is not None:
            status, code, message = self.refusal
            return CloudApiResponse(
                status=status, body={"error": code, "message": message}
            )
        if method == "GET" and path == "/api/me":
            return CloudApiResponse(
                status=200,
                body={
                    "subject": "person-1",
                    "email": "person@example.test",
                    "actor": "person",
                },
            )
        if method == "GET" and path.endswith("/api/members"):
            return CloudApiResponse(status=200, body={"members": self.members})
        return CloudApiResponse(status=200, body={})


class FakeBrokerHttp:
    """Plays the sign-in broker and the identity provider's token endpoint."""

    def __init__(self, approver_email: str, clock: FakeClock) -> None:
        self.approver_email = approver_email
        self.clock = clock
        self.started_nonce = ""

    def __call__(
        self,
        method: str,
        url: str,
        *,
        json_body: Optional[Dict[str, Any]] = None,
        form: Optional[Dict[str, str]] = None,
        timeout: float = 30,
    ) -> tuple:
        """Answer one broker or token request.

        :param method: HTTP method.
        :type method: str
        :param url: Absolute URL.
        :type url: str
        :param json_body: JSON body for broker calls.
        :type json_body: Optional[Dict[str, Any]]
        :param form: Form fields for the token exchange.
        :type form: Optional[Dict[str, str]]
        :param timeout: Ignored.
        :type timeout: float
        :return: Status, body and headers.
        :rtype: tuple
        """
        if url == f"{BROKER_ADDRESS}/start":
            self.started_nonce = json_body["nonce"]
            return (
                200,
                {
                    "protocol": 1,
                    "transaction": "transaction-1",
                    "matching_code": "BCDF-GHJK",
                    "approval_url": "https://boards.example.com/cli/approve?t=transaction-1",
                    "interval": 1,
                    "expires_at": self.clock() + 600,
                },
                {},
            )
        if url == f"{BROKER_ADDRESS}/poll":
            return (
                200,
                {
                    "code": "code-1",
                    "redirect_uri": "https://boards.example.com/cli/callback",
                },
                {},
            )
        now = self.clock()

        def encode(value: Dict[str, Any]) -> str:
            return (
                base64.urlsafe_b64encode(json.dumps(value).encode())
                .decode()
                .rstrip("=")
            )

        claims = {
            "iss": ISSUER,
            "aud": CLIENT_ID,
            "sub": "person-1",
            "token_use": "id",
            "exp": now + 3600,
            "email": self.approver_email,
            "nonce": self.started_nonce,
        }
        id_token = f"{encode({'alg': 'RS256'})}.{encode(claims)}.fixture-signature"
        return (
            200,
            {
                "id_token": id_token,
                "access_token": make_access_token(now),
                "refresh_token": "refresh-secret-remote",
                "expires_in": 3600,
            },
            {},
        )


class CloudScenario:
    """State of one cloud scenario: the fake deployment, store, provider and printed lines."""

    def __init__(self) -> None:
        self.transport = FakeDeploymentTransport()
        self.store = FakeStore()
        self.clock = FakeClock(1000.0)
        self.provider = FakeProvider(self.clock)
        self.state_directory = tempfile.TemporaryDirectory()
        self.printed_lines: List[str] = []
        self.failure_message: Optional[str] = None
        self.approver_email = "person@example.test"
        self.revocation_blocked = False

    def open_session(self, target: Any, login_command: str) -> Session:
        """Open a session on the fake store and provider.

        :param target: Sign-in target.
        :type target: Any
        :param login_command: Command that signs in again.
        :type login_command: str
        :return: The session.
        :rtype: Session
        """
        return Session(
            target,
            store=self.store,
            provider=self.provider,
            clock=self.clock,
            receive=lambda *_arguments: "code-1",
            state_dir=self.state_directory.name,
            login_command=login_command,
            api_token="access",
            authorization_scheme="Bearer",
        )

    def remote_sign_in_options(self) -> Dict[str, Any]:
        """Options that keep a remote sign-in off the network and the clock.

        :return: Keyword options for the remote sign-in.
        :rtype: Dict[str, Any]
        """
        return {
            "http": FakeBrokerHttp(self.approver_email, self.clock),
            "out": self.printed_lines.append,
            "clock": self.clock,
            "sleep": self.clock.advance,
            "host": "test-machine",
        }

    def run(self, command: Any) -> None:
        """Run a cloud command, recording what it printed or how it failed.

        :param command: Callable taking the environment.
        :type command: Any
        """
        self.printed_lines.clear()
        self.failure_message = None
        self.provider.revocation_failure = self.revocation_blocked
        environment = CloudEnvironment(
            transport=self.transport,
            open_session=self.open_session,
            remote_sign_in_options=self.remote_sign_in_options,
        )
        try:
            self.printed_lines.append(command(environment))
        except (CloudSignInError, AuthError) as error:
            self.failure_message = str(error)

    def printed_text(self) -> str:
        """Everything the last command printed.

        :return: The printed text.
        :rtype: str
        """
        return "\n".join(self.printed_lines)

    def request_matching(self, description: str) -> Dict[str, Any]:
        """Find the latest request the deployment received.

        :param description: ``METHOD path``.
        :type description: str
        :return: The recorded request.
        :rtype: Dict[str, Any]
        """
        method, path = description.split(" ", 1)
        for request in reversed(self.transport.requests):
            if request["method"] == method and request["path"] == path:
                return request
        raise AssertionError(f"the deployment received no {description}")

    def session_is_stored(self) -> bool:
        """Whether the default deployment's session is in the store.

        :return: True when a session is stored.
        :rtype: bool
        """
        _, _, key = parse_deployment_address(DEFAULT_DEPLOYMENT_ADDRESS)
        return key in self.store.data


def _scenario(context: object) -> CloudScenario:
    """Get or create the scenario state.

    :param context: Behave context.
    :type context: object
    :return: The cloud scenario.
    :rtype: CloudScenario
    """
    if getattr(context, "cloud_scenario", None) is None:
        context.cloud_scenario = CloudScenario()
    return context.cloud_scenario


def _publish_sign_in_values(
    scenario: CloudScenario, address: str, api_endpoint: Optional[str]
) -> None:
    """Publish a discovery document for a deployment.

    :param scenario: Cloud scenario.
    :type scenario: CloudScenario
    :param address: Deployment origin.
    :type address: str
    :param api_endpoint: API endpoint named in the document, or None for the deployment itself.
    :type api_endpoint: Optional[str]
    """
    scenario.transport.published_documents[address] = {
        "protocol": 1,
        "api_endpoint": api_endpoint or address,
        "issuer": ISSUER,
        "client_id": CLIENT_ID,
        "oauth_domain": "https://auth.example.com",
        "token_endpoint": "https://auth.example.com/oauth2/token",
        "callback_uri": "http://127.0.0.1:5182/oauth/callback",
        "broker_endpoint": BROKER_ADDRESS,
        "remote_callback_uri": f"{address}/cli/callback",
        "tenant_mode": "multi",
        "default_tenant": None,
    }


@given('a cloud deployment at "{address}" that publishes its sign-in values')
def given_deployment_publishing_sign_in_values(context: object, address: str) -> None:
    _publish_sign_in_values(_scenario(context), address, None)


@given('a cloud deployment at "{address}" that publishes no sign-in values')
def given_deployment_publishing_nothing(context: object, address: str) -> None:
    _scenario(context)


@given(
    'a cloud deployment at "{address}" that publishes sign-in values for the API "{api_endpoint}"'
)
def given_deployment_naming_another_api(
    context: object, address: str, api_endpoint: str
) -> None:
    _publish_sign_in_values(_scenario(context), address, api_endpoint)


@given("the member is signed in to the deployment")
def given_member_signed_in(context: object) -> None:
    scenario = _scenario(context)
    scenario.run(
        lambda environment: sign_in_to_cloud_deployment(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, False, None
        )
    )
    assert scenario.failure_message is None, scenario.failure_message


@given("the identity provider cannot revoke tokens")
def given_provider_cannot_revoke(context: object) -> None:
    _scenario(context).revocation_blocked = True


@given(
    'the board "{board}" has the member "{email}" with handle "{handle}" and role "{role}"'
)
def given_board_member(
    context: object, board: str, email: str, handle: str, role: str
) -> None:
    _scenario(context).transport.members.append(
        {"subject": None, "email": email, "handle": handle, "role": role}
    )


@given(
    'the deployment refuses every board request with status {status:d} "{code}" and message "{message}"'
)
def given_deployment_refuses(
    context: object, status: int, code: str, message: str
) -> None:
    _scenario(context).transport.refusal = (status, code, message)


@when("the member signs in and approves in the browser")
def when_member_signs_in_locally(context: object) -> None:
    _scenario(context).run(
        lambda environment: sign_in_to_cloud_deployment(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, False, None
        )
    )


@when('the member signs in to "{address}"')
def when_member_signs_in_to(context: object, address: str) -> None:
    _scenario(context).run(
        lambda environment: sign_in_to_cloud_deployment(
            environment, address, False, None
        )
    )


@when('the member signs in locally expecting "{email}"')
def when_member_signs_in_locally_expecting(context: object, email: str) -> None:
    _scenario(context).run(
        lambda environment: sign_in_to_cloud_deployment(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, False, email
        )
    )


@when('the member signs in remotely expecting "{email}" and that person approves')
def when_member_signs_in_remotely(context: object, email: str) -> None:
    _scenario(context).run(
        lambda environment: sign_in_to_cloud_deployment(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, True, email
        )
    )


@when(
    'the member signs in remotely expecting "{expected_email}" and "{approver_email}" approves'
)
def when_member_signs_in_remotely_with_other_approver(
    context: object, expected_email: str, approver_email: str
) -> None:
    scenario = _scenario(context)
    scenario.approver_email = approver_email
    scenario.run(
        lambda environment: sign_in_to_cloud_deployment(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, True, expected_email
        )
    )


@when("the member asks who they are")
def when_member_asks_who_they_are(context: object) -> None:
    _scenario(context).run(
        lambda environment: describe_signed_in_identity(
            environment, DEFAULT_DEPLOYMENT_ADDRESS
        )
    )


@when("the member signs out")
def when_member_signs_out(context: object) -> None:
    _scenario(context).run(
        lambda environment: sign_out_of_cloud_deployment(
            environment, DEFAULT_DEPLOYMENT_ADDRESS
        )
    )


@when('the member creates the board "{board}" with key "{key}"')
def when_member_creates_board(context: object, board: str, key: str) -> None:
    _scenario(context).run(
        lambda environment: create_cloud_board(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, board, key
        )
    )


@when('the member lists the members of "{board}"')
def when_member_lists_members(context: object, board: str) -> None:
    _scenario(context).run(
        lambda environment: list_cloud_board_members(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, board
        )
    )


@when('the member adds "{member}" to "{board}" as "{role}" with handle "{handle}"')
def when_member_adds_member(
    context: object, member: str, board: str, role: str, handle: str
) -> None:
    _scenario(context).run(
        lambda environment: add_cloud_board_member(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, board, member, role, handle
        )
    )


@when('the member removes "{member}" from "{board}"')
def when_member_removes_member(context: object, member: str, board: str) -> None:
    _scenario(context).run(
        lambda environment: remove_cloud_board_member(
            environment, DEFAULT_DEPLOYMENT_ADDRESS, board, member
        )
    )


@then('the cloud output should be "{expected}"')
def then_output_should_be(context: object, expected: str) -> None:
    scenario = _scenario(context)
    assert scenario.failure_message is None, scenario.failure_message
    assert scenario.printed_text().strip() == expected, scenario.printed_text()


@then('the cloud output should contain "{expected}"')
def then_output_should_contain(context: object, expected: str) -> None:
    scenario = _scenario(context)
    assert scenario.failure_message is None, scenario.failure_message
    assert expected in scenario.printed_text(), scenario.printed_text()


@then('the cloud command should fail with "{expected}"')
def then_command_should_fail(context: object, expected: str) -> None:
    assert _scenario(context).failure_message == expected


@then("no token should appear in any cloud output")
def then_no_token_in_output(context: object) -> None:
    text = _scenario(context).printed_text()
    for fragment in FORBIDDEN_TOKEN_FRAGMENTS:
        assert fragment not in text, f"output leaked {fragment}"


@then("the member should be signed in")
def then_member_signed_in(context: object) -> None:
    assert _scenario(context).session_is_stored()


@then("the member should not be signed in")
def then_member_not_signed_in(context: object) -> None:
    assert not _scenario(context).session_is_stored()


@then('the session for "{address}" should use namespace "{namespace}" and key "{key}"')
def then_session_identity(
    context: object, address: str, namespace: str, key: str
) -> None:
    _, _, actual_key = parse_deployment_address(address)
    assert actual_key == key
    assert namespace == CLOUD_PRODUCT_NAMESPACE


@then('the deployment should have received "{description}" with a bearer access token')
def then_request_carried_bearer_token(context: object, description: str) -> None:
    request = _scenario(context).request_matching(description)
    authorization = request["headers"]["Authorization"]
    assert authorization.startswith("Bearer ")
    assert authorization[len("Bearer ") :]


@then("that request should carry an operation id")
def then_request_carried_operation_id(context: object) -> None:
    request = _scenario(context).request_matching("PUT /acme/crm/api/config")
    uuid.UUID(request["headers"]["x-operation-id"])


@then('that request should configure the project key "{key}"')
def then_request_configured_project_key(context: object, key: str) -> None:
    request = _scenario(context).request_matching("PUT /acme/crm/api/config")
    configuration = yaml.safe_load(request["body"]["configuration"])
    assert configuration["project_key"] == key


@then('that request body should have role "{role}" and handle "{handle}"')
def then_request_body_has_role_and_handle(
    context: object, role: str, handle: str
) -> None:
    request = _scenario(context).request_matching(
        "PUT /acme/crm/api/members/ann@example.test"
    )
    assert request["body"] == {"role": role, "handle": handle}
