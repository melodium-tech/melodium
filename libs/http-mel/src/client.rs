use crate::method::*;
use crate::status::*;
use async_ringbuf::AsyncHeapRb;
use melodium_core::{
    common::executive::{Input, Output, SecretsAccess},
    executive::*,
    *,
};
use melodium_macro::{check, mel_data, mel_function, mel_model, mel_treatment};
use std::sync::RwLock;
use std::sync::{Arc, Weak};
use std::time::Duration;
use std_mel::data::map::*;
use std_mel::data::string_map::*;
use trillium::HeaderName;
use trillium::HeaderValue;
use trillium::KnownHeaderName;
use trillium_client::Url;
use trillium_client::{Body, Client, Conn};

pub const USER_AGENT: &str = concat!("http-mel/", env!("CARGO_PKG_VERSION"));

/// HTTP client for general use
///
/// The HTTP client provides configuration for HTTP requests.
///
/// - `base_url`: The base URL for a client. All request URLs will be relative to this URL.
/// - `tcp_no_delay`: TCP `NO_DELAY` field.
/// - `headers`: Headers to add in requests made with this client.
/// - `secret_headers`: Headers to add in requests made with this client, whose values are
/// `Secret<string>` (or `Option<Secret<string>>`, as given by `std/secret::|locate`), such as
/// `Authorization`. They are revealed by the treatment making each request.
///
/// The default headers are `Accept: */*` and `User-Agent: http-mel/<version>`
#[mel_model(
    param base_url Option<string> none
    param tcp_no_delay bool true
    param headers StringMap none
    param secret_headers Option<Map> none
    initialize initialization
)]
#[derive(Debug)]
pub struct HttpClient {
    model: Weak<HttpClientModel>,
    client: RwLock<Option<Arc<Client>>>,
}

impl HttpClient {
    fn new(model: Weak<HttpClientModel>) -> Self {
        Self {
            model,
            client: RwLock::new(None),
        }
    }

    fn initialization(&self) {
        #[cfg(feature = "real")]
        {
            let model = self.model.upgrade().unwrap();

            let config = trillium_rustls::RustlsConfig::default().with_tcp_config(
                trillium_smol::ClientConfig::new().with_nodelay(model.get_tcp_no_delay()),
            );

            let mut client = Client::new(config)
                .with_default_pool()
                .with_default_header(KnownHeaderName::UserAgent, USER_AGENT);
            if let Some(base) = model.get_base_url() {
                if let Ok(url) = Url::parse(&base) {
                    client = client.with_base(url);
                }
            }
            for (name, content) in &model.get_headers().map {
                let header_name = HeaderName::from(name.to_string());
                let header_content = HeaderValue::from(content.to_string());
                if header_name.is_valid() && header_content.is_valid() {
                    client = client.with_default_header(header_name.to_owned(), header_content);
                }
            }

            *self.client.write().unwrap() = Some(Arc::new(client));
        }
    }

    fn client(&self) -> Option<Arc<Client>> {
        self.client.read().unwrap().clone()
    }

    /// Reveals the secret headers of the client, then `runtime_headers`, into `conn`,
    /// on behalf of `access`.
    async fn add_secret_headers(
        &self,
        conn: &mut Conn,
        access: &SecretsAccess,
        runtime_headers: Option<&Map>,
    ) -> Result<(), String> {
        let model = self.model.upgrade().unwrap();
        let client_headers = model.get_secret_headers();
        for (name, value) in client_headers
            .as_deref()
            .into_iter()
            .chain(runtime_headers)
            .flat_map(|headers| headers.map.iter())
        {
            let header_name = HeaderName::from(name.to_string());
            if !header_name.is_valid() {
                return Err(format!("'{name}' is not a valid header name"));
            }
            let secret = match value {
                Value::Secret(secret) => secret,
                Value::Option(Some(value)) => match value.as_ref() {
                    Value::Secret(secret) => secret,
                    _ => return Err(format!("secret header '{name}' is not a Secret<string>")),
                },
                _ => return Err(format!("secret header '{name}' is not a Secret<string>")),
            };
            access
                .reveal_str(secret, |content| {
                    let header_content = HeaderValue::from(content.to_string());
                    if header_content.is_valid() {
                        conn.request_headers_mut()
                            .insert(header_name.to_owned(), header_content);
                        Ok(())
                    } else {
                        Err(format!(
                            "secret header '{name}' is not a valid header value"
                        ))
                    }
                })
                .await
                .map_err(|error| format!("secret header '{name}': {error}"))??;
        }
        Ok(())
    }
}

