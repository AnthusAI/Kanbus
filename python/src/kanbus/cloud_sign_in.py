"""Sign-in to a Kanbus cloud deployment, and board administration over its HTTPS API.

A deployment publishes its public sign-in values at a well-known address. The command line
builds a ``cli-login`` target from them and keeps the resulting session only in the operating
system's secure store, under one namespace and one key per deployment, so the Rust and Python
command lines share a single signed-in session. No token is ever printed, logged, written to a
repository or passed through the environment.
"""

from __future__ import annotations

import re
import urllib.parse
import uuid
from dataclasses import dataclass
from typing import Any, Callable, Dict, List, Optional, Protocol, Tuple

import requests
import yaml
from cli_login.errors import AuthError
from cli_login.remote import remote_login
from cli_login.session import Session
from cli_login.target import Target

from kanbus.config import DEFAULT_CONFIGURATION

CLOUD_PRODUCT_NAMESPACE = "kanbus"
DISCOVERY_DOCUMENT_PATH = "/.well-known/kanbus-cloud.json"
LOGIN_COMMAND_PREFIX = "kbs login"
REQUEST_TIMEOUT_SECONDS = 30
HOST_NAME_PATTERN = re.compile(r"[A-Za-z0-9.-]+")


class CloudSignInError(Exception):
    """A cloud command failed with a message safe to show to a person."""


@dataclass(frozen=True)
class CloudApiResponse:
    """An HTTP answer reduced to what the cloud commands need.

    :param status: HTTP status code.
    :type status: int
    :param body: Parsed JSON body, or None when the body was empty or not JSON.
    :type body: Any
    """

    status: int
    body: Any


class CloudApiTransport(Protocol):
    """Sends one HTTPS request to a deployment."""

    def send(
        self,
        method: str,
        url: str,
        headers: Dict[str, str],
        body: Optional[Any],
    ) -> CloudApiResponse:
        """Send the request; a network failure raises, an HTTP error status does not.

        :param method: HTTP method.
        :type method: str
        :param url: Absolute URL.
        :type url: str
        :param headers: Request headers.
        :type headers: Dict[str, str]
        :param body: JSON body or None.
        :type body: Optional[Any]
        :return: The answer.
        :rtype: CloudApiResponse
        """


class RequestsCloudApiTransport:
    """The real network, through ``requests``. Redirects are refused so a token goes nowhere else."""

    def send(
        self,
        method: str,
        url: str,
        headers: Dict[str, str],
        body: Optional[Any],
    ) -> CloudApiResponse:
        """Send the request over the network.

        :param method: HTTP method.
        :type method: str
        :param url: Absolute URL.
        :type url: str
        :param headers: Request headers.
        :type headers: Dict[str, str]
        :param body: JSON body or None.
        :type body: Optional[Any]
        :return: The answer.
        :rtype: CloudApiResponse
        :raises CloudSignInError: If the deployment cannot be reached.
        """
        try:
            response = requests.request(
                method,
                url,
                headers=headers,
                json=body,
                timeout=REQUEST_TIMEOUT_SECONDS,
                allow_redirects=False,
            )
        except requests.RequestException as error:
            raise CloudSignInError(
                f"The deployment at {url} could not be reached; "
                "check the address and your network."
            ) from error
        try:
            parsed_body = response.json()
        except ValueError:
            parsed_body = None
        return CloudApiResponse(status=response.status_code, body=parsed_body)


def _open_system_session(target: Target, login_command: str) -> Session:
    """Open the secure-store session for a deployment's target.

    :param target: Sign-in target.
    :type target: Target
    :param login_command: Command a person runs to sign in again.
    :type login_command: str
    :return: The session.
    :rtype: Session
    """
    return Session(
        target,
        login_command=login_command,
        api_token="access",
        authorization_scheme="Bearer",
    )


@dataclass
class CloudEnvironment:
    """Everything a cloud command touches outside the process, replaceable for specs.

    :param transport: HTTPS transport used for discovery and for every API call.
    :type transport: CloudApiTransport
    :param open_session: Opens the session for a target and its sign-in command.
    :type open_session: Callable[[Target, str], Session]
    :param remote_sign_in_options: Keyword options for one remote sign-in.
    :type remote_sign_in_options: Callable[[], Dict[str, Any]]
    """

    transport: CloudApiTransport
    open_session: Callable[[Target, str], Session]
    remote_sign_in_options: Callable[[], Dict[str, Any]]


def system_cloud_environment() -> CloudEnvironment:
    """Build the environment that uses the real network and secure store.

    :return: The system environment.
    :rtype: CloudEnvironment
    """
    return CloudEnvironment(
        transport=RequestsCloudApiTransport(),
        open_session=_open_system_session,
        remote_sign_in_options=dict,
    )


