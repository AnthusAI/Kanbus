//! The deployment's public discovery document: the one unauthenticated answer a CLI needs
//! to sign in, published at `/.well-known/kanbus-cloud.json`.

use super::*;

/// Route at which a deployment publishes its discovery document.
pub const DISCOVERY_PATH: &str = "/.well-known/kanbus-cloud.json";

/// Environment variable carrying the document, rendered by `@kanbus/cdk`.
pub const DISCOVERY_VARIABLE: &str = "KANBUS_DISCOVERY_DOCUMENT";

const SECURE_URL_FIELDS: [&str; 6] = [
    "api_endpoint",
    "issuer",
    "oauth_domain",
    "token_endpoint",
    "broker_endpoint",
    "remote_callback_uri",
];
const TEXT_FIELDS: [&str; 2] = ["client_id", "callback_uri"];

/// A validated discovery document.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryDocument {
    document: Value,
}

impl DiscoveryDocument {
    /// Parse and validate the document; every endpoint must be an https URL, the app
    /// client id and loopback callback must be present, and tenant mode must be known.
    pub fn parse(text: &str) -> Result<Self, String> {
        let document: Value = serde_json::from_str(text)
            .map_err(|error| format!("{DISCOVERY_VARIABLE} is not valid JSON: {error}"))?;
        if document.get("protocol") != Some(&json!(1)) {
            return Err("The discovery document must declare protocol 1.".into());
        }
        for field in SECURE_URL_FIELDS {
            let value = document
                .get(field)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("The discovery document needs {field}."))?;
            if !value.starts_with("https://") {
                return Err(format!("The discovery document's {field} must be https."));
            }
        }
        for field in TEXT_FIELDS {
            if document
                .get(field)
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
            {
                return Err(format!("The discovery document needs {field}."));
            }
        }
        match document.get("tenant_mode").and_then(Value::as_str) {
            Some("multi") => {}
            Some("single")
                if document
                    .get("default_tenant")
                    .and_then(Value::as_str)
                    .is_some_and(|tenant| !tenant.is_empty()) => {}
            _ => return Err("tenant_mode must be multi, or single with a default_tenant.".into()),
        }
        Ok(Self { document })
    }

    /// Read the document from the environment; absent means this deployment has no sign-in.
    pub fn from_environment() -> Result<Option<Self>, String> {
        std::env::var(DISCOVERY_VARIABLE)
            .ok()
            .map(|text| Self::parse(&text))
            .transpose()
    }

    /// Answer an API Gateway request for the document, or `None` when the request is for
    /// anything else.
    pub fn respond(configured: Option<&Self>, event: &Value) -> Option<Value> {
        if event.get("rawPath").and_then(Value::as_str) != Some(DISCOVERY_PATH) {
            return None;
        }
        let method = event
            .pointer("/requestContext/http/method")
            .and_then(Value::as_str);
        if method != Some("GET") {
            return Some(api_gateway_response(
                405,
                json!({"error":"method_not_allowed","message":"Use GET."}),
            ));
        }
        Some(match configured {
            Some(document) => {
                let mut response = api_gateway_response(200, document.document.clone());
                response["headers"]["cache-control"] = json!("public, max-age=300");
                response
            }
            None => api_gateway_response(
                404,
                json!({"error":"not_found","message":"This deployment has no sign-in."}),
            ),
        })
    }
}