/// Performs HTTP operation without data emission.
///
/// This treatment process HTTP request to the given `url`.
/// - `method`: HTTP method used for the request.
///
/// - `url`: the URL to use for the request (combined with optional base from the client model), request starts as soon as the URL is transmitted.
/// - `req_headers`: the headers to use for the request (combined with ones defined at client level).
///
/// - `status`: HTTP status response.
/// - `res_headers`: the headers contained in the response.
/// - `data`: data received as response, corresponding to the HTTP body.
/// - `completed`: emitted when the incoming request finished successfully.
/// - `failed`: emitted if the incoming request failed technically.
/// - `error`: message containing error when request failed technically.
/// - `finished`: emitted when the incoming request finished, regardless of state.
#[mel_treatment(
    model client HttpClient
    input url Block<string>
    input req_headers Block<StringMap>
    output res_headers Block<StringMap>
    output data Stream<byte>
    output completed Block<void>
    output failed Block<void>
    output finished Block<void>
    output error Block<string>
    output status Block<HttpStatus>
    secrets_access
)]
pub async fn request(method: HttpMethod) {
    if let (Ok(url), Ok(req_headers)) = (
        url.recv_one_as::<string>().await,
        req_headers.recv_one_as::<Arc<StringMap>>().await,
    ) {
        let model = HttpClientModel::into(client);
        perform_request(
            model.inner(),
            method,
            url,
            &req_headers,
            None,
            &secrets_access,
            Responses::new(
                &**data,
                &**res_headers,
                &**completed,
                &**failed,
                &**finished,
                &**error,
                &**status,
            ),
        )
        .await;
    }
}

/// Performs HTTP operation without data emission, with secret headers received at runtime.
///
/// Same as `request`, with `secret_headers`, a map built with the treatments of
/// `std/data/map/block`, whose values are `Secret<string>` (or `Option<Secret<string>>`),
/// such as given by `vault::get` or derived by `std/secret/block::format`. They are revealed
/// to make the request, after those of the client, replacing the client ones of the same name.
#[mel_treatment(
    model client HttpClient
    input url Block<string>
    input req_headers Block<StringMap>
    input secret_headers Block<Map>
    output res_headers Block<StringMap>
    output data Stream<byte>
    output completed Block<void>
    output failed Block<void>
    output finished Block<void>
    output error Block<string>
    output status Block<HttpStatus>
    secrets_access
)]
pub async fn request_with_secret_headers(method: HttpMethod) {
    if let (Ok(url), Ok(req_headers), Ok(runtime_headers)) = (
        url.recv_one_as::<string>().await,
        req_headers.recv_one_as::<Arc<StringMap>>().await,
        secret_headers.recv_one_as::<Arc<Map>>().await,
    ) {
        let model = HttpClientModel::into(client);
        perform_request(
            model.inner(),
            method,
            url,
            &req_headers,
            Some(&runtime_headers),
            &secrets_access,
            Responses::new(
                &**data,
                &**res_headers,
                &**completed,
                &**failed,
                &**finished,
                &**error,
                &**status,
            ),
        )
        .await;
    }
}

/// Performs HTTP operation with data emission.
///
/// This treatment process HTTP request to the given `url`.
/// - `method`: HTTP method used for the request.
///
/// - `url`: the URL to use for the request (combined with optional base from the client model), request starts as soon as the URL is transmitted.
/// - `req_headers`: the headers to use for the request (combined with ones defined at client level).
/// - `body`: data to send as request body.
///
/// - `status`: HTTP status response.
/// - `res_headers`: the headers contained in the response.
/// - `data`: data received as response, corresponding to the HTTP body.
/// - `completed`: emitted when the request finished successfully.
/// - `failed`: emitted if the request failed technically.
/// - `error`: message containing error when request failed technically.
/// - `finished`: emitted when the request finished, regardless of state.
#[mel_treatment(
    model client HttpClient
    input url Block<string>
    input req_headers Block<StringMap>
    input body Stream<byte>
    output data Stream<byte>
    output res_headers Block<StringMap>
    output completed Block<void>
    output failed Block<void>
    output finished Block<void>
    output error Block<string>
    output status Block<HttpStatus>
    secrets_access
)]
pub async fn request_with_body(method: HttpMethod) {
    if let (Ok(url), Ok(req_headers)) = (
        url.recv_one_as::<string>().await,
        req_headers.recv_one_as::<Arc<StringMap>>().await,
    ) {
        let model = HttpClientModel::into(client);
        perform_request_with_body(
            model.inner(),
            method,
            url,
            &req_headers,
            &**body,
            None,
            &secrets_access,
            Responses::new(
                &**data,
                &**res_headers,
                &**completed,
                &**failed,
                &**finished,
                &**error,
                &**status,
            ),
        )
        .await;
    }
}

