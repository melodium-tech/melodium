//! The client against a local stand-in for the API, which records what it receives.

use melodium_service_api_client::{Api, ApiError, HttpClient};
use melodium_service_api_types::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    authorization: Option<String>,
}

/// Answers every request with `body`, and gives the address and what was received.
fn stand_in(body: &str) -> (String, Arc<Mutex<Vec<Seen>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (record, body) = (seen.clone(), body.to_string());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut raw = Vec::new();
            let mut chunk = [0u8; 4096];
            let (head_end, length) = loop {
                let read = stream.read(&mut chunk).unwrap();
                raw.extend_from_slice(&chunk[..read]);
                if let Some(end) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&raw[..end]).to_lowercase();
                    let length = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length: "))
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    break (end + 4, length);
                }
            };
            while raw.len() < head_end + length {
                let read = stream.read(&mut chunk).unwrap();
                raw.extend_from_slice(&chunk[..read]);
            }
            let head = String::from_utf8_lossy(&raw[..head_end]).to_string();
            let mut lines = head.lines();
            let mut first = lines.next().unwrap().split(' ');
            let (method, path) = (first.next().unwrap(), first.next().unwrap());
            let authorization = lines.find_map(|l| {
                l.to_lowercase()
                    .starts_with("authorization: ")
                    .then(|| l["authorization: ".len()..].to_string())
            });
            record.lock().unwrap().push(Seen {
                method: method.to_string(),
                path: path.to_string(),
                authorization,
            });
            let answer = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(answer.as_bytes()).unwrap();
        }
    });
    (address, seen)
}

fn client(address: &str) -> Api {
    Api::new(HttpClient::new(), address)
}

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
