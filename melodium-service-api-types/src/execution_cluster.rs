//! Clusters that execute runs, and their tokens.

use crate::{DateTime, ListRequest, ServiceMode, Uuid};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// Clusters, as `execution_cluster_list` and `execution_cluster_list_organization` give them.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionClusterList {
    /// The clusters.
    pub list: Vec<SimpleExecutionCluster>,
}

/// The clusters of an organization to list, with the page.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionClusterListOrganizationRequest {
    /// The organization.
    pub organization_id: Uuid,
    /// The page.
    pub options: ListRequest,
}

/// A cluster that executes runs, as listings give it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SimpleExecutionCluster {
    /// The id of the cluster.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Its description, absent when it has none.
    pub description: Option<String>,
    /// Why it was removed, absent while it is registered.
    pub removal_reason: Option<ExecutionClusterRemovalReason>,
    /// Whether runs can be sent to it.
    pub usable: bool,
    /// When it registered.
    pub addition_date: DateTime,
    /// The region it runs in.
    pub region: String,
    /// The zone it runs in.
    pub zone: String,
    /// The provider it runs at, as it registered.
    pub provider: String,
    /// Whether it is shared, dedicated or self-managed.
    pub service_mode: ServiceMode,
}

/// A cluster that executes runs, with how the API reaches it (`execution_cluster`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct DetailedExecutionCluster {
    /// The id of the cluster.
    pub id: Uuid,
    /// The addresses of its controller.
    pub addresses: Vec<IpAddr>,
    /// The port of its controller.
    pub port: u16,
    /// The version of its controller.
    pub controler_version: String,
    /// The key of the cluster, as it registered.
    pub key: Uuid,
    /// The region it runs in.
    pub region: String,
    /// The zone it runs in.
    pub zone: String,
    /// The provider it runs at, as it registered.
    pub provider: String,
    /// Its pools of nodes, absent when it gave none.
    pub pools: Option<Vec<ExecutionPool>>,
    /// When it registered.
    pub addition_date: DateTime,
    /// When it was removed, absent while it is registered.
    pub removal_date: Option<DateTime>,
    /// When the API last reached it.
    pub last_check_date: DateTime,
    /// Why it was removed, absent while it is registered.
    pub removal_reason: Option<ExecutionClusterRemovalReason>,
    /// The organization it belongs to.
    pub organization_id: Uuid,
    /// Whether runs can be sent to it.
    pub usable: bool,
    /// Whether it is shared, dedicated or self-managed.
    pub service_mode: ServiceMode,
    /// Its name.
    pub name: String,
    /// Its description, absent when it has none.
    pub description: Option<String>,
}

/// Why a cluster was removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionClusterRemovalReason {
    /// It deregistered itself (`execution_cluster_delete`).
    Deregistered,
    /// The API could not reach its controller when checking it.
    Unreachable,
    /// A reason this version of the types does not know.
    #[serde(other)]
    Unknown,
}

/// A pool of nodes of a cluster.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionPool {
    /// The id of the pool.
    pub id: Uuid,
    /// The provider of its nodes.
    pub node_provider: String,
    /// The type of its nodes, as the provider names it.
    pub node_name: String,
    /// The disk of each node.
    pub node_disk: u64,
    /// How many nodes it may grow to.
    pub max_nodes: u32,
}

/// A cluster token, without its value (`execution_cluster_token_list`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionClusterAuthenticationToken {
    /// The id of the token.
    pub id: Uuid,
    /// The organization its clusters work for.
    pub organization_id: Uuid,
    /// The user who created it.
    pub user_id: Uuid,
    /// The service mode of the clusters registering with it.
    pub service_mode: ServiceMode,
    /// When it was created.
    pub setup_date: DateTime,
    /// When it was revoked, absent while it is not.
    pub end_date: Option<DateTime>,
    /// When it stops working.
    pub expire_date: DateTime,
    /// Its name.
    pub name: String,
    /// Its description, absent when it has none.
    pub description: Option<String>,
    /// Its prefix and last 4 characters, e.g. `cad_r_...k3Pz`, to recognize it.
    #[serde(default)]
    pub token_hint: String,
}

/// A cluster token to create, for `execution_cluster_token_create`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewExecutionClusterAuthenticationToken {
    /// The organization its clusters work for.
    pub organization_id: Uuid,
    /// The service mode of the clusters; Admins and Operators create only `self_managed` ones.
    pub service_mode: ServiceMode,
    /// When it stops working.
    pub expire_date: DateTime,
    /// Its name.
    pub name: String,
    /// Its description, if any.
    pub description: Option<String>,
}

/// A cluster token just created, with its value.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct NewExecutionClusterAuthenticationTokenResponse {
    /// The token, as listings give it.
    pub detail: ExecutionClusterAuthenticationToken,
    /// Its value, given this once.
    pub token: String,
}

/// The cluster tokens of an organization.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ExecutionClusterAuthenticationTokenList {
    /// The tokens.
    pub list: Vec<ExecutionClusterAuthenticationToken>,
}
