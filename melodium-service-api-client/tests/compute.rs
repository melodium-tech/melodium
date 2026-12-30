//! The calls on providers, spawn policies, image aliases and clusters, as the API names them.

use melodium_service_api_types::*;

mod common;
use common::{client, stand_in};

#[tokio::test]
async fn provider_keys_are_addressed_by_their_id_alone() {
    let (address, seen) = stand_in("{}");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let (organization, key) = (Uuid::new_v4(), Uuid::new_v4());

    let _ = api.provider_authentication_list(&organization).await;
    let _ = api.provider_authentication_delete(&key).await;
    let _ = api
        .provider_authentication_zones(
            &key,
            &ProviderAuthenticationZonesRequest {
                zones: vec!["fr-par-1".to_string()],
            },
        )
        .await;
    let _ = api
        .provider_zones(&ProviderZonesRequest { provider: None })
        .await;

    let seen: Vec<(String, String)> = seen
        .lock()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s.method.clone(),
                s.path.split('?').next().unwrap().to_string(),
            )
        })
        .collect();
    let expected = [
        (
            "GET",
            format!("/organizations/{organization}/provider-keys"),
        ),
        ("DELETE", format!("/provider-keys/{key}")),
        ("PATCH", format!("/provider-keys/{key}")),
        ("GET", "/provider-zones".to_string()),
    ];
    assert_eq!(seen.len(), expected.len(), "{seen:?}");
    for (got, want) in seen.iter().zip(expected.iter()) {
        assert_eq!((got.0.as_str(), got.1.as_str()), (want.0, want.1.as_str()));
    }
}

#[tokio::test]
async fn policies_aliases_and_cluster_tokens_use_the_methods_that_say_what_they_do() {
    let (address, seen) = stand_in("{}");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let (organization, token) = (Uuid::new_v4(), Uuid::new_v4());

    let _ = api
        .spawn_policy_activate(&organization, &SpawnPolicyActivation { number: 3 })
        .await;
    let _ = api.spawn_policy_deactivate(&organization).await;
    let _ = api
        .set_image_alias(
            &organization,
            "ubuntu",
            "scaleway",
            &ImageAliasRequest {
                reference: "ubuntu_noble".to_string(),
                boot: ImageAliasBoot::CloudInit,
            },
        )
        .await;
    let _ = api
        .remove_image_alias(&organization, "ubuntu", "scaleway")
        .await;
    let _ = api.execution_cluster_token_list(&organization).await;
    let _ = api.execution_cluster_token_revoke(&token).await;

    let seen: Vec<(String, String)> = seen
        .lock()
        .unwrap()
        .iter()
        .map(|s| (s.method.clone(), s.path.clone()))
        .collect();
    let expected = [
        (
            "PUT",
            format!("/organizations/{organization}/spawn-policy/active"),
        ),
        (
            "DELETE",
            format!("/organizations/{organization}/spawn-policy/active"),
        ),
        (
            "PUT",
            format!("/organizations/{organization}/image-aliases/ubuntu/scaleway"),
        ),
        (
            "DELETE",
            format!("/organizations/{organization}/image-aliases/ubuntu/scaleway"),
        ),
        (
            "GET",
            format!("/organizations/{organization}/cluster-tokens"),
        ),
        ("DELETE", format!("/cluster-tokens/{token}")),
    ];
    assert_eq!(seen.len(), expected.len(), "{seen:?}");
    for (got, want) in seen.iter().zip(expected.iter()) {
        assert_eq!((got.0.as_str(), got.1.as_str()), (want.0, want.1.as_str()));
    }
}