@dataclass(frozen=True)
class CloudDeployment:
    """A deployment whose sign-in values were discovered and validated.

    :param deployment_url: Origin of the deployment.
    :type deployment_url: str
    :param host_label: Host (and port when not the default) shown to people.
    :type host_label: str
    :param target: The sign-in target built from the published values.
    :type target: Target
    :param login_command: The command that signs in to this deployment.
    :type login_command: str
    """

    deployment_url: str
    host_label: str
    target: Target
    login_command: str


def parse_deployment_address(text: str) -> Tuple[str, str, str]:
    """Reduce what a person typed to a deployment origin, its label and its session key.

    :param text: Deployment address.
    :type text: str
    :return: The origin, the display label and the secure-store key.
    :rtype: Tuple[str, str, str]
    :raises CloudSignInError: If the address is not a plain https origin.
    """
    refusal = CloudSignInError(
        "A deployment must be an https URL such as https://boards.example.com."
    )
    try:
        parsed = urllib.parse.urlsplit(text.strip())
        host = parsed.hostname
        port = parsed.port
    except ValueError as error:
        raise refusal from error
    if (
        parsed.scheme != "https"
        or not host
        or not HOST_NAME_PATTERN.fullmatch(host)
        or parsed.username
        or parsed.password
        or parsed.path not in ("", "/")
        or parsed.query
        or parsed.fragment
    ):
        raise refusal
    if port is not None:
        return f"https://{host}:{port}", f"{host}:{port}", f"cloud-{host}_{port}"
    return f"https://{host}", host, f"cloud-{host}"


def _required_text(document: Dict[str, Any], field: str) -> str:
    """Read a required text field from the published sign-in values.

    :param document: Published values.
    :type document: Dict[str, Any]
    :param field: Field name.
    :type field: str
    :return: The field value.
    :rtype: str
    :raises CloudSignInError: If the field is missing or empty.
    """
    value = document.get(field)
    if not isinstance(value, str) or not value:
        raise CloudSignInError(
            f"The sign-in values are missing {field}; refusing to sign in."
        )
    return value


def discover_cloud_deployment(
    environment: CloudEnvironment, deployment_address: str
) -> CloudDeployment:
    """Fetch and validate a deployment's published sign-in values.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :return: The validated deployment.
    :rtype: CloudDeployment
    :raises CloudSignInError: If the values are missing or unusable.
    """
    deployment_url, host_label, session_key = parse_deployment_address(
        deployment_address
    )
    response = environment.transport.send(
        "GET", f"{deployment_url}{DISCOVERY_DOCUMENT_PATH}", {}, None
    )
    if response.status != 200:
        raise CloudSignInError(
            f"The deployment at {deployment_url} publishes no sign-in values "
            f"(it answered {response.status})."
        )
    document = response.body if isinstance(response.body, dict) else {}
    if document.get("protocol") != 1:
        raise CloudSignInError(
            f"The sign-in values at {deployment_url} use an unsupported protocol; "
            "upgrade kbs."
        )
    api_endpoint = _required_text(document, "api_endpoint")
    if api_endpoint.rstrip("/") != deployment_url:
        raise CloudSignInError(
            f"The sign-in values at {deployment_url} name a different API, "
            f"{api_endpoint}; refusing to sign in."
        )
    try:
        target = Target(
            issuer=_required_text(document, "issuer"),
            client_id=_required_text(document, "client_id"),
            oauth_domain=_required_text(document, "oauth_domain"),
            token_endpoint=_required_text(document, "token_endpoint"),
            api_endpoint=deployment_url,
            key=session_key,
            namespace=CLOUD_PRODUCT_NAMESPACE,
            callback_uri=_required_text(document, "callback_uri"),
            broker_endpoint=_required_text(document, "broker_endpoint"),
            remote_callback_uri=_required_text(document, "remote_callback_uri"),
        )
    except AuthError as error:
        raise CloudSignInError(str(error)) from error
    return CloudDeployment(
        deployment_url=deployment_url,
        host_label=host_label,
        target=target,
        login_command=f"{LOGIN_COMMAND_PREFIX} {deployment_url}",
    )


def _open_deployment_session(
    environment: CloudEnvironment, deployment: CloudDeployment
) -> Session:
    """Open the secure-store session for a deployment.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment: Discovered deployment.
    :type deployment: CloudDeployment
    :return: The session.
    :rtype: Session
    :raises CloudSignInError: If the secure store cannot be opened.
    """
    try:
        return environment.open_session(deployment.target, deployment.login_command)
    except AuthError as error:
        raise CloudSignInError(str(error)) from error


