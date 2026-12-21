use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct RenderGrant {
    /// The grant, also its subdomain.
    pub id: String,
    pub run_id: Uuid,
    /// `https://{grant}.{render domain}/`; a render shows at `{url}{artifact name}`, which leads
    /// to its entrypoint.
    pub url: String,
    /// The origin renders of this grant run at, the only one whose messages the page accepts.
    pub origin: String,
    /// Ask for a new grant afterwards.
    pub expire_date: DateTime,
    /// Only the run's public artifacts.
    pub public_only: bool,
}
