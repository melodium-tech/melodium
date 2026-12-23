//! Signing in, sessions, failed sign-ins and the second factor.

use crate::{DateTime, Uuid};
use serde::{Deserialize, Serialize};

/// The sign-in of `auth_password`: an email address with its password, or with the code sent by
/// `auth_login`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct PasswordAuthentication {
    /// The email address of the account.
    pub email: String,
    /// The password, or the 6-digit code sent to the address.
    pub password: String,
}

/// An email address, to which `auth_login` sends a sign-in code and `organization_invite` an
/// invitation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct GenericLogin {
    /// The email address.
    pub email: String,
}

/// What a sign-in or a registration answers. The client keeps the token of `accepted` for its next
/// calls.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum AuthenticationResponse {
    /// The session is open.
    Accepted {
        /// The session token, given this once.
        token: String,
        /// When the session ends unless revoked before.
        expiration: DateTime,
    },
    /// A session for one use. The API does not send it at present.
    AcceptedOnce {
        /// The session token, given this once.
        token: String,
        /// When the session ends.
        expiration: DateTime,
    },
    /// The code is valid for an address without an account: register with it (`register`).
    NeedsRegistration,
    /// The user has a second factor: `POST /auth/mfa/login` with this token and a code, within 5
    /// minutes, opens the session.
    NeedsSecondFactor {
        /// The token of the waiting sign-in, to give to `auth_mfa_login` with a code.
        token: String,
    },
    /// The password or code is wrong, expired, or password sign-in is blocked after failures.
    Refused,
}

/// A code of the app (6 digits), or a recovery code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecondFactorCode {
    /// The code: 6 digits of the app, or a recovery code.
    pub code: String,
}

/// The second step of a sign-in that answered `needs_second_factor`, for `auth_mfa_login`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct SecondFactorLogin {
    /// From `needs_second_factor`.
    pub token: String,
    /// A code of the authenticator app (6 digits), or a recovery code.
    pub code: String,
}

/// Whether an organization requires a second factor from its members, as `organization_mfa_policy`
/// sets it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct OrganizationMfaPolicy {
    /// True to require it, false to stop requiring it.
    pub required: bool,
}

/// A session of a user, as `auth_list_success` lists them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Authentication {
    /// The id of the session, to revoke it with `auth_revoke`.
    pub id: Uuid,
    /// The user agent of the client that opened it, empty when it sent none.
    pub device: String,
    /// The address the session was opened from, empty when unknown.
    pub ip: String,
    /// When the session was opened.
    pub start_date: DateTime,
    /// When it was revoked or logged out, absent while it is open.
    pub end_date: Option<DateTime>,
    /// When it expires if nothing ends it before.
    pub expire_date: DateTime,
    /// Its prefix and last 4 characters, e.g. `cad_r_...k3Pz`, to recognize it.
    #[serde(default)]
    pub token_hint: String,
}

/// A failed sign-in of a user: a wrong password or a wrong second-factor code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct FailedAuthentication {
    /// The id of the failure.
    pub id: Uuid,
    /// The way of signing in that failed (password or second factor), absent once it was removed,
    /// as when the password is replaced.
    pub authentication_method_id: Option<Uuid>,
    /// The user agent of the client, absent when it sent none.
    pub device: Option<String>,
    /// The address the attempt came from, absent when unknown.
    pub ip: Option<String>,
    /// When it was tried.
    pub trial_date: DateTime,
    /// Whether a later successful sign-in with the same way cleared it: cleared failures no longer
    /// count towards blocking.
    pub purged: bool,
}

/// The sessions of a user, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct AuthenticationList {
    /// The sessions.
    pub list: Vec<Authentication>,
}

/// The failed sign-ins of a user, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct FailedAuthenticationList {
    /// The failures.
    pub list: Vec<FailedAuthentication>,
}
