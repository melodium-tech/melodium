//! The forms of the website.

use serde::{Deserialize, Serialize};

/// A message of the forms of the website, for `demo_feedback`.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct FeedbackForm {
    /// The message: a JSON object with its `topic` and the fields of the form, or plain text.
    pub message: String,
}

/// `POST /demo/register`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct DemoRegistration {
    /// The name of the requester.
    pub name: String,
    /// Their email address, which receives the answer.
    pub email: String,
    /// Their company, if they gave it.
    pub company: Option<String>,
    /// What they are interested in, as the form names it.
    pub interests: Vec<String>,
    /// Their comment, if any.
    pub comment: Option<String>,
    /// Whether they agree to receive news.
    pub news_contact_consent: bool,
}