def sign_in_to_cloud_deployment(
    environment: CloudEnvironment,
    deployment_address: str,
    remote: bool,
    expected_email: Optional[str],
) -> str:
    """Sign in to a deployment, locally or through its approval page.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :param remote: Sign in through an approval page on another device.
    :type remote: bool
    :param expected_email: With ``remote``, the only person whose approval is accepted.
    :type expected_email: Optional[str]
    :return: The line to print.
    :rtype: str
    :raises CloudSignInError: If the sign-in fails.
    """
    if expected_email is not None and not remote:
        raise CloudSignInError("--expect-email only applies to a remote sign-in.")
    deployment = discover_cloud_deployment(environment, deployment_address)
    session = _open_deployment_session(environment, deployment)
    try:
        if remote:
            identity = remote_login(
                deployment.target,
                session.store_token_set,
                expected_email=expected_email,
                login_command=deployment.login_command,
                **environment.remote_sign_in_options(),
            )
        else:
            identity = session.login()
    except AuthError as error:
        raise CloudSignInError(str(error)) from error
    return f"Signed in to {deployment.host_label} as {identity['label']}."


def sign_out_of_cloud_deployment(
    environment: CloudEnvironment, deployment_address: str
) -> str:
    """Remove the stored session and revoke its refresh token.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :return: The line to print.
    :rtype: str
    :raises CloudSignInError: If the secure store fails.
    """
    deployment = discover_cloud_deployment(environment, deployment_address)
    session = _open_deployment_session(environment, deployment)
    try:
        outcome = session.logout()
    except AuthError as error:
        raise CloudSignInError(str(error)) from error
    host = deployment.host_label
    revocation = outcome["remote_revocation"]
    if revocation == "not_needed":
        return f"Not signed in to {host}."
    if revocation == "confirmed":
        return f"Signed out of {host}. The refresh token was revoked."
    return (
        f"Signed out of {host}. The refresh token could not be revoked "
        "and stays valid until it expires."
    )


def _describe_refusal(response: CloudApiResponse) -> str:
    """Turn an error answer into one line.

    :param response: The error answer.
    :type response: CloudApiResponse
    :return: The message.
    :rtype: str
    """
    body = response.body if isinstance(response.body, dict) else {}
    code = body.get("error")
    message = body.get("message")
    if isinstance(code, str) and isinstance(message, str):
        return (
            f"The deployment refused the request ({response.status} {code}): "
            f"{message}"
        )
    return f"The deployment answered {response.status}."


def _send_authenticated_request(
    environment: CloudEnvironment,
    deployment: CloudDeployment,
    session: Session,
    method: str,
    path: str,
    extra_headers: Dict[str, str],
    body: Optional[Any],
) -> Any:
    """Send a request that carries the session's access token.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment: Discovered deployment.
    :type deployment: CloudDeployment
    :param session: Signed-in session.
    :type session: Session
    :param method: HTTP method.
    :type method: str
    :param path: Route on the deployment.
    :type path: str
    :param extra_headers: Headers added to the authorization headers.
    :type extra_headers: Dict[str, str]
    :param body: JSON body or None.
    :type body: Optional[Any]
    :return: The parsed answer body.
    :rtype: Any
    :raises CloudSignInError: If there is no session or the deployment refuses.
    """
    try:
        headers = dict(session.headers(deployment.target.api_endpoint))
    except AuthError as error:
        raise CloudSignInError(str(error)) from error
    headers.update(extra_headers)
    response = environment.transport.send(
        method, f"{deployment.deployment_url}{path}", headers, body
    )
    if response.status >= 400:
        raise CloudSignInError(_describe_refusal(response))
    return response.body


def _authenticated_session(
    environment: CloudEnvironment, deployment_address: str
) -> Tuple[CloudDeployment, Session]:
    """Discover a deployment and open its session.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :return: The deployment and its session.
    :rtype: Tuple[CloudDeployment, Session]
    """
    deployment = discover_cloud_deployment(environment, deployment_address)
    return deployment, _open_deployment_session(environment, deployment)


def describe_signed_in_identity(
    environment: CloudEnvironment, deployment_address: str
) -> str:
    """Ask the deployment who the signed-in member is.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :return: The lines to print.
    :rtype: str
    """
    deployment, session = _authenticated_session(environment, deployment_address)
    answer = _send_authenticated_request(
        environment, deployment, session, "GET", "/api/me", {}, None
    )
    fields = answer if isinstance(answer, dict) else {}

    def text_field(field: str, absent: str) -> str:
        value = fields.get(field)
        return value if isinstance(value, str) else absent

    return (
        f"Deployment: {deployment.deployment_url}\n"
        f"Subject: {text_field('subject', 'unknown')}\n"
        f"Email: {text_field('email', 'unverified')}\n"
        f"Handle: {text_field('actor', 'unknown')}"
    )