/// Performs HTTP operation with data emission, with secret headers received at runtime.
///
/// Same as `request_with_body`, with `secret_headers`, a map built with the treatments of
/// `std/data/map/block`, whose values are `Secret<string>` (or `Option<Secret<string>>`),
/// such as given by `vault::get` or derived by `std/secret/block::format`. They are revealed
/// to make the request, after those of the client, replacing the client ones of the same name.
#[mel_treatment(
    model client HttpClient
    input url Block<string>
    input req_headers Block<StringMap>
    input secret_headers Block<Map>
    input body Stream<byte>
    output data Stream<byte>
    output res_headers Block<StringMap>
    output completed Block<void>
    output failed Block<void>
    output finished Block<void>
    output error Block<string>
    output status Block<HttpStatus>
    secrets_access
)]
pub async fn request_with_body_and_secret_headers(method: HttpMethod) {
    if let (Ok(url), Ok(req_headers), Ok(runtime_headers)) = (
        url.recv_one_as::<string>().await,
        req_headers.recv_one_as::<Arc<StringMap>>().await,
        secret_headers.recv_one_as::<Arc<Map>>().await,
    ) {
        let model = HttpClientModel::into(client);
        perform_request_with_body(
            model.inner(),
            method,
            url,
            &req_headers,
            &**body,
            Some(&runtime_headers),
            &secrets_access,
            Responses::new(
                &**data,
                &**res_headers,
                &**completed,
                &**failed,
                &**finished,
                &**error,
                &**status,
            ),
        )
        .await;
    }
}

/// Outputs of the request treatments.
struct Responses<'a> {
    data: &'a dyn Output,
    res_headers: &'a dyn Output,
    completed: &'a dyn Output,
    failed: &'a dyn Output,
    finished: &'a dyn Output,
    error: &'a dyn Output,
    status: &'a dyn Output,
}

impl<'a> Responses<'a> {
    fn new(
        data: &'a dyn Output,
        res_headers: &'a dyn Output,
        completed: &'a dyn Output,
        failed: &'a dyn Output,
        finished: &'a dyn Output,
        error: &'a dyn Output,
        status: &'a dyn Output,
    ) -> Self {
        Self {
            data,
            res_headers,
            completed,
            failed,
            finished,
            error,
            status,
        }
    }
}

