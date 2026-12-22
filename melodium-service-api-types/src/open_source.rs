//! Applications of organizations for the free `open_source` plan.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// Where an application for the `open_source` plan stands. Only `pending` changes, once: the other
/// statuses are final.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum OpenSourceApplicationStatus {
    /// Waiting for review by core staff. An Admin can still withdraw it.
    Pending,
    /// Accepted: the organization holds the `open_source` plan named by `plan_id`, and every run it
    /// starts from then on is public.
    Approved,
    /// Refused by core staff, with a `review_note`. The organization may apply again.
    Rejected,
    /// Withdrawn by an Admin before review (`open_source_withdraw`).
    Withdrawn,
}

/// What an organization admin fills in to apply for the free `open_source` plan. Core staff
/// review it by hand: submitting grants nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OpenSourceApplicationRequest {
    /// The name of the project.
    pub project_name: String,
    /// `http` or `https` URL of the public repository.
    pub repository_url: String,
    /// SPDX identifier, e.g. `MIT` or `Apache-2.0`.
    pub license: String,
    /// What the project is and what it will run on Cadence.
    pub description: String,
    /// The website of the project, if it has one.
    pub website: Option<String>,
    /// The applicant acknowledges that every run of the organization becomes public. Must be
    /// true.
    pub public_runs_accepted: bool,
}

/// An application of an organization for the free `open_source` plan, as `open_source_apply`
/// creates it and `open_source_applications` lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OpenSourceApplication {
    /// The id of the application.
    pub id: Uuid,
    /// The organization that applied.
    pub organization_id: Uuid,
    /// The display name of the organization now.
    pub organization_display_name: String,
    /// The Admin who submitted it, absent once their account is removed.
    pub submitted_by: Option<Uuid>,
    /// When it was submitted.
    pub submitted_at: DateTime,
    /// The name of the project.
    pub project_name: String,
    /// The URL of its public repository.
    pub repository_url: String,
    /// Its SPDX license identifier.
    pub license: String,
    /// What the project is and what it runs.
    pub description: String,
    /// Its website, absent when none was given.
    pub website: Option<String>,
    /// Whether the applicant accepted that every run becomes public; always true.
    pub public_runs_accepted: bool,
    /// Where it stands.
    pub status: OpenSourceApplicationStatus,
    /// The core staff member who decided, absent until a decision or once their account is removed.
    pub reviewed_by: Option<Uuid>,
    /// When it was decided, absent until then.
    pub reviewed_at: Option<DateTime>,
    /// Written by the reviewer, shown to the applicant.
    pub review_note: Option<String>,
    /// The `open_source` plan created when the application was approved.
    pub plan_id: Option<Uuid>,
}

/// The applications of an organization, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OpenSourceApplicationList {
    /// The applications.
    pub list: Vec<OpenSourceApplication>,
}
