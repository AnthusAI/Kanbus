"""Tests for cloud sign-in paths the behavior specs cannot reach."""

from __future__ import annotations

from typing import Any, Dict, List, Optional

import pytest
import requests
from click.testing import CliRunner

from kanbus import cloud_sign_in
from kanbus.cli import cli
from kanbus.cloud_sign_in import (
    CloudApiResponse,
    CloudEnvironment,
    CloudSignInError,
    RequestsCloudApiTransport,
    discover_cloud_deployment,
    list_cloud_board_members,
    parse_board_address,
    parse_deployment_address,
    system_cloud_environment,
)

NOT_HTTPS_MESSAGE = (
    "A deployment must be an https URL such as https://boards.example.com."
)


class ScriptedTransport:
    """Answers every request with one scripted response."""

    def __init__(self, response: CloudApiResponse) -> None:
        self.response = response
        self.requests: List[str] = []

    def send(
        self, method: str, url: str, headers: Dict[str, str], body: Optional[Any]
    ) -> CloudApiResponse:
        self.requests.append(url)
        return self.response


def environment_answering(status: int, body: Any) -> CloudEnvironment:
    return CloudEnvironment(
        transport=ScriptedTransport(CloudApiResponse(status=status, body=body)),
        open_session=lambda target, command: None,
        remote_sign_in_options=dict,
    )


@pytest.mark.parametrize(
    "arguments",
    [
        ["login", "http://boards.example.com"],
        ["logout", "http://boards.example.com"],
        ["whoami", "http://boards.example.com"],
        [
            "cloud",
            "board",
            "create",
            "acme/crm",
            "--deployment",
            "http://boards.example.com",
            "--key",
            "crm",
        ],
        [
            "cloud",
            "member",
            "list",
            "acme/crm",
            "--deployment",
            "http://boards.example.com",
        ],
        [
            "cloud",
            "member",
            "add",
            "acme/crm",
            "ann@example.test",
            "--deployment",
            "http://boards.example.com",
            "--role",
            "member",
        ],
        [
            "cloud",
            "member",
            "remove",
            "acme/crm",
            "ann@example.test",
            "--deployment",
            "http://boards.example.com",
        ],
    ],
)
def test_cloud_commands_refuse_a_deployment_that_is_not_https(
    arguments: List[str],
) -> None:
    result = CliRunner().invoke(cli, arguments)
    assert result.exit_code == 1
    assert NOT_HTTPS_MESSAGE in result.output


@pytest.mark.parametrize(
    "address",
    [
        "boards.example.com",
        "https://user:secret@boards.example.com",
        "https://boards.example.com/path",
        "https://boards.example.com?query=1",
        "https://[::1]",
        "https://boards.example.com:notaport",
    ],
)
def test_parse_deployment_address_refuses_anything_but_a_plain_origin(
    address: str,
) -> None:
    with pytest.raises(CloudSignInError, match="must be an https URL"):
        parse_deployment_address(address)


def test_parse_deployment_address_keeps_a_port() -> None:
    assert parse_deployment_address("https://boards.example.com:8443/") == (
        "https://boards.example.com:8443",
        "boards.example.com:8443",
        "cloud-boards.example.com_8443",
    )


@pytest.mark.parametrize("address", ["acme", "acme/", "/crm", "a/b/c"])
def test_parse_board_address_needs_a_tenant_and_a_project(address: str) -> None:
    with pytest.raises(CloudSignInError, match="<tenant>/<project>"):
        parse_board_address(address)


def test_discovery_refuses_an_unsupported_protocol() -> None:
    environment = environment_answering(200, {"protocol": 2})
    with pytest.raises(CloudSignInError, match="unsupported protocol"):
        discover_cloud_deployment(environment, "https://boards.example.com")


def test_discovery_names_the_missing_field() -> None:
    environment = environment_answering(
        200, {"protocol": 1, "api_endpoint": "https://boards.example.com"}
    )
    with pytest.raises(CloudSignInError, match="missing issuer"):
        discover_cloud_deployment(environment, "https://boards.example.com")


