//! Exchanges base64-wrapped FinTS messages over HTTPS.

use std::time::Duration;

use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{Client, ClientBuilder, StatusCode, Url, header::CONTENT_TYPE, redirect, retry};
use thiserror::Error;

use super::Transport;

/// Limits the HTTP entity, including any base64 line breaks, before decoding.
const MAX_REPLY_BYTES: usize = 16 * 1024 * 1024;

/// Sends messages to one HTTPS endpoint using certificate-validated TLS.
pub struct HttpsTransport {
    /// Executes one POST per exchange.
    client: Client,
    /// Identifies the configured bank endpoint.
    endpoint: Url,
}

/// Describes an HTTPS exchange failure without exposing URLs or message data.
#[derive(Debug, Error)]
pub enum HttpsError {
    /// The URL is not an absolute HTTPS endpoint without embedded credentials.
    #[error("invalid HTTPS endpoint")]
    Endpoint,
    /// The HTTP client could not be initialized.
    #[error("failed to initialize HTTPS client")]
    Client,
    /// The POST failed before response headers were available.
    #[error("HTTPS request failed")]
    Request,
    /// The server did not return a success status.
    #[error("unexpected HTTP status {0}")]
    Status(StatusCode),
    /// The HTTP entity exceeded the encoded reply size limit.
    #[error("reply exceeds transport size limit")]
    TooLarge,
    /// Reading the HTTP entity failed.
    #[error("failed to read HTTPS reply")]
    Body,
    /// The entity did not contain standard base64.
    #[error("invalid base64 reply")]
    Base64,
}

/// Configures a single attempt without redirect or stale-connection replay.
fn client_builder() -> ClientBuilder {
    Client::builder()
        .https_only(true)
        .http1_only()
        .pool_max_idle_per_host(0)
        .redirect(redirect::Policy::none())
        .retry(retry::never())
        .timeout(Duration::from_secs(60))
}

impl HttpsTransport {
    /// Configures the endpoint without contacting it.
    ///
    /// Replies are limited to 16 MiB before base64 decoding.
    pub fn new(endpoint: &str) -> Result<Self, HttpsError> {
        let endpoint = Url::parse(endpoint).map_err(|_| HttpsError::Endpoint)?;
        if endpoint.scheme() != "https"
            || endpoint.host().is_none()
            || !endpoint.username().is_empty()
            || endpoint.password().is_some()
        {
            return Err(HttpsError::Endpoint);
        }
        let client = client_builder().build().map_err(|_| HttpsError::Client)?;
        Ok(Self { client, endpoint })
    }
}

impl Transport for HttpsTransport {
    type Error = HttpsError;

    #[tracing::instrument(name = "https_exchange", level = "debug", skip_all)]
    async fn exchange(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
        tracing::debug!(request_bytes = request.len(), "sending FinTS request");
        let reply = self
            .client
            .post(self.endpoint.clone())
            .header(CONTENT_TYPE, "text/plain")
            .body(STANDARD.encode(request))
            .send()
            .await
            .map_err(|_| {
                tracing::warn!("HTTPS request failed; delivery unknown");
                HttpsError::Request
            })?;
        let status = reply.status().as_u16();
        let result = read_reply(reply, MAX_REPLY_BYTES).await;
        match &result {
            Ok(message) => {
                tracing::debug!(status, reply_bytes = message.len(), "received FinTS reply");
            }
            Err(error) => tracing::warn!(status, reason = %error, "unusable HTTPS reply"),
        }
        result
    }
}

