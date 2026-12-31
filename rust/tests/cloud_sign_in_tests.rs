use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::thread;

use kanbus::cli::run_from_args_with_output;
use kanbus::cloud_sign_in::{
    parse_board_address, parse_deployment_address, CloudApiTransport, CloudEnvironment,
    ReqwestCloudApiTransport,
};
use serde_json::json;

const NOT_HTTPS_MESSAGE: &str =
    "A deployment must be an https URL such as https://boards.example.com.";

fn serve_one_response(status_line: &'static str, body: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = [0u8; 4096];
        let _ = stream.read(&mut request);
        let response = format!(
            "HTTP/1.1 {status_line}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(response.as_bytes()).expect("write");
    });
    format!("http://{address}/route")
}

#[test]
fn cloud_commands_refuse_a_deployment_that_is_not_https() {
    let invocations: Vec<Vec<&str>> = vec![
        vec!["kbs", "login", "http://boards.example.com"],
        vec!["kbs", "logout", "http://boards.example.com"],
        vec!["kbs", "whoami", "http://boards.example.com"],
        vec![
            "kbs",
            "cloud",
            "board",
            "create",
            "acme/crm",
            "--deployment",
            "http://boards.example.com",
            "--key",
            "crm",
        ],
        vec![
            "kbs",
            "cloud",
            "member",
            "list",
            "acme/crm",
            "--deployment",
            "http://boards.example.com",
        ],
        vec![
            "kbs",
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
        vec![
            "kbs",
            "cloud",
            "member",
            "remove",
            "acme/crm",
            "ann@example.test",
            "--deployment",
            "http://boards.example.com",
        ],
    ];
    for arguments in invocations {
        let error = run_from_args_with_output(arguments.clone(), Path::new("."))
            .expect_err("a non-https deployment is refused");
        assert!(
            error.to_string().contains(NOT_HTTPS_MESSAGE),
            "{arguments:?}: {error}"
        );
    }
}

#[test]
fn deployment_addresses_must_be_plain_https_origins() {
    for address in [
        "boards.example.com",
        "https://user:secret@boards.example.com",
        "https://boards.example.com/path",
        "https://boards.example.com?query=1",
        "https://[::1]",
    ] {
        let error = parse_deployment_address(address).expect_err(address);
        assert!(error.to_string().contains(NOT_HTTPS_MESSAGE), "{address}");
    }
    assert_eq!(
        parse_deployment_address("https://boards.example.com:8443/").unwrap(),
        (
            "https://boards.example.com:8443".to_string(),
            "boards.example.com:8443".to_string(),
            "cloud-boards.example.com_8443".to_string(),
        )
    );
}

#[test]
fn board_addresses_need_a_tenant_and_a_project() {
    for address in ["acme", "acme/", "/crm", "a/b/c"] {
        let error = parse_board_address(address).expect_err(address);
        assert!(error.to_string().contains("<tenant>/<project>"));
    }
    assert_eq!(
        parse_board_address("acme/crm").unwrap(),
        ("acme".to_string(), "crm".to_string())
    );
}

#[test]
fn the_network_transport_returns_status_and_json_body() {
    let url = serve_one_response("201 Created", r#"{"ok":"yes"}"#);
    let mut headers = BTreeMap::new();
    headers.insert("x-test".to_string(), "1".to_string());
    let response = ReqwestCloudApiTransport
        .send("PUT", &url, &headers, Some(&json!({"k": 1})))
        .expect("answer");
    assert_eq!(response.status, 201);
    assert_eq!(response.body, json!({"ok": "yes"}));
}

#[test]
fn the_network_transport_tolerates_a_body_that_is_not_json() {
    let url = serve_one_response("502 Bad Gateway", "oops");
    let response = ReqwestCloudApiTransport
        .send("GET", &url, &BTreeMap::new(), None)
        .expect("answer");
    assert_eq!(response.status, 502);
    assert!(response.body.is_null());
}

#[test]
fn the_network_transport_reports_an_unreachable_deployment() {
    let error = ReqwestCloudApiTransport
        .send("GET", "http://127.0.0.1:1/route", &BTreeMap::new(), None)
        .expect_err("nothing listens there");
    assert!(error.to_string().contains("could not be reached"));
}

#[test]
fn the_system_environment_builds_remote_options_without_touching_the_network() {
    let environment = CloudEnvironment::system();
    let options = (environment.remote_options)();
    assert!(options.expected_email.is_none());
}