/// Performs a request without body, for `request` and `request_with_secret_headers`.
async fn perform_request(
    http_client: &HttpClient,
    method: Arc<HttpMethod>,
    url: String,
    req_headers: &StringMap,
    secret_headers: Option<&Map>,
    access: &SecretsAccess,
    responses: Responses<'_>,
) {
    let Responses {
        data,
        res_headers,
        completed,
        failed,
        finished,
        error,
        status,
    } = responses;
    if let Some(client) = http_client.client() {
        match client
            .base()
            .map(|base_url| base_url.join(&url))
            .unwrap_or_else(|| Url::parse(&url))
        {
            Ok(url) => match async {
                let mut conn = client.build_conn(method.0, url);
                for (name, content) in &req_headers.map {
                    let header_name = HeaderName::from(name.to_string());
                    if header_name.is_valid() {
                        let header_content = HeaderValue::from(content.clone());
                        if header_content.is_valid() {
                            conn.request_headers_mut()
                                .insert(header_name.to_owned(), header_content);
                        }
                    }
                }
                http_client
                    .add_secret_headers(&mut conn, access, secret_headers)
                    .await?;
                conn.await.map_err(|err| err.to_string())
            }
            .await
            {
                Ok(mut conn) => {
                    if let Some(recv_status) = conn.status() {
                        let _ = status
                            .send_one_as(Arc::new(HttpStatus(recv_status)) as Arc<dyn Data>)
                            .await;

                        let headers = conn
                            .response_headers()
                            .iter()
                            .filter_map(|(name, value)| {
                                value
                                    .as_str()
                                    .map(|value| (name.to_string(), value.to_string()))
                            })
                            .collect();

                        let _ = res_headers
                            .send_one_as(Arc::new(StringMap::new_with(headers)) as Arc<dyn Data>)
                            .await;

                        status.close().await;
                        res_headers.close().await;

                        let data_buf = AsyncHeapRb::<u8>::new(2usize.pow(20));
                        let (prod, mut cons) = data_buf.split();

                        let response_body = conn.response_body();
                        let _ = futures::join!(
                            async {
                                let _ = futures_lite::io::copy(response_body, prod).await;
                                let _ = completed.send_one_as(()).await;
                            },
                            async {
                                loop {
                                    let mut size = 2usize.pow(20);
                                    let mut recv_data = vec![0; size];

                                    match cons.pop_slice(&mut recv_data).await {
                                        Ok(_) => {}
                                        Err(written_size) => size = written_size,
                                    }

                                    recv_data.truncate(size);

                                    check!(
                                        data.send_many(TransmissionValue::Byte(recv_data.into()))
                                            .await
                                    );
                                    if cons.is_closed() {
                                        break;
                                    }
                                }
                            }
                        );
                    }
                }
                Err(err) => {
                    let _ = failed.send_one_as(()).await;
                    let _ = error.send_one_as(err.to_string()).await;
                }
            },
            Err(err) => {
                let _ = failed.send_one_as(()).await;
                let _ = error.send_one_as(err.to_string()).await;
            }
        }
        let _ = finished.send_one_as(()).await;
    }
}

/// Performs a request with body, for `request_with_body` and
/// `request_with_body_and_secret_headers`.
async fn perform_request_with_body(
    http_client: &HttpClient,
    method: Arc<HttpMethod>,
    url: String,
    req_headers: &StringMap,
    body: &dyn Input,
    secret_headers: Option<&Map>,
    access: &SecretsAccess,
    responses: Responses<'_>,
) {
    let Responses {
        data,
        res_headers,
        completed,
        failed,
        finished,
        error,
        status,
    } = responses;
    if let Some(client) = http_client.client() {
        match client
            .base()
            .map(|base_url| base_url.join(&url))
            .unwrap_or_else(|| Url::parse(&url))
        {
            Ok(url) => {
                let in_body_buf = AsyncHeapRb::<u8>::new(2usize.pow(20));
                let (mut in_prod, in_cons) = in_body_buf.split();

                let conn_doing = async {
                    let mut conn = client.build_conn(method.0, url);

                    for (name, content) in &req_headers.map {
                        let header_name = HeaderName::from(name.to_string());
                        if header_name.is_valid() {
                            let header_content = HeaderValue::from(content.to_string());
                            if header_content.is_valid() {
                                conn.request_headers_mut()
                                    .insert(header_name.to_owned(), header_content);
                            }
                        }
                    }
                    http_client
                        .add_secret_headers(&mut conn, access, secret_headers)
                        .await?;
                    conn.with_body(Body::new_streaming(in_cons, None))
                        .await
                        .map_err(|err| err.to_string())
                };
                let body_transmission = async {
                    while let Ok(body_data) = body
                        .recv_many()
                        .await
                        .map(|values| TryInto::<VecDeque<u8>>::try_into(values).unwrap())
                    {
                        if let Err(_) = in_prod.push_iter(body_data.into_iter()).await {
                            break;
                        }
                    }
                    in_prod.close();
                };

                match futures::join!(body_transmission, conn_doing) {
                    (_, Ok(mut conn)) => {
                        if let Some(recv_status) = conn.status() {
                            let _ = status
                                .send_one_as(Arc::new(HttpStatus(recv_status)) as Arc<dyn Data>)
                                .await;

                            let headers = conn
                                .response_headers()
                                .iter()
                                .filter_map(|(name, value)| {
                                    value
                                        .as_str()
                                        .map(|value| (name.to_string(), value.to_string()))
                                })
                                .collect();
                            let _ =
                                res_headers
                                    .send_one_as(
                                        Arc::new(StringMap::new_with(headers)) as Arc<dyn Data>
                                    )
                                    .await;

                            status.close().await;
                            res_headers.close().await;

                            let out_data_buf = AsyncHeapRb::<u8>::new(2usize.pow(20));
                            let (out_prod, mut out_cons) = out_data_buf.split();

                            let response_body = conn.response_body();
                            let _ = futures::join!(
                                async {
                                    let _ = futures_lite::io::copy(response_body, out_prod).await;
                                    let _ = completed.send_one_as(()).await;
                                },
                                async {
                                    loop {
                                        let mut size = 2usize.pow(20);
                                        let mut recv_data = vec![0; size];
                                        match out_cons.pop_slice(&mut recv_data).await {
                                            Ok(_) => {}
                                            Err(written_size) => size = written_size,
                                        }

                                        recv_data.truncate(size);

                                        check!(
                                            data.send_many(TransmissionValue::Byte(
                                                recv_data.into()
                                            ))
                                            .await
                                        );
                                        if out_cons.is_closed() {
                                            break;
                                        }
                                    }
                                }
                            );
                        }
                    }
                    (_, Err(err)) => {
                        let _ = failed.send_one_as(()).await;
                        let _ = error.send_one_as(err.to_string()).await;
                    }
                }
            }
            Err(err) => {
                let _ = failed.send_one_as(()).await;
                let _ = error.send_one_as(err.to_string()).await;
            }
        }
        let _ = finished.send_one_as(()).await;
    }
}

