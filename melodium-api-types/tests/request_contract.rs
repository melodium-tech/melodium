//! The full request Mélodium sends to start a run, as `work-mel` writes it.
//!
//! `fixtures/request.json` is a copy of `libs/work-mel/tests/fixtures/request.json`, so the types
//! of this crate and the ones of `work-mel` cannot drift apart unnoticed.

use melodium_api_types::{
    Arch, ExecutionRunModeRequest, ExecutionRunRequest, Gpu, Os, OsFamily, System, SystemRequest,
};

const FIXTURE: &str = include_str!("fixtures/request.json");

fn request() -> ExecutionRunRequest {
    serde_json::from_str(FIXTURE).unwrap()
}

#[test]
fn fixture_deserializes() {
    let request = request();

    assert_eq!(request.edition, None);
    assert_eq!(request.arch, Some(Arch::Arm64));
    assert_eq!(
        request.system.0,
        Some(System::Os(Os {
            family: OsFamily::Linux,
            distribution: Some("nixos".to_string()),
            version: Some("25.05".to_string()),
        }))
    );
    assert!(matches!(
        request.mode,
        ExecutionRunModeRequest::DistributionSecretKey { .. }
    ));
    assert_eq!(request.tags, vec!["ci", "nightly"]);
    assert_eq!(request.containers[0].arch, Some(Arch::Arm64));
    assert_eq!(request.service_containers[0].arch, None);
    assert_eq!(
        request.containers[0].pull_secret_name.as_deref(),
        Some("registry/example")
    );
    assert_eq!(
        request.service_containers[0]
            .secret_env
            .get("POSTGRES_PASSWORD")
            .map(String::as_str),
        Some("ci/database-password")
    );
}

/// Secret references are omitted when unset, as engines before them send none.
#[test]
fn secret_references_omitted_when_unset() {
    let mut request = request();
    request.containers[0].pull_secret_name = None;
    request.service_containers[0].secret_env.clear();

    let json = serde_json::to_value(&request).unwrap();
    assert!(json["containers"][0].get("pull_secret_name").is_none());
    assert!(json["service_containers"][0].get("secret_env").is_none());

    let back: ExecutionRunRequest = serde_json::from_value(json).unwrap();
    assert!(back.service_containers[0].secret_env.is_empty());
}

#[test]
fn fixture_roundtrips() {
    let expected: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();

    assert_eq!(serde_json::to_value(request()).unwrap(), expected);
}

#[test]
fn image_serialization() {
    let mut request = request();
    request.system = SystemRequest(Some(System::Image("nixos-ci".to_string())));

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["image"], "nixos-ci");
    assert!(json.get("os").is_none());
    assert!(json.get("system").is_none());
}

#[test]
fn system_omitted_when_unset() {
    let mut request = request();
    request.system = SystemRequest(None);

    let json = serde_json::to_value(&request).unwrap();
    assert!(json.get("os").is_none());
    assert!(json.get("image").is_none());
}

#[test]
fn os_and_image_together_refused() {
    let mut json: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    json["image"] = serde_json::json!("nixos-ci");
    assert!(serde_json::from_value::<ExecutionRunRequest>(json).is_err());
}

/// Engines from before the worker needs send neither system nor GPU, and always give container architectures.
#[test]
fn request_without_needs() {
    let mut json: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    json.as_object_mut().unwrap().remove("os");
    json.as_object_mut().unwrap().remove("gpu");
    json["containers"][0].as_object_mut().unwrap().remove("gpu");
    json["edition"] = serde_json::json!("scratch");
    json["service_containers"][0]["arch"] = serde_json::json!("amd64");

    let request: ExecutionRunRequest = serde_json::from_value(json).unwrap();
    assert_eq!(request.system, SystemRequest(None));
    assert_eq!(request.gpu, None);
    assert_eq!(request.containers[0].gpu, None);
    assert_eq!(request.service_containers[0].arch, Some(Arch::Amd64));
}

#[test]
fn gpu_needs() {
    let request = request();
    assert_eq!(
        request.gpu,
        Some(Gpu {
            count: 1,
            vendor: Some("nvidia".to_string()),
            model: Some("L4".to_string()),
            memory: Some(24000),
        })
    );
    assert_eq!(
        request.containers[0].gpu,
        Some(Gpu {
            count: 2,
            vendor: None,
            model: Some("L4".to_string()),
            memory: None,
        })
    );
    assert_eq!(request.service_containers[0].gpu, None);
}

/// GPU needs are omitted when unset, as engines before them send none.
#[test]
fn gpu_needs_omitted_when_unset() {
    let mut request = request();
    request.gpu = None;
    request.containers[0].gpu = None;

    let json = serde_json::to_value(&request).unwrap();
    assert!(json.get("gpu").is_none());
    assert!(json["containers"][0].get("gpu").is_none());
    assert!(json["service_containers"][0].get("gpu").is_none());
}
