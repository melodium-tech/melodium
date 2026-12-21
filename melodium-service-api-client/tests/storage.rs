//! The calls on secrets, storage backends, caches and artifact tokens, as the API names them.

use melodium_service_api_types::*;

mod common;
use common::{client, stand_in};

#[tokio::test]
async fn secrets_and_storage_are_changed_with_the_methods_that_say_what_they_do() {
    let (address, seen) = stand_in("{}");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let (organization, secret, backend, scope, cache, token) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );

    let _ = api.secrets(&organization).await;
    let _ = api
        .secret_update(
            &organization,
            &secret,
            &SecretUpdateRequest {
                description: Some("db".to_string()),
                allow_public_runs: None,
            },
        )
        .await;
    let _ = api.secret_remove(&organization, &secret).await;
    let _ = api
        .storage_backend_update(
            &organization,
            &backend,
            &StorageBackendUpdateRequest {
                name: Some("bucket".to_string()),
                role: None,
                manage_cors: None,
                credentials: None,
            },
        )
        .await;
    let _ = api
        .cache_scope_update(
            &organization,
            &scope,
            &CacheScopeUpdateRequest {
                description: None,
                readable_without_scope: false,
            },
        )
        .await;
    let _ = api.cache_remove(&organization, &cache).await;
    let _ = api.artifact_token_revoke(&organization, &token).await;

    let seen: Vec<(String, String)> = seen
        .lock()
        .unwrap()
        .iter()
        .map(|s| (s.method.clone(), s.path.clone()))
        .collect();
    let org = format!("/organizations/{organization}");
    let expected = [
        ("GET", format!("{org}/secrets")),
        ("PATCH", format!("{org}/secrets/{secret}")),
        ("DELETE", format!("{org}/secrets/{secret}")),
        ("PATCH", format!("{org}/storage-backends/{backend}")),
        ("PUT", format!("{org}/cache-scopes/{scope}")),
        ("DELETE", format!("{org}/caches/{cache}")),
        ("DELETE", format!("{org}/artifact-tokens/{token}")),
    ];
    assert_eq!(seen.len(), expected.len(), "{seen:?}");
    for (got, want) in seen.iter().zip(expected.iter()) {
        assert_eq!((got.0.as_str(), got.1.as_str()), (want.0, want.1.as_str()));
    }
}