/// Performs an HTTP request, sent again while the server answers it cannot take it yet.
///
/// The request is made as `requestWithBody` makes it, with the headers of the client, secret
/// ones included, its `body` being received whole before being sent. While the answer is `429`
/// or `503`, the request is sent again after the delay the server gives in `Retry-After` (in
/// seconds), or else after a delay doubling each time, as long as the delays add up to
/// `max_wait` seconds at most.
///
/// The last answer comes through `status`, `res_headers` and `data`, then `completed` is
/// emitted, whatever its status.
/// If no answer is received, `failed` is emitted and `error` gives the reason, without any
/// further attempt. `finished` is emitted in every case.
///
/// Only use it with requests the server does not act on when answering `429` or `503`.
#[mel_treatment(
    model client HttpClient
    default max_wait 120
    input url Block<string>
    input req_headers Block<StringMap>
    input body Stream<byte>
    output data Stream<byte>
    output res_headers Block<StringMap>
    output completed Block<void>
    output failed Block<void>
    output finished Block<void>
    output error Block<string>
    output status Block<HttpStatus>
    secrets_access
)]
pub async fn request_with_retry(method: HttpMethod, max_wait: u32) {
    if let (Ok(url), Ok(req_headers)) = (
        url.recv_one_as::<string>().await,
        req_headers.recv_one_as::<Arc<StringMap>>().await,
    ) {
        let mut content = Vec::new();
        while let Ok(bytes) = body
            .recv_many()
            .await
            .map(|values| TryInto::<Vec<u8>>::try_into(values).unwrap_or_default())
        {
            content.extend(bytes);
        }

        let model = HttpClientModel::into(client);
        let http_client = model.inner();
        let result = match http_client.client() {
            Some(client) => {
                send_with_retry(
                    &client,
                    http_client,
                    method.0,
                    &url,
                    &req_headers,
                    &content,
                    Duration::from_secs(max_wait.into()),
                    &secrets_access,
                )
                .await
            }
            None => Err("the HTTP client is not available".to_string()),
        };

        match result {
            Ok(answer) => {
                let _ = status
                    .send_one_as(Arc::new(HttpStatus(answer.status)) as Arc<dyn Data>)
                    .await;
                let _ = res_headers
                    .send_one_as(Arc::new(StringMap::new_with(answer.headers)) as Arc<dyn Data>)
                    .await;
                status.close().await;
                res_headers.close().await;
                let _ = data
                    .send_many(TransmissionValue::Byte(answer.body.into()))
                    .await;
                data.close().await;
                let _ = completed.send_one_as(()).await;
            }
            Err(reason) => {
                let _ = failed.send_one_as(()).await;
                let _ = error.send_one_as(reason).await;
            }
        }
    }
    let _ = finished.send_one_as(()).await;
}

