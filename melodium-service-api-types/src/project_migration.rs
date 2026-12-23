//! Migrations of CI/CD projects.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// The migrations of CI/CD projects a user started, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProjectMigrationList {
    /// The migrations.
    pub list: Vec<ProjectMigration>,
}

/// The migration of a CI/CD project, started with `project_migration_new`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProjectMigration {
    /// The id of the migration.
    pub id: Uuid,
    /// The project migrated, as given.
    pub project_url: String,
    /// The branch migrated, absent when none was given.
    pub project_branch: Option<String>,
    /// Where the migration stands.
    pub status: ProjectMigrationStatus,
    /// When it was started.
    pub created_at: DateTime,
    /// When its outcome came, absent while it runs.
    pub completed_at: Option<DateTime>,
}

/// Where a migration stands. Only `idle` changes, once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum ProjectMigrationStatus {
    /// Running: its outcome has not come yet.
    Idle,
    /// It failed.
    Failed,
    /// It succeeded: its archives and its log can be downloaded.
    Completed,
    /// It was stopped before its end.
    Aborted,
    /// A status this version of the types does not know.
    Unknown,
}

/// A project to migrate, for `project_migration_new`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ProjectMigrationNew {
    /// The project, as its address.
    pub project: String,
    /// The branch to migrate, if not the one the migration takes by itself.
    pub branch: Option<String>,
}
