//! Executable examples for the discovery scenarios in features/writable_api.feature.

use kanbus_api::{DiscoveryDocument, DISCOVERY_PATH};
use serde_json::{json, Value};

fn document() -> Value {
    json!({
        "protocol": 1,
        "api_endpoint": "https://boards.example.com",
        "issuer": "https://cognito-idp.us-east-1.amazonaws.com/pool",
        "client_id": "client-1",
        "oauth_domain": "https://login.example.auth.us-east-1.amazoncognito.com",
        "token_endpoint": "https://login.example.auth.us-east-1.amazoncognito.com/oauth2/token",
        "callback_uri": "http://127.0.0.1/callback",
        "broker_endpoint": "https://broker.lambda-url.us-east-1.on.aws",
        "remote_callback_uri": "https://boards.example.com/cli/callback",
        "tenant_mode": "multi"
    })
}

fn request(path: &str, method: &str) -> Value {
    json!({"rawPath": path, "requestContext": {"http": {"method": method}}})
}

#[test]
fn a_valid_document_is_served_publicly_and_everything_else_passes_through() {
    let configured = DiscoveryDocument::parse(&document().to_string()).unwrap();
    let answer =
        DiscoveryDocument::respond(Some(&configured), &request(DISCOVERY_PATH, "GET")).unwrap();
    assert_eq!(answer["statusCode"], 200);
    let body: Value = serde_json::from_str(answer["body"].as_str().unwrap()).unwrap();
    assert_eq!(body, document());
    assert!(
        DiscoveryDocument::respond(Some(&configured), &request("/a/b/api/config", "GET")).is_none()
    );
    assert_eq!(
        DiscoveryDocument::respond(Some(&configured), &request(DISCOVERY_PATH, "POST")).unwrap()
            ["statusCode"],
        405
    );
    assert_eq!(
        DiscoveryDocument::respond(None, &request(DISCOVERY_PATH, "GET")).unwrap()["statusCode"],
        404
    );
}

#[test]
fn insecure_or_incomplete_documents_are_rejected_at_startup() {
    for (field, value) in [
        ("token_endpoint", json!("http://insecure.example.com/token")),
        ("client_id", json!("")),
        ("protocol", json!(2)),
        ("tenant_mode", json!("single")),
        ("broker_endpoint", json!(null)),
    ] {
        let mut broken = document();
        broken[field] = value;
        assert!(
            DiscoveryDocument::parse(&broken.to_string()).is_err(),
            "{field}"
        );
    }
    let mut single = document();
    single["tenant_mode"] = json!("single");
    single["default_tenant"] = json!("acme");
    assert!(DiscoveryDocument::parse(&single.to_string()).is_ok());
    assert!(DiscoveryDocument::parse("not json").is_err());
}