/// Whether an answer of `status` tells to send the request again later.
fn retried_status(status: u16) -> bool {
    status == 429 || status == 503
}

/// Wait before sending again after `attempt` refusals, the server asking for `retry_after`,
/// none once the waits would pass `max_wait`, `waited` being already spent.
fn retry_delay(
    retry_after: Option<&str>,
    attempt: u32,
    waited: Duration,
    max_wait: Duration,
) -> Option<Duration> {
    let delay = retry_after
        .and_then(|value| value.trim().parse().ok())
        .map(Duration::from_secs)
        // Never sends again at once.
        .map(|delay| delay.max(Duration::from_secs(1)))
        .unwrap_or_else(|| crate::transfer::backoff(attempt));
    (waited.saturating_add(delay) <= max_wait).then_some(delay)
}

/// Last answer received to a request.
struct Answer {
    status: trillium::Status,
    headers: std::collections::HashMap<String, String>,
    body: Vec<u8>,
}

#[allow(clippy::too_many_arguments)]
async fn send_with_retry(
    client: &Client,
    http_client: &HttpClient,
    method: trillium::Method,
    url: &str,
    req_headers: &StringMap,
    content: &[u8],
    max_wait: Duration,
    access: &SecretsAccess,
) -> Result<Answer, String> {
    let url = client
        .base()
        .map(|base_url| base_url.join(url))
        .unwrap_or_else(|| Url::parse(url))
        .map_err(|err| err.to_string())?;
    let mut waited = Duration::ZERO;
    let mut attempt = 0;
    loop {
        let mut conn = client.build_conn(method, url.clone());
        for (name, content) in &req_headers.map {
            let header_name = HeaderName::from(name.to_string());
            let header_content = HeaderValue::from(content.clone());
            if header_name.is_valid() && header_content.is_valid() {
                conn.request_headers_mut()
                    .insert(header_name.to_owned(), header_content);
            }
        }
        http_client
            .add_secret_headers(&mut conn, access, None)
            .await?;
        let mut conn = conn
            .with_body(content.to_vec())
            .await
            .map_err(|err| err.to_string())?;
        let status = conn
            .status()
            .ok_or_else(|| "no status was answered".to_string())?;

        if retried_status(status as u16) {
            let retry_after = crate::transfer::header(&conn, "retry-after");
            if let Some(delay) = retry_delay(retry_after.as_deref(), attempt, waited, max_wait) {
                #[cfg(feature = "real")]
                smol::Timer::after(delay).await;
                waited += delay;
                attempt += 1;
                continue;
            }
        }

        let headers = conn
            .response_headers()
            .iter()
            .filter_map(|(name, value)| {
                value
                    .as_str()
                    .map(|value| (name.to_string(), value.to_string()))
            })
            .collect();
        let mut body = Vec::new();
        futures::AsyncReadExt::read_to_end(&mut conn.response_body(), &mut body)
            .await
            .map_err(|err| format!("the answer was cut: {err}"))?;
        return Ok(Answer {
            status,
            headers,
            body,
        });
    }
}

#[cfg(test)]
mod retry_tests {
    use super::*;

    #[test]
    fn waits_as_asked_within_the_time_given() {
        let max = Duration::from_secs(60);
        assert_eq!(
            retry_delay(Some("30"), 0, Duration::ZERO, max),
            Some(Duration::from_secs(30))
        );
        assert_eq!(
            retry_delay(Some("30"), 1, Duration::from_secs(30), max),
            Some(Duration::from_secs(30))
        );
        assert_eq!(
            retry_delay(Some("30"), 2, Duration::from_secs(60), max),
            None
        );
        assert_eq!(
            retry_delay(Some("0"), 0, Duration::ZERO, max),
            Some(Duration::from_secs(1))
        );
        assert_eq!(
            retry_delay(None, 2, Duration::ZERO, max),
            Some(Duration::from_secs(2))
        );
        assert_eq!(
            retry_delay(Some("1"), 0, Duration::ZERO, Duration::ZERO),
            None
        );
    }
}

