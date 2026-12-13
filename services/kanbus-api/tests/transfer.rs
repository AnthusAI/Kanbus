//! Executable examples for the import, export and rebuild scenarios in
//! features/writable_api.feature.

use base64::{engine::general_purpose::STANDARD, Engine};
use kanbus_api::{Api, ApiRequest, BoardLifecycle, Grant, Principal, ProjectGrant};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::Arc};
use tempfile::TempDir;
use virtuus_store::{FileStore, JournaledStore, MemoryCatalog};

fn cloud() -> (TempDir, Api) {
    let directory = tempfile::tempdir().unwrap();
    let objects = Arc::new(FileStore::new(directory.path()).unwrap());
    let catalog = Arc::new(MemoryCatalog::default());
    let store = JournaledStore::new(objects.clone(), catalog.clone());
    let lifecycle = BoardLifecycle::new(30, objects.clone()).unwrap();
    let api = Api::new(store, objects, lifecycle)
        .unwrap()
        .with_catalog(catalog);
    (directory, api)
}

fn operator(provision: bool) -> Principal {
    Principal {
        actor: "operator".into(),
        grants: vec![Grant {
            tenant: "acme".into(),
            project: ProjectGrant::AllInTenant,
        }],
        provision,
        delegate_actor: false,
        identity: None,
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

async fn provision(api: &Api, project: &str) {
    api.handle(call(
        &operator(true),
        "PUT",
        &format!("/acme/{project}/api/config"),
        json!(null),
    ))
    .await
    .unwrap();
}

async fn create_issue(api: &Api, project: &str, title: &str) -> Value {
    api.handle(call(
        &operator(false),
        "POST",
        &format!("/acme/{project}/api/issues"),
        json!({"type":"task","title":title}),
    ))
    .await
    .unwrap()
    .body
}

async fn export_all(api: &Api, project: &str) -> Vec<Value> {
    let mut objects = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut request = call(
            &operator(true),
            "GET",
            &format!("/acme/{project}/api/board/export"),
            json!(null),
        );
        if let Some(cursor) = &cursor {
            request.query.insert("cursor".into(), cursor.clone());
        }
        let page = api.handle(request).await.unwrap();
        objects.extend(page.body["objects"].as_array().unwrap().clone());
        cursor = page.body["next_cursor"].as_str().map(str::to_string);
        if cursor.is_none() {
            return objects;
        }
    }
}

fn import_request(project: &str, objects: &[Value], dry_run: bool) -> ApiRequest {
    call(
        &operator(true),
        "POST",
        &format!("/acme/{project}/api/board/import"),
        json!({"objects": objects, "dry_run": dry_run}),
    )
}

async fn import_all(api: &Api, project: &str, objects: &[Value]) -> Value {
    let configuration: Vec<Value> = objects
        .iter()
        .filter(|object| object["path"] == ".kanbus.yml")
        .cloned()
        .collect();
    api.handle(import_request(project, &configuration, false))
        .await
        .unwrap();
    let mut created = 0;
    let mut unchanged = 0;
    for chunk in objects.chunks(50) {
        let response = api
            .handle(import_request(project, chunk, false))
            .await
            .unwrap();
        created += response.body["created"].as_u64().unwrap();
        unchanged += response.body["unchanged"].as_u64().unwrap();
    }
    json!({"created":created,"unchanged":unchanged})
}

async fn rebuild(api: &Api, project: &str, route: &str) {
    let mut cursor = json!(null);
    loop {
        let response = api
            .handle(call(
                &operator(true),
                "POST",
                &format!("/acme/{project}/api/board/{route}/rebuild"),
                json!({"cursor": cursor}),
            ))
            .await
            .unwrap();
        if response.body["complete"] == true {
            return;
        }
        cursor = response.body["next_cursor"].clone();
    }
}

async fn listed_ids(api: &Api, project: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut request = call(
            &operator(false),
            "GET",
            &format!("/acme/{project}/api/issues"),
            json!(null),
        );
        request.query.insert("sort".into(), "id".into());
        if let Some(cursor) = &cursor {
            request.query.insert("cursor".into(), cursor.clone());
        }
        let page = api.handle(request).await.unwrap();
        for entry in page.body["issues"].as_array().unwrap() {
            ids.push(entry["issue"]["id"].as_str().unwrap().to_string());
        }
        cursor = page.body["next_cursor"].as_str().map(str::to_string);
        if cursor.is_none() {
            return ids;
        }
    }
}

