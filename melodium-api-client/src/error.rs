/// What a call to the API gives: its answer, or why it failed.
pub type ApiResult<T> = std::result::Result<T, ApiError>;

/// Why a call to the API failed.
///
/// The API refuses with a status, as [`ApiError::HttpError`]. 403 is what it answers when the
/// caller may not do what it asks, and also for something that does not exist or that the caller
/// may not see, so that ids are never confirmed; an expired or revoked session token gives 403
/// too. 428 asks for a recent check of the second factor, 409 tells a conflict, 429 too many
/// requests, and 503 a service of the API that is not available for now. Each call says the
/// statuses it gives that a caller can act on.
#[derive(Debug)]
pub enum ApiError {
    /// The call needs a token and the client has none: sign in, or give one with `set_token`.
    NotAuthenticated,
    /// The address of the call could not be built from the base address of the client and what
    /// the call was given.
    UrlParseError(url::ParseError),
    /// No answer came, or it could not be read: the network, TLS, or a body of another shape than
    /// the call expects.
    HttpClientError(reqwest::Error),
    /// The API answered without a success status. `body` is what it answered, which says why a
    /// request was refused.
    HttpError {
        /// The status of the answer.
        status: reqwest::StatusCode,
        /// What it answered, trimmed; absent when it was empty.
        body: Option<String>,
    },
}

impl From<reqwest::Error> for ApiError {
    fn from(value: reqwest::Error) -> Self {
        Self::HttpClientError(value)
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::NotAuthenticated => write!(f, "not authenticated"),
            ApiError::UrlParseError(err) => write!(f, "invalid address: {err}"),
            ApiError::HttpClientError(err) => write!(f, "{err}"),
            ApiError::HttpError {
                status,
                body: Some(body),
            } => write!(f, "{status}: {body}"),
            ApiError::HttpError { status, body: None } => write!(f, "{status}"),
        }
    }
}

impl std::error::Error for ApiError {}

/// The error of an answer without a success status, with what its body says.
pub(crate) async fn http_error(resp: reqwest::Response) -> ApiError {
    let status = resp.status();
    let body = resp.text().await.ok().and_then(error_body);
    ApiError::HttpError { status, body }
}

/// An error body as kept: trimmed, and none when empty.
pub(crate) fn error_body(text: String) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_bodies_are_trimmed_and_none_when_empty() {
        assert_eq!(error_body(" \n".to_string()), None);
        assert_eq!(
            error_body(" refused.\n".to_string()),
            Some("refused.".to_string())
        );
    }

    #[test]
    fn errors_say_what_the_api_answered() {
        let error = ApiError::HttpError {
            status: reqwest::StatusCode::FORBIDDEN,
            body: Some("Not allowed to perform action.".to_string()),
        };
        assert_eq!(
            error.to_string(),
            "403 Forbidden: Not allowed to perform action."
        );
    }
}
