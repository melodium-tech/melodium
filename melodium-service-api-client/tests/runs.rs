//! The calls on runs, groups, reports and artifacts, as the API names them.

use melodium_service_api_types::*;

mod common;
use common::{client, stand_in};

#[tokio::test]
async fn the_calls_on_runs_have_the_names_of_the_service() {
    let (address, seen) = stand_in("{}");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let (run, group, artifact, organization) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );

    let _ = api.execution_run(&run).await;
    let _ = api.execution_run_errors(&run).await;
    let _ = api.execution_group_runs(&group).await;
    let _ = api.execution_report_run_program_dump(&run).await;
    let _ = api.run_artifacts(&run).await;
    let _ = api.group_artifacts(&group).await;
    let _ = api
        .artifact_update(&run, &artifact, &ArtifactUpdateRequest::default())
        .await;
    let _ = api.artifact_lock(&run, &artifact).await;
    let _ = api.artifact_remove(&run, &artifact).await;
    let _ = api
        .organization_artifacts(&organization, &Default::default())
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
        ("GET", format!("/runs/{run}")),
        ("GET", format!("/runs/{run}/errors")),
        ("GET", format!("/groups/{group}/runs")),
        ("GET", format!("/runs/{run}/program-dump")),
        ("GET", format!("/runs/{run}/artifacts")),
        ("GET", format!("/groups/{group}/artifacts")),
        ("PATCH", format!("/runs/{run}/artifacts/{artifact}")),
        ("POST", format!("/runs/{run}/artifacts/{artifact}/lock")),
        ("DELETE", format!("/runs/{run}/artifacts/{artifact}")),
        ("GET", format!("/organizations/{organization}/artifacts")),
    ];
    assert_eq!(seen.len(), expected.len(), "{seen:?}");
    for (got, want) in seen.iter().zip(expected.iter()) {
        assert_eq!((got.0.as_str(), got.1.as_str()), (want.0, want.1.as_str()));
    }
}

#[tokio::test]
async fn the_tokens_of_runs_are_made_listed_and_revoked_by_organization() {
    let (address, seen) = stand_in("{}");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let (organization, token) = (Uuid::new_v4(), Uuid::new_v4());

    let _ = api.execution_run_token_list(&organization).await;
    let _ = api.execution_run_token_revoke(&token).await;

    let seen = seen.lock().unwrap();
    assert_eq!(
        (seen[0].method.as_str(), seen[0].path.as_str()),
        (
            "GET",
            format!("/organizations/{organization}/run-tokens").as_str()
        )
    );
    assert_eq!(
        (seen[1].method.as_str(), seen[1].path.as_str()),
        ("DELETE", format!("/run-tokens/{token}").as_str())
    );
}
