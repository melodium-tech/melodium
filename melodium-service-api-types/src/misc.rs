use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct FeedbackForm {
    pub message: String,
}

/// `POST /demo/register`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct DemoRegistration {
    pub name: String,
    pub email: String,
    pub company: Option<String>,
    pub interests: Vec<String>,
    pub comment: Option<String>,
    pub news_contact_consent: bool,
}
