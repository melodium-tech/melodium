//! The HTTP exchange the clients are built on: the address of the API, the token, and how an
//! answer becomes a result. The clients of the services wrap [`Core`] with their own calls.

use crate::error::http_error;
use crate::{ApiError, ApiResult, HttpClient};
use reqwest::{RequestBuilder, Response, Url};
use serde::{de::DeserializeOwned, Serialize};
use std::sync::{Arc, RwLock};

/// The HTTP exchange with the API: the address, the token, and what an answer without a success
/// status says. Calls named `_auth` need a token and fail with [`ApiError::NotAuthenticated`]
/// without one.
#[derive(Debug)]
pub struct Core {
    /// The token sent with the calls that need one, none until set.
    pub token: RwLock<Option<String>>,
    /// The HTTP client the calls go through.
    pub http_client: Arc<HttpClient>,
    /// The address of the API that paths are appended to, such as `https://api.melodium.tech/0.1`.
    pub base: String,
}

impl Core {
    /// Makes the exchange with the API at `base_url`, without a token.
    pub fn new(http_client: HttpClient, base_url: &str) -> Self {
        Self {
            token: RwLock::new(None),
            http_client: Arc::new(http_client),
            base: base_url.to_string(),
        }
    }

    /// Sets the token sent with the calls that need one, replacing the one there was.
    pub fn set_token(&self, token: String) -> ApiResult<()> {
        match self.token.write() {
            Ok(mut stored_token) => *stored_token = Some(token),
            Err(err) => *err.into_inner() = Some(token),
        }
        Ok(())
    }

    /// The token of the client, when it has one.
    pub fn token(&self) -> Option<String> {
        match self.token.read() {
            Ok(token) => token.clone(),
            Err(err) => err.into_inner().clone(),
        }
    }

    /// The full address of `path`. Fails with [`ApiError::UrlParseError`] when it is not a URL.
    pub fn url(&self, path: &str) -> ApiResult<Url> {
        Url::parse(&format!("{api_url}{path}", api_url = self.base))
            .map_err(ApiError::UrlParseError)
    }

    /// The request with the token of the client, or `NotAuthenticated`.
    fn authenticated(&self, request: RequestBuilder) -> ApiResult<RequestBuilder> {
        Ok(request.bearer_auth(self.token().ok_or(ApiError::NotAuthenticated)?))
    }

    /// Sends the request, and gives its answer if it has a success status.
    async fn answer(&self, request: RequestBuilder) -> ApiResult<Response> {
        let resp = request.send().await?;
        if resp.status().is_success() {
            Ok(resp)
        } else {
            Err(http_error(resp).await)
        }
    }

