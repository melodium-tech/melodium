//! The calls on inventories, vulnerabilities and VEX, as the API names them.

use melodium_service_api_types::*;

mod common;
use common::{client, stand_in};

#[tokio::test]
async fn inventories_vulnerabilities_and_vex_have_the_names_of_the_service() {
    let (address, seen) = stand_in("{}");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let (organization, run, statement, flag) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );

    let _ = api.run_inventory(&run).await;
    let _ = api.vulnerability_sources().await;
    let _ = api.organization_vulnerability_policy(&organization).await;
    let _ = api
        .organization_vulnerability_policy_remove(&organization)
        .await;
    let _ = api.organization_vex_statements(&organization).await;
    let _ = api.organization_vex_revoke(&organization, &statement).await;
    let _ = api.organization_vex_export(&organization).await;
    let _ = api.organization_inventory_flags(&organization).await;
    let _ = api
        .organization_inventory_unflag(&organization, &flag)
        .await;
    let _ = api
        .organization_inventory_flag_incident(&organization, &flag)
        .await;

    let seen: Vec<(String, String)> = seen
        .lock()
        .unwrap()
        .iter()
        .map(|s| (s.method.clone(), s.path.clone()))
        .collect();
    let org = format!("/organizations/{organization}");
    let expected = [
        ("GET", format!("/runs/{run}/inventory")),
        ("GET", "/vulnerability-sources".to_string()),
        ("GET", format!("{org}/vulnerability-policy")),
        ("DELETE", format!("{org}/vulnerability-policy")),
        ("GET", format!("{org}/vex")),
        ("POST", format!("{org}/vex/{statement}/revoke")),
        ("GET", format!("{org}/vex.openvex.json")),
        ("GET", format!("{org}/compliance-flags")),
        ("DELETE", format!("{org}/compliance-flags/{flag}")),
        ("GET", format!("{org}/compliance-flags/{flag}/incident")),
    ];
    assert_eq!(seen.len(), expected.len(), "{seen:?}");
    for (got, want) in seen.iter().zip(expected.iter()) {
        assert_eq!((got.0.as_str(), got.1.as_str()), (want.0, want.1.as_str()));
    }
}