fn encode(path: &str, bytes: &[u8]) -> Value {
    json!({
        "path": path,
        "sha256": format!("{:x}", Sha256::digest(bytes)),
        "content": STANDARD.encode(bytes),
    })
}

#[tokio::test]
async fn a_board_round_trips_through_export_and_import_without_changing_bytes() {
    let (_directory, api) = cloud();
    provision(&api, "source").await;
    let parent = create_issue(&api, "source", "Parent").await;
    let parent_id = parent["issue"]["id"].as_str().unwrap().to_string();
    api.handle(call(
        &operator(false),
        "POST",
        "/acme/source/api/issues",
        json!({"type":"sub-task","title":"Child","parent":parent_id}),
    ))
    .await
    .unwrap();
    api.handle(call(
        &operator(false),
        "POST",
        &format!("/acme/source/api/issues/{parent_id}/comments"),
        json!({"text":"first"}),
    ))
    .await
    .err();
    let exported = export_all(&api, "source").await;
    assert!(exported
        .iter()
        .any(|object| object["path"] == ".kanbus.yml"));
    assert!(exported
        .iter()
        .all(|object| !object["path"].as_str().unwrap().contains("_virtuus")));
    let imported = import_all(&api, "destination", &exported).await;
    assert_eq!(imported["created"], exported.len() as u64 - 1);
    assert_eq!(export_all(&api, "destination").await, exported);
    let repeat = import_all(&api, "destination", &exported).await;
    assert_eq!(repeat["created"], 0);
    assert_eq!(repeat["unchanged"], exported.len() as u64);
}

