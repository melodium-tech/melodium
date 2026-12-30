//! The client against a local stand-in for the API, which records what it receives.

use melodium_service_api_client::ApiError;
use melodium_service_api_types::*;

mod common;
use common::{client, stand_in};

#[tokio::test]
async fn signing_in_gives_the_token_to_the_next_calls_and_signing_out_takes_it_back() {
    let accepted = r#"{"accepted":{"token":"cad_u_session","expiration":"2026-12-21T10:00:00Z"}}"#;
    let (address, seen) = stand_in(accepted);
    let api = client(&address);

    let answer = api
        .auth_password(&PasswordAuthentication {
            email: "me@example.org".to_string(),
            password: "secret".to_string(),
        })
        .await
        .unwrap();
    assert!(matches!(answer, AuthenticationResponse::Accepted { .. }));

    let _ = api.user_me().await;
    let _ = api.auth_logout().await;
    assert!(matches!(
        api.user_me().await,
        Err(ApiError::NotAuthenticated)
    ));

    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 3, "{seen:?}");
    assert_eq!(
        (seen[0].method.as_str(), seen[0].path.as_str()),
        ("POST", "/auth/password")
    );
    assert_eq!(
        seen[1].authorization.as_deref(),
        Some("Bearer cad_u_session")
    );
    assert_eq!(
        (seen[2].method.as_str(), seen[2].path.as_str()),
        ("POST", "/auth/logout")
    );
}

#[tokio::test]
async fn the_calls_of_an_organization_have_the_names_of_the_service() {
    let (address, seen) = stand_in("{}");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let (organization, user) = (Uuid::new_v4(), Uuid::new_v4());

    let _ = api
        .organization_list(&ListRequest {
            offset: None,
            limit: None,
        })
        .await;
    let _ = api.organization(&organization).await;
    let _ = api.organization_users(&organization).await;
    let _ = api
        .organization_member_role(
            &organization,
            &user,
            &MemberRoleChange {
                role: MemberRole::Operator,
            },
        )
        .await;
    let _ = api.organization_member_remove(&organization, &user).await;
    let _ = api.user_me().await;
    let _ = api.user_organizations().await;

    let seen: Vec<(String, String)> = seen
        .lock()
        .unwrap()
        .iter()
        .map(|s| (s.method.clone(), s.path.clone()))
        .collect();
    let expected = [
        ("GET", "/organizations".to_string()),
        ("GET", format!("/organizations/{organization}")),
        ("GET", format!("/organizations/{organization}/members")),
        (
            "PUT",
            format!("/organizations/{organization}/members/{user}/role"),
        ),
        (
            "DELETE",
            format!("/organizations/{organization}/members/{user}"),
        ),
        ("GET", "/users/me".to_string()),
        ("GET", "/users/me/organizations".to_string()),
    ];
    for (got, want) in seen.iter().zip(expected.iter()) {
        assert_eq!((got.0.as_str(), got.1.as_str()), (want.0, want.1.as_str()));
    }
    assert_eq!(seen.len(), expected.len());
}