/// Bounds the encoded entity even when the server omits its length.
async fn read_reply(mut reply: reqwest::Response, limit: usize) -> Result<Vec<u8>, HttpsError> {
    if !reply.status().is_success() {
        return Err(HttpsError::Status(reply.status()));
    }
    if reply.content_length().is_some_and(|len| len > limit as u64) {
        return Err(HttpsError::TooLarge);
    }
    let mut body = Vec::new();
    while let Some(chunk) = reply.chunk().await.map_err(|_| HttpsError::Body)? {
        if chunk.len() > limit - body.len() {
            return Err(HttpsError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    body.retain(|b| !b.is_ascii_whitespace());
    STANDARD.decode(body).map_err(|_| HttpsError::Base64)
}

#[cfg(test)]
mod tests {
    use reqwest::{Client, StatusCode, Url};
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    use super::{HttpsError, HttpsTransport, Transport, client_builder, read_reply};

    /// Serves one fixed response and checks the actual request on loopback.
    async fn fixture(response: &[u8]) -> Result<Vec<u8>, HttpsError> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind fixture");
        let transport = HttpsTransport {
            client: client_builder()
                .https_only(false)
                .no_proxy()
                .build()
                .expect("fixture client"),
            endpoint: Url::parse(&format!(
                "http://{}/fints",
                listener.local_addr().expect("fixture address")
            ))
            .expect("fixture URL"),
        };
        let serve = async {
            let (socket, _) = listener.accept().await.expect("accept POST");
            drop(listener);
            let mut socket = BufReader::new(socket);
            let mut header = String::new();
            while !header.ends_with("\r\n\r\n") {
                assert_ne!(
                    socket
                        .read_line(&mut header)
                        .await
                        .expect("request headers"),
                    0
                );
            }
            assert!(header.starts_with("POST /fints HTTP/1.1\r\n"));
            assert!(
                header
                    .to_ascii_lowercase()
                    .contains("\r\ncontent-type: text/plain\r\n")
            );
            assert!(
                header
                    .to_ascii_lowercase()
                    .contains("\r\ncontent-length: 4\r\n")
            );
            let mut body = [0; 4];
            socket.read_exact(&mut body).await.expect("request body");
            assert_eq!(&body, b"AP8=");
            socket
                .get_mut()
                .write_all(response)
                .await
                .expect("fixture response");
        };
        tokio::join!(transport.exchange(&[0, 255]), serve).0
    }

    #[test]
    fn rejects_plaintext_endpoint_before_io() {
        assert!(matches!(
            HttpsTransport::new("http://localhost/fints"),
            Err(HttpsError::Endpoint)
        ));
    }

    #[tokio::test]
    async fn binary_round_trip_and_invalid_base64() {
        assert_eq!(
            fixture(b"HTTP/1.1 200 OK\r\n\r\n/w\r\nA=")
                .await
                .expect("binary reply"),
            [255, 0]
        );
        assert!(matches!(
            fixture(b"HTTP/1.1 200 OK\r\n\r\n!!!!").await,
            Err(HttpsError::Base64)
        ));
    }

    #[tokio::test]
    async fn declines_post_redirect_without_following_location() {
        assert!(matches!(
            fixture(b"HTTP/1.1 307 Temporary Redirect\r\nLocation: /again\r\n\r\n").await,
            Err(HttpsError::Status(StatusCode::TEMPORARY_REDIRECT))
        ));
    }

    #[tokio::test]
    async fn bounds_reply_without_content_length_before_stripping_whitespace() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind fixture");
        let url = format!("http://{}", listener.local_addr().expect("fixture address"));
        let serve = async {
            let (mut socket, _) = listener.accept().await.expect("accept fixture");
            let mut reader = BufReader::new(&mut socket);
            let mut header = String::new();
            while !header.ends_with("\r\n\r\n") {
                assert_ne!(
                    reader
                        .read_line(&mut header)
                        .await
                        .expect("request headers"),
                    0
                );
            }
            socket.write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nYQ==\r\n1\r\n \r\n0\r\n\r\n").await.expect("chunked response");
        };
        let receive = async {
            let reply = Client::builder()
                .no_proxy()
                .build()
                .expect("client")
                .get(url)
                .send()
                .await
                .expect("fixture reply");
            read_reply(reply, 4).await
        };
        assert!(matches!(
            tokio::join!(receive, serve).0,
            Err(HttpsError::TooLarge)
        ));
    }
}
