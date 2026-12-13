//! Executable examples for the membership scenarios in features/writable_api.feature.

use kanbus_api::{Api, ApiRequest, BoardLifecycle, Identity, Memberships, Principal};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::Arc};
use tempfile::TempDir;
use virtuus_store::{FileStore, JournaledStore, MemoryCatalog};

fn cloud() -> (TempDir, Api) {
    let directory = tempfile::tempdir().unwrap();
    let objects = Arc::new(FileStore::new(directory.path()).unwrap());
    let store = JournaledStore::new(objects.clone(), Arc::new(MemoryCatalog::default()));
    let lifecycle = BoardLifecycle::new(30, objects.clone()).unwrap();
    let api = Api::new(store, objects.clone(), lifecycle)
        .unwrap()
        .with_memberships(Memberships::new(objects, vec!["operator@anth.us".into()]));
    (directory, api)
}

fn person(subject: &str, email: &str) -> Principal {
    Principal {
        actor: subject.into(),
        grants: Vec::new(),
        provision: false,
        delegate_actor: false,
        identity: Some(Identity {
            subject: subject.into(),
            email: Some(email.into()),
        }),
    }
}

fn call(principal: &Principal, method: &str, path: &str, body: Value) -> ApiRequest {
    ApiRequest {
        method: method.into(),
        path: path.into(),
        query: BTreeMap::new(),
        headers: BTreeMap::from([("x-operation-id".into(), uuid::Uuid::new_v4().to_string())]),
        body,
        principal: principal.clone(),
    }
}

fn board_configuration() -> Value {
    let mut configuration = kanbus::config::default_project_configuration();
    configuration.project_key = "crm".into();
    json!({"configuration": serde_yaml::to_string(&configuration).unwrap()})
}

async fn create_tenant_with_board(api: &Api) -> (Principal, Principal) {
    let operator = person("op-1", "operator@anth.us");
    api.handle(call(
        &operator,
        "POST",
        "/api/tenants",
        json!({"tenant":"acme","owner_email":"Owner@Acme.test"}),
    ))
    .await
    .unwrap();
    let owner = person("sub-owner", "owner@acme.test");
    let created = api
        .handle(call(
            &owner,
            "PUT",
            "/acme/crm/api/config",
            board_configuration(),
        ))
        .await
        .unwrap();
    assert_eq!(created.status, 201);
    (operator, owner)
}

#[tokio::test]
async fn only_operators_create_tenants_and_a_tenant_owner_creates_boards_with_a_key() {
    let (_directory, api) = cloud();
    let stranger = person("sub-x", "x@elsewhere.test");
    let refused = api
        .handle(call(
            &stranger,
            "POST",
            "/api/tenants",
            json!({"tenant":"acme","owner_email":"x@elsewhere.test"}),
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(refused.status, 403);
    let (operator, owner) = create_tenant_with_board(&api).await;
    let duplicate = api
        .handle(call(
            &operator,
            "POST",
            "/api/tenants",
            json!({"tenant":"acme","owner_email":"other@acme.test"}),
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(duplicate.code, "tenant_exists");
    let without_key = api
        .handle(call(&owner, "PUT", "/acme/second/api/config", json!(null)))
        .await
        .err()
        .unwrap();
    assert_eq!(without_key.code, "project_key_required");
    let outsider_board = api
        .handle(call(
            &owner,
            "PUT",
            "/other/crm/api/config",
            board_configuration(),
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(outsider_board.status, 403);
    let operator_has_no_board_access = api
        .handle(call(&operator, "GET", "/acme/crm/api/issues", json!(null)))
        .await
        .err()
        .unwrap();
    assert_eq!(operator_has_no_board_access.status, 403);
}

#[tokio::test]
async fn members_gain_and_lose_access_without_a_redeploy_and_roles_limit_writes() {
    let (_directory, api) = cloud();
    let (_operator, owner) = create_tenant_with_board(&api).await;
    let writer = person("sub-writer", "writer@acme.test");
    let reader = person("sub-reader", "reader@acme.test");
    let denied = api
        .handle(call(&writer, "GET", "/acme/crm/api/issues", json!(null)))
        .await
        .err()
        .unwrap();
    assert_eq!(denied.status, 403);
    for (email, role) in [
        ("writer@acme.test", "member"),
        ("reader@acme.test", "reader"),
    ] {
        api.handle(call(
            &owner,
            "PUT",
            &format!("/acme/crm/api/members/{email}"),
            json!({"role": role}),
        ))
        .await
        .unwrap();
    }
    let created = api
        .handle(call(
            &writer,
            "POST",
            "/acme/crm/api/issues",
            json!({"type":"task","title":"Shared"}),
        ))
        .await
        .unwrap();
    assert_eq!(created.body["issue"]["creator"], "writer");
    let seen = api
        .handle(call(&reader, "GET", "/acme/crm/api/issues", json!(null)))
        .await
        .unwrap();
    assert_eq!(seen.body["issues"].as_array().unwrap().len(), 1);
    let reader_write = api
        .handle(call(
            &reader,
            "POST",
            "/acme/crm/api/issues",
            json!({"type":"task","title":"Nope"}),
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(reader_write.status, 403);
    let writer_manages = api
        .handle(call(
            &writer,
            "PUT",
            "/acme/crm/api/members/someone@acme.test",
            json!({"role":"member"}),
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(writer_manages.status, 403);
    let listed = api
        .handle(call(&writer, "GET", "/acme/crm/api/members", json!(null)))
        .await
        .unwrap();
    assert_eq!(listed.body["members"].as_array().unwrap().len(), 2);
    api.handle(call(
        &owner,
        "DELETE",
        "/acme/crm/api/members/writer@acme.test",
        json!(null),
    ))
    .await
    .unwrap();
    let after_removal = api
        .handle(call(&writer, "GET", "/acme/crm/api/issues", json!(null)))
        .await
        .err()
        .unwrap();
    assert_eq!(after_removal.status, 403);
}

#[tokio::test]
async fn unverified_email_never_matches_and_the_last_board_owner_stays() {
    let (_directory, api) = cloud();
    let (_operator, owner) = create_tenant_with_board(&api).await;
    api.handle(call(
        &owner,
        "PUT",
        "/acme/crm/api/members/lead@acme.test",
        json!({"role":"board_owner","handle":"lead-person"}),
    ))
    .await
    .unwrap();
    let mut impostor = person("sub-lead", "lead@acme.test");
    impostor.identity.as_mut().unwrap().email = None;
    assert_eq!(
        api.handle(call(&impostor, "GET", "/acme/crm/api/issues", json!(null)))
            .await
            .err()
            .unwrap()
            .status,
        403
    );
    let lead = person("sub-lead", "lead@acme.test");
    let removal = api
        .handle(call(
            &lead,
            "DELETE",
            "/acme/crm/api/members/lead@acme.test",
            json!(null),
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(removal.code, "last_owner");
    let invalid_role = api
        .handle(call(
            &lead,
            "PUT",
            "/acme/crm/api/members/x@acme.test",
            json!({"role":"tenant_owner"}),
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(invalid_role.status, 400);
    let me = api
        .handle(call(&lead, "GET", "/api/me", json!(null)))
        .await
        .unwrap();
    assert_eq!(me.body["email"], "lead@acme.test");
}
