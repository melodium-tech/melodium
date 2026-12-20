use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum OpenSourceApplicationStatus {
    Pending,
    Approved,
    Rejected,
    Withdrawn,
}

/// What an organization admin fills in to apply for the free `open_source` plan. Core staff
/// review it by hand: submitting grants nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OpenSourceApplicationRequest {
    pub project_name: String,
    /// `http` or `https` URL of the public repository.
    pub repository_url: String,
    /// SPDX identifier, e.g. `MIT` or `Apache-2.0`.
    pub license: String,
    /// What the project is and what it will run on Cadence.
    pub description: String,
    pub website: Option<String>,
    /// The applicant acknowledges that every run of the organization becomes public. Must be
    /// true.
    pub public_runs_accepted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OpenSourceApplication {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub organization_display_name: String,
    pub submitted_by: Option<Uuid>,
    pub submitted_at: DateTime,
    pub project_name: String,
    pub repository_url: String,
    pub license: String,
    pub description: String,
    pub website: Option<String>,
    pub public_runs_accepted: bool,
    pub status: OpenSourceApplicationStatus,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<DateTime>,
    /// Written by the reviewer, shown to the applicant.
    pub review_note: Option<String>,
    /// The `open_source` plan created when the application was approved.
    pub plan_id: Option<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OpenSourceApplicationList {
    pub list: Vec<OpenSourceApplication>,
}