    /// A GET without a token, the answer read as JSON.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> ApiResult<T> {
        let req = self.http_client.get(self.url(path)?);
        Ok(self.answer(req).await?.json().await?)
    }

    /// A GET without a token, with `query` as query parameters, the answer read as JSON.
    pub async fn get_query<T: DeserializeOwned, Q: Serialize>(
        &self,
        path: &str,
        query: Q,
    ) -> ApiResult<T> {
        let req = self.http_client.get(self.url(path)?).query(&query);
        Ok(self.answer(req).await?.json().await?)
    }

    /// A GET with the token, the answer read as JSON.
    pub async fn get_auth<T: DeserializeOwned>(&self, path: &str) -> ApiResult<T> {
        let req = self.authenticated(self.http_client.get(self.url(path)?))?;
        Ok(self.answer(req).await?.json().await?)
    }

    /// A GET that answers `202 Accepted` while what it gives is not ready yet: nothing then.
    pub async fn get_auth_unless_accepted<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> ApiResult<Option<T>> {
        let req = self.authenticated(self.http_client.get(self.url(path)?))?;
        let resp = self.answer(req).await?;
        if resp.status() == reqwest::StatusCode::ACCEPTED {
            Ok(None)
        } else {
            Ok(Some(resp.json().await?))
        }
    }

    /// A GET with the token and `query` as query parameters, the answer read as JSON.
    pub async fn get_auth_query<T: DeserializeOwned, Q: Serialize>(
        &self,
        path: &str,
        query: Q,
    ) -> ApiResult<T> {
        let req = self.authenticated(self.http_client.get(self.url(path)?).query(&query))?;
        Ok(self.answer(req).await?.json().await?)
    }

    /// A GET whose answer is wanted as the server wrote it, such as a document to save.
    pub async fn get_auth_text(&self, path: &str) -> ApiResult<String> {
        let req = self.authenticated(self.http_client.get(self.url(path)?))?;
        Ok(self.answer(req).await?.text().await?)
    }

    /// As `get_auth_text`, with query parameters.
    pub async fn get_auth_query_text<Q: Serialize>(
        &self,
        path: &str,
        query: Q,
    ) -> ApiResult<String> {
        let req = self.authenticated(self.http_client.get(self.url(path)?).query(&query))?;
        Ok(self.answer(req).await?.text().await?)
    }

    /// A GET whose answer is bytes, such as the value of a secret.
    pub async fn get_auth_bytes(&self, path: &str) -> ApiResult<Vec<u8>> {
        let req = self.authenticated(self.http_client.get(self.url(path)?))?;
        Ok(self.answer(req).await?.bytes().await?.to_vec())
    }

    /// A GET that anyone may make and a token widens: the token is sent when one is set.
    async fn send_optional_auth(&self, path: &str) -> ApiResult<Response> {
        let mut req = self.http_client.get(self.url(path)?);
        if let Some(token) = self.token() {
            req = req.bearer_auth(token);
        }
        self.answer(req).await
    }

    /// A GET sent with the token when one is set, the answer read as JSON.
    pub async fn get_optional_auth<T: DeserializeOwned>(&self, path: &str) -> ApiResult<T> {
        Ok(self.send_optional_auth(path).await?.json().await?)
    }

    /// A GET sent with the token when one is set, the answer as the server wrote it.
    pub async fn get_optional_auth_text(&self, path: &str) -> ApiResult<String> {
        Ok(self.send_optional_auth(path).await?.text().await?)
    }

    /// A POST of `data` as JSON without a token, the answer read as JSON.
    pub async fn post<S: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        data: &S,
    ) -> ApiResult<T> {
        let req = self.http_client.post(self.url(path)?).json(data);
        Ok(self.answer(req).await?.json().await?)
    }

    /// A POST answered without a body, such as a 202.
    pub async fn post_no_content<S: Serialize>(&self, path: &str, data: &S) -> ApiResult<()> {
        let req = self.http_client.post(self.url(path)?).json(data);
        self.answer(req).await?;
        Ok(())
    }

    /// A POST of `data` as JSON with the token, the answer read as JSON.
    pub async fn post_auth<S: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        data: &S,
    ) -> ApiResult<T> {
        let req = self.authenticated(self.http_client.post(self.url(path)?).json(data))?;
        Ok(self.answer(req).await?.json().await?)
    }

    /// A POST whose answer is wanted as the server wrote it.
    pub async fn post_auth_text<S: Serialize>(&self, path: &str, data: &S) -> ApiResult<String> {
        let req = self.authenticated(self.http_client.post(self.url(path)?).json(data))?;
        Ok(self.answer(req).await?.text().await?)
    }

    /// A PUT of `data` as JSON with the token, the answer read as JSON.
    pub async fn put_auth<S: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        data: &S,
    ) -> ApiResult<T> {
        let req = self.authenticated(self.http_client.put(self.url(path)?).json(data))?;
        Ok(self.answer(req).await?.json().await?)
    }

    /// A PUT of bytes, answered with JSON.
    pub async fn put_auth_bytes<T: DeserializeOwned>(
        &self,
        path: &str,
        data: Vec<u8>,
    ) -> ApiResult<T> {
        let req = self.authenticated(self.http_client.put(self.url(path)?).body(data))?;
        Ok(self.answer(req).await?.json().await?)
    }

    /// A PATCH of `data` as JSON with the token, the answer read as JSON.
    pub async fn patch_auth<S: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        data: &S,
    ) -> ApiResult<T> {
        let req = self.authenticated(self.http_client.patch(self.url(path)?).json(data))?;
        Ok(self.answer(req).await?.json().await?)
    }

    /// A DELETE without a token, with `data` as a JSON body when given, the answer read as JSON.
    pub async fn delete<S: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        data: Option<&S>,
    ) -> ApiResult<T> {
        let mut req = self.http_client.delete(self.url(path)?);
        if let Some(data) = data {
            req = req.json(data);
        }
        Ok(self.answer(req).await?.json().await?)
    }

    /// A DELETE with the token, with `data` as a JSON body when given, the answer read as JSON.
    pub async fn delete_auth<S: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        data: Option<&S>,
    ) -> ApiResult<T> {
        let mut req = self.authenticated(self.http_client.delete(self.url(path)?))?;
        if let Some(data) = data {
            req = req.json(data);
        }
        Ok(self.answer(req).await?.json().await?)
    }

    /// A DELETE answered without a body (204): `delete_auth` expects JSON and fails on it.
    pub async fn delete_auth_no_content(&self, path: &str) -> ApiResult<()> {
        let req = self.authenticated(self.http_client.delete(self.url(path)?))?;
        self.answer(req).await?;
        Ok(())
    }
}