def test_discovery_reports_a_target_the_library_refuses() -> None:
    document = {
        "protocol": 1,
        "api_endpoint": "https://boards.example.com",
        "issuer": "http://insecure.example.com",
        "client_id": "client",
        "oauth_domain": "https://auth.example.com",
        "token_endpoint": "https://auth.example.com/oauth2/token",
        "callback_uri": "http://127.0.0.1:5182/oauth/callback",
        "broker_endpoint": "https://broker.example.com",
        "remote_callback_uri": "https://boards.example.com/cli/callback",
    }
    with pytest.raises(CloudSignInError, match="issuer"):
        discover_cloud_deployment(
            environment_answering(200, document), "https://boards.example.com"
        )


def test_requests_transport_reads_json_answers(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    class Answer:
        status_code = 201

        def json(self) -> Dict[str, str]:
            return {"ok": "yes"}

    captured: Dict[str, Any] = {}

    def fake_request(method: str, url: str, **options: Any) -> Answer:
        captured.update(method=method, url=url, **options)
        return Answer()

    monkeypatch.setattr(requests, "request", fake_request)
    response = RequestsCloudApiTransport().send(
        "PUT", "https://boards.example.com/x", {"a": "b"}, {"k": 1}
    )
    assert response == CloudApiResponse(status=201, body={"ok": "yes"})
    assert captured["allow_redirects"] is False
    assert captured["json"] == {"k": 1}


def test_requests_transport_tolerates_a_body_that_is_not_json(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    class Answer:
        status_code = 502

        def json(self) -> None:
            raise ValueError("not json")

    monkeypatch.setattr(requests, "request", lambda *a, **k: Answer())
    response = RequestsCloudApiTransport().send(
        "GET", "https://x.example.com", {}, None
    )
    assert response == CloudApiResponse(status=502, body=None)


def test_requests_transport_reports_an_unreachable_deployment(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def refuse(*arguments: Any, **options: Any) -> None:
        raise requests.ConnectionError("down")

    monkeypatch.setattr(requests, "request", refuse)
    with pytest.raises(CloudSignInError, match="could not be reached"):
        RequestsCloudApiTransport().send("GET", "https://x.example.com", {}, None)


def test_system_environment_opens_sessions_that_send_a_bearer_access_token(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    captured: Dict[str, Any] = {}

    def fake_session(target: Any, **options: Any) -> str:
        captured.update(options)
        return "session"

    monkeypatch.setattr(cloud_sign_in, "Session", fake_session)
    environment = system_cloud_environment()
    assert environment.open_session(object(), "kbs login https://x") == "session"
    assert captured == {
        "login_command": "kbs login https://x",
        "api_token": "access",
        "authorization_scheme": "Bearer",
    }
    assert environment.remote_sign_in_options() == {}


def test_an_error_without_a_body_reports_only_the_status() -> None:
    response = CloudApiResponse(status=500, body=None)
    assert cloud_sign_in._describe_refusal(response) == "The deployment answered 500."


def test_listing_members_of_an_empty_board_says_so(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    class SignedInSession:
        def headers(self, endpoint: str) -> Dict[str, str]:
            return {"Authorization": "Bearer token"}

    document = {
        "protocol": 1,
        "api_endpoint": "https://boards.example.com",
        "issuer": "https://idp.example.test/pool-1",
        "client_id": "client",
        "oauth_domain": "https://auth.example.com",
        "token_endpoint": "https://auth.example.com/oauth2/token",
        "callback_uri": "http://127.0.0.1:5182/oauth/callback",
        "broker_endpoint": "https://broker.example.com",
        "remote_callback_uri": "https://boards.example.com/cli/callback",
    }
    answers = iter(
        [CloudApiResponse(200, document), CloudApiResponse(200, {"members": []})]
    )

    class Transport:
        def send(self, *arguments: Any) -> CloudApiResponse:
            return next(answers)

    environment = CloudEnvironment(
        transport=Transport(),
        open_session=lambda target, command: SignedInSession(),
        remote_sign_in_options=dict,
    )
    assert (
        list_cloud_board_members(environment, "https://boards.example.com", "a/b")
        == "This board has no members."
    )