/// HTTP request prepared by someone else, such as presigned by object storage: a method, a URL
/// and headers, made as given.
///
/// Prepared requests hold no credential of the program, but their URL often is one, holding a
/// signature: `Display` and `ToString` give only the method and the host, and treatments
/// making them never give the URL in errors.
///
/// They are read from JSON as `{"method": "PUT", "url": "https://…", "headers": {…}}`, with
/// `json/value::fromJson<PreparedRequest>`, `headers` being optional, or made with
/// `|prepared_request`.
#[mel_data(traits(Serialize Deserialize ToString Display))]
#[derive(Clone, Serialize, Deserialize)]
pub struct PreparedRequest {
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub headers: std::collections::BTreeMap<String, String>,
}

impl PreparedRequest {
    /// The method and host of the request, without anything of its URL that could be a
    /// credential.
    fn described(&self) -> String {
        match Url::parse(&self.url)
            .ok()
            .and_then(|url| url.host_str().map(|host| host.to_string()))
        {
            Some(host) => format!("{} {host}", self.method),
            None => self.method.clone(),
        }
    }
}

impl core::fmt::Debug for PreparedRequest {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PreparedRequest")
            .field("method", &self.method)
            .finish_non_exhaustive()
    }
}

impl ToString for PreparedRequest {
    fn to_string(&self) -> string {
        self.described()
    }
}

impl Display for PreparedRequest {
    fn display(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
        write!(f, "{}", self.described())
    }
}

/// Make a prepared request of `method` to `url`, with `headers`.
#[mel_function]
pub fn prepared_request(method: HttpMethod, url: string, headers: StringMap) -> PreparedRequest {
    PreparedRequest {
        method: method.0.to_string(),
        url,
        headers: headers.map.into_iter().collect(),
    }
}

/// Download what a prepared request gives, resuming after cuts.
///
/// The body of the answer to `request`, such as a presigned download of object storage, is
/// streamed through `data`. When the download is cut (connection lost, `5xx`, `429` or `408`
/// answer), it resumes up to `retries` times, waiting longer each time, from where it was cut
/// (`Range`), on the same version of the object (`If-Match` with the `ETag` of the first
/// answer): no byte is given twice.
///
/// Once the whole object is given, `completed` is emitted. If the request is refused, the
/// object changes, it cannot be resumed (no `ETag`), or retries are exhausted, `failed` is
/// emitted and `error` contains the reason, with the status and the `<Code>` of XML error
/// bodies, never the URL. What was given before does not make the whole object then.
/// `finished` is emitted in every case.
///
/// The request is made as given, without the headers of any `HttpClient`.
///
/// ```mermaid
/// graph LR
///     T("download()")
///     R["〈🟨〉"] -->|request| T
///
///     T -->|data| O["… 🟦 🟦 🟦"]
///     T -->|completed| C["〈🟩〉"]
///     T -->|failed| F["〈🟥〉"]
///
///     style R fill:#ffffff,stroke:#ffffff
///     style O fill:#ffffff,stroke:#ffffff
///     style C fill:#ffffff,stroke:#ffffff
///     style F fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    default retries 5
    input request Block<PreparedRequest>
    output data Stream<byte>
    output completed Block<void>
    output failed Block<void>
    output finished Block<void>
    output error Block<string>
)]
pub async fn download(retries: u32) {
    if let Ok(request) = request.recv_one_as::<Arc<PreparedRequest>>().await {
        #[cfg(feature = "real")]
        let result =
            crate::transfer::download(crate::transfer::client(), &request, retries, |bytes| {
                let data = &data;
                async move {
                    data.send_many(TransmissionValue::Byte(bytes.into()))
                        .await
                        .is_ok()
                }
            })
            .await;
        #[cfg(feature = "mock")]
        let result: Result<bool, String> = {
            let _ = (&request, retries);
            Err("downloads are not available in mock mode".to_string())
        };

        data.close().await;
        match result {
            Ok(true) => {
                let _ = completed.send_one(().into()).await;
            }
            Ok(false) => {}
            Err(reason) => {
                let _ = failed.send_one(().into()).await;
                let _ = error.send_one(reason.into()).await;
            }
        }
    }
    let _ = finished.send_one(().into()).await;
}
