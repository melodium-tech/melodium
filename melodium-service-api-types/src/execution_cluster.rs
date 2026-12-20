use crate::{DateTime, ListRequest, ServiceMode, Uuid};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionClusterList {
    pub list: Vec<SimpleExecutionCluster>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionClusterListOrganizationRequest {
    pub organization_id: Uuid,
    pub options: ListRequest,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SimpleExecutionCluster {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub removal_reason: Option<ExecutionClusterRemovalReason>,
    pub usable: bool,
    pub addition_date: DateTime,
    pub region: String,
    pub zone: String,
    pub provider: String,
    pub service_mode: ServiceMode,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct DetailedExecutionCluster {
    pub id: Uuid,
    pub addresses: Vec<IpAddr>,
    pub port: u16,
    pub controler_version: String,
    pub key: Uuid,
    pub region: String,
    pub zone: String,
    pub provider: String,
    pub pools: Option<Vec<ExecutionPool>>,
    pub addition_date: DateTime,
    pub removal_date: Option<DateTime>,
    pub last_check_date: DateTime,
    pub removal_reason: Option<ExecutionClusterRemovalReason>,
    pub organization_id: Uuid,
    pub usable: bool,
    pub service_mode: ServiceMode,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionClusterRemovalReason {
    Deregistered,
    Unreachable,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionPool {
    pub id: Uuid,
    pub node_provider: String,
    pub node_name: String,
    pub node_disk: u64,
    pub max_nodes: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionClusterAuthenticationToken {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub user_id: Uuid,
    pub service_mode: ServiceMode,
    pub setup_date: DateTime,
    pub end_date: Option<DateTime>,
    pub expire_date: DateTime,
    pub name: String,
    pub description: Option<String>,
    /// Its prefix and last 4 characters, e.g. `cad_r_...k3Pz`, to recognize it.
    #[serde(default)]
    pub token_hint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewExecutionClusterAuthenticationToken {
    pub organization_id: Uuid,
    pub service_mode: ServiceMode,
    pub expire_date: DateTime,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewExecutionClusterAuthenticationTokenResponse {
    pub detail: ExecutionClusterAuthenticationToken,
    pub token: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionClusterAuthenticationTokenList {
    pub list: Vec<ExecutionClusterAuthenticationToken>,
}
