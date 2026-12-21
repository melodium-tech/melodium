//! The calls on plans, billing, limits and consumption, as the API names them.

use melodium_service_api_types::*;

mod common;
use common::{client, stand_in};

#[tokio::test]
async fn plans_coupons_and_consumption_have_the_names_of_the_service() {
    let (address, seen) = stand_in("{}");
    let api = client(&address);
    api.set_token("t").await.unwrap();
    let (organization, run, group) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

    let _ = api.plan_suggestion(&organization).await;
    let _ = api
        .coupon_redeem(
            &organization,
            &CouponRedemptionRequest {
                code: "TRIAL".to_string(),
            },
        )
        .await;
    let _ = api.organization_limits(&organization).await;
    let _ = api.run_consumption(&run).await;
    let _ = api.group_consumption(&group).await;
    let _ = api
        .organization_consumption(&organization, &OrganizationConsumptionRequest::default())
        .await;
    let _ = api.organization_live_consumption(&organization).await;
    let _ = api.organization_recommendations(&organization).await;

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
    let org = format!("/organizations/{organization}");
    let expected = [
        ("GET", format!("{org}/plan-suggestions")),
        ("POST", format!("{org}/coupon-redemptions")),
        ("GET", format!("{org}/limits")),
        ("GET", format!("/runs/{run}/consumption")),
        ("GET", format!("/groups/{group}/consumption")),
        ("GET", format!("{org}/consumption")),
        ("GET", format!("{org}/consumption/live")),
        ("GET", format!("{org}/recommendations")),
    ];
    assert_eq!(seen.len(), expected.len(), "{seen:?}");
    for (got, want) in seen.iter().zip(expected.iter()) {
        assert_eq!((got.0.as_str(), got.1.as_str()), (want.0, want.1.as_str()));
    }
}