def parse_board_address(text: str) -> Tuple[str, str]:
    """Split ``<tenant>/<project>`` into its two names.

    :param text: Board address.
    :type text: str
    :return: The tenant and the project.
    :rtype: Tuple[str, str]
    :raises CloudSignInError: If the address does not have exactly two names.
    """
    parts = text.strip().split("/")
    if len(parts) != 2 or not parts[0] or not parts[1]:
        raise CloudSignInError(
            "A board is named <tenant>/<project>, for example acme/crm."
        )
    return parts[0], parts[1]


def _encode_path_segment(text: str) -> str:
    """Percent-encode one path segment, keeping unreserved characters and ``@``.

    :param text: Raw segment.
    :type text: str
    :return: The encoded segment.
    :rtype: str
    """
    return urllib.parse.quote(text, safe="-._~@")


def _board_route(board_address: str, suffix: str) -> Tuple[str, str, str]:
    """Resolve a board address to its tenant, project and API route.

    :param board_address: Board address.
    :type board_address: str
    :param suffix: Route below the board's ``api`` prefix.
    :type suffix: str
    :return: The tenant, the project and the route.
    :rtype: Tuple[str, str, str]
    """
    tenant, project = parse_board_address(board_address)
    route = (
        f"/{_encode_path_segment(tenant)}/{_encode_path_segment(project)}/api/{suffix}"
    )
    return tenant, project, route


def create_cloud_board(
    environment: CloudEnvironment,
    deployment_address: str,
    board_address: str,
    project_key: str,
) -> str:
    """Create a board in a tenant.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :param board_address: Board address, ``<tenant>/<project>``.
    :type board_address: str
    :param project_key: Project key used in issue identifiers.
    :type project_key: str
    :return: The line to print.
    :rtype: str
    """
    tenant, project, route = _board_route(board_address, "config")
    configuration_text = yaml.safe_dump(
        {**DEFAULT_CONFIGURATION, "project_key": project_key}, sort_keys=False
    )
    deployment, session = _authenticated_session(environment, deployment_address)
    _send_authenticated_request(
        environment,
        deployment,
        session,
        "PUT",
        route,
        {"x-operation-id": str(uuid.uuid4())},
        {"configuration": configuration_text},
    )
    return f"Created board {tenant}/{project} with key {project_key}."


def list_cloud_board_members(
    environment: CloudEnvironment, deployment_address: str, board_address: str
) -> str:
    """List a board's members.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :param board_address: Board address, ``<tenant>/<project>``.
    :type board_address: str
    :return: The lines to print.
    :rtype: str
    """
    _, _, route = _board_route(board_address, "members")
    deployment, session = _authenticated_session(environment, deployment_address)
    answer = _send_authenticated_request(
        environment, deployment, session, "GET", route, {}, None
    )
    members: List[Dict[str, Any]] = (
        answer.get("members", []) if isinstance(answer, dict) else []
    )
    if not members:
        return "This board has no members."
    lines = []
    for member in members:
        identity = member.get("email") or member.get("subject") or "unknown"
        lines.append(
            f"{member.get('handle') or 'unknown'} "
            f"({member.get('role') or 'unknown'}) {identity}"
        )
    return "\n".join(lines)


def add_cloud_board_member(
    environment: CloudEnvironment,
    deployment_address: str,
    board_address: str,
    member_identity: str,
    role: str,
    handle: Optional[str],
) -> str:
    """Add a member to a board, or change their role.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :param board_address: Board address, ``<tenant>/<project>``.
    :type board_address: str
    :param member_identity: The member's email address or subject.
    :type member_identity: str
    :param role: Role name.
    :type role: str
    :param handle: Optional handle shown on the board.
    :type handle: Optional[str]
    :return: The line to print.
    :rtype: str
    """
    tenant, project, route = _board_route(
        board_address, f"members/{_encode_path_segment(member_identity)}"
    )
    body: Dict[str, Any] = {"role": role}
    if handle is not None:
        body["handle"] = handle
    deployment, session = _authenticated_session(environment, deployment_address)
    _send_authenticated_request(
        environment, deployment, session, "PUT", route, {}, body
    )
    return f"Added {member_identity} to {tenant}/{project} as {role}."


def remove_cloud_board_member(
    environment: CloudEnvironment,
    deployment_address: str,
    board_address: str,
    member_identity: str,
) -> str:
    """Remove a member from a board.

    :param environment: Cloud environment.
    :type environment: CloudEnvironment
    :param deployment_address: Deployment address.
    :type deployment_address: str
    :param board_address: Board address, ``<tenant>/<project>``.
    :type board_address: str
    :param member_identity: The member's email address or subject.
    :type member_identity: str
    :return: The line to print.
    :rtype: str
    """
    tenant, project, route = _board_route(
        board_address, f"members/{_encode_path_segment(member_identity)}"
    )
    deployment, session = _authenticated_session(environment, deployment_address)
    _send_authenticated_request(
        environment, deployment, session, "DELETE", route, {}, None
    )
    return f"Removed {member_identity} from {tenant}/{project}."