#[tokio::test]
async fn conflicting_corrupt_and_foreign_objects_publish_nothing() {
    let (_directory, api) = cloud();
    provision(&api, "source").await;
    create_issue(&api, "source", "One").await;
    let exported = export_all(&api, "source").await;
    import_all(&api, "destination", &exported).await;
    let issue = exported
        .iter()
        .find(|object| object["path"].as_str().unwrap().contains("/issues/"))
        .unwrap();
    let mut changed: Value =
        serde_json::from_slice(&STANDARD.decode(issue["content"].as_str().unwrap()).unwrap())
            .unwrap();
    changed["title"] = json!("Different");
    let path = issue["path"].as_str().unwrap();
    let conflicting = encode(path, &serde_json::to_vec_pretty(&changed).unwrap());
    let fresh_path = path.replace(changed["id"].as_str().unwrap(), "kanbus-new-one");
    let mut fresh = changed.clone();
    fresh["id"] = json!("kanbus-new-one");
    let fresh_object = encode(&fresh_path, &serde_json::to_vec_pretty(&fresh).unwrap());
    let error = api
        .handle(import_request(
            "destination",
            &[fresh_object.clone(), conflicting],
            false,
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(error.code, "import_conflict");
    assert_eq!(export_all(&api, "destination").await, exported);

    let mut corrupt = fresh_object.clone();
    corrupt["sha256"] = json!("0".repeat(64));
    assert_eq!(
        api.handle(import_request("destination", &[corrupt], false))
            .await
            .err()
            .unwrap()
            .code,
        "hash_mismatch"
    );
    let foreign = encode("project/secrets/x.json", b"{}");
    assert_eq!(
        api.handle(import_request("destination", &[foreign], false))
            .await
            .err()
            .unwrap()
            .code,
        "path_not_importable"
    );
    let dry = api
        .handle(import_request("destination", &[fresh_object], true))
        .await
        .unwrap();
    assert_eq!(dry.body["created"], 1);
    assert_eq!(export_all(&api, "destination").await, exported);
    let unprivileged = api
        .handle(call(
            &operator(false),
            "POST",
            "/acme/destination/api/board/import",
            json!({"objects": []}),
        ))
        .await
        .err()
        .unwrap();
    assert_eq!(unprivileged.status, 403);
}

#[tokio::test]
async fn issues_need_their_board_configuration_first() {
    let (_directory, api) = cloud();
    provision(&api, "source").await;
    create_issue(&api, "source", "One").await;
    let exported = export_all(&api, "source").await;
    let issues: Vec<Value> = exported
        .into_iter()
        .filter(|object| object["path"] != ".kanbus.yml")
        .collect();
    let error = api
        .handle(import_request("destination", &issues, false))
        .await
        .err()
        .unwrap();
    assert_eq!(error.code, "configuration_required");
}

#[tokio::test]
async fn rebuilds_restore_queries_and_relations_and_never_touch_other_boards() {
    let (_directory, api) = cloud();
    provision(&api, "source").await;
    provision(&api, "bystander").await;
    let parent = create_issue(&api, "source", "Parent").await;
    let parent_id = parent["issue"]["id"].as_str().unwrap().to_string();
    api.handle(call(
        &operator(false),
        "POST",
        "/acme/source/api/issues",
        json!({"type":"sub-task","title":"Child","parent":parent_id}),
    ))
    .await
    .unwrap();
    create_issue(&api, "bystander", "Untouched").await;
    let bystander_before = export_all(&api, "bystander").await;
    let exported = export_all(&api, "source").await;
    import_all(&api, "destination", &exported).await;
    assert!(listed_ids(&api, "destination").await.is_empty());

    rebuild(&api, "destination", "catalog").await;
    let ids = listed_ids(&api, "destination").await;
    assert_eq!(ids.len(), 2);
    rebuild(&api, "destination", "catalog").await;
    assert_eq!(listed_ids(&api, "destination").await, ids);

    let current = api
        .handle(call(
            &operator(false),
            "GET",
            &format!("/acme/destination/api/issues/{parent_id}"),
            json!(null),
        ))
        .await
        .unwrap();
    let revision: String = current.body["revision"].as_str().unwrap().into();
    let delete_request = || {
        let mut delete = call(
            &operator(false),
            "DELETE",
            &format!("/acme/destination/api/issues/{parent_id}"),
            json!(null),
        );
        delete.headers.insert("if-match".into(), revision.clone());
        delete
    };
    let blocked = api.handle(delete_request()).await.err().unwrap();
    assert_eq!(blocked.code, "relations_index_not_built");
    rebuild(&api, "destination", "relations").await;
    assert_eq!(
        api.handle(delete_request()).await.err().unwrap().code,
        "issue_has_children"
    );
    assert_eq!(export_all(&api, "bystander").await, bystander_before);
    assert_eq!(listed_ids(&api, "bystander").await.len(), 1);
}

#[tokio::test]
async fn catalog_rebuild_removes_cards_whose_issue_file_is_gone() {
    let (directory, api) = cloud();
    provision(&api, "board").await;
    let kept = create_issue(&api, "board", "Kept").await;
    let removed = create_issue(&api, "board", "Removed").await;
    let removed_id = removed["issue"]["id"].as_str().unwrap();
    std::fs::remove_file(
        directory
            .path()
            .join(format!("acme/board/project/issues/{removed_id}.json")),
    )
    .unwrap();
    rebuild(&api, "board", "catalog").await;
    assert_eq!(
        listed_ids(&api, "board").await,
        vec![kept["issue"]["id"].as_str().unwrap().to_string()]
    );
}
