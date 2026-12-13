//! Minimal Linear GraphQL client (https://api.linear.app/graphql). All calls are made
//! from Rust with the key from the Credential Manager; the front never sees the key.

use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::error::{AppError, ErrorCode};

pub const LINEAR_ENDPOINT: &str = "https://api.linear.app/graphql";
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LinearError {
    #[error("the API key was refused")]
    InvalidKey,
    /// Rate limited; `retry_after` in seconds when the server says.
    #[error("rate limited")]
    RateLimited { retry_after: Option<u64> },
    #[error("Linear could not be reached: {0}")]
    Unreachable(String),
    #[error("Linear returned an error: {0}")]
    Api(String),
}

impl From<LinearError> for AppError {
    fn from(e: LinearError) -> Self {
        let code = match e {
            LinearError::InvalidKey => ErrorCode::LinearKeyInvalid,
            LinearError::RateLimited { .. } => ErrorCode::LinearRateLimited,
            LinearError::Unreachable(_) => ErrorCode::LinearUnreachable,
            LinearError::Api(_) => ErrorCode::LinearApi,
        };
        AppError::with_detail(code, e.to_string())
    }
}

#[derive(Clone)]
pub struct LinearClient {
    http: reqwest::Client,
    endpoint: String,
}

#[derive(Deserialize)]
struct GraphqlResponse<T> {
    data: Option<T>,
    #[serde(default)]
    errors: Vec<GraphqlError>,
}

#[derive(Deserialize)]
struct GraphqlError {
    message: String,
    #[serde(default)]
    extensions: Value,
}

impl LinearClient {
    pub fn new(endpoint: impl Into<String>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .user_agent(concat!("Deskboard/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("the HTTP client configuration is valid");
        Self {
            http,
            endpoint: endpoint.into(),
        }
    }

    /// Runs one GraphQL query. Personal API keys go in `Authorization` without `Bearer`.
    pub async fn query<T: DeserializeOwned>(
        &self,
        key: &str,
        query: &str,
        variables: Value,
    ) -> Result<T, LinearError> {
        let response = self
            .http
            .post(&self.endpoint)
            .header("Authorization", key)
            .json(&json!({ "query": query, "variables": variables }))
            .send()
            .await
            .map_err(|e| LinearError::Unreachable(e.without_url().to_string()))?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(LinearError::InvalidKey);
        }
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok());
            return Err(LinearError::RateLimited { retry_after });
        }
        let body: GraphqlResponse<T> = response
            .json()
            .await
            .map_err(|e| LinearError::Api(e.without_url().to_string()))?;
        if let Some(error) = body.errors.first() {
            let code = error.extensions.get("code").and_then(Value::as_str);
            return Err(match code {
                Some("AUTHENTICATION_ERROR") => LinearError::InvalidKey,
                Some("RATELIMITED") => LinearError::RateLimited { retry_after: None },
                _ => LinearError::Api(error.message.clone()),
            });
        }
        body.data
            .ok_or_else(|| LinearError::Api("empty response".into()))
    }

    /// Name of the key's owner: the cheapest call that proves a key works.
    pub async fn viewer_name(&self, key: &str) -> Result<String, LinearError> {
        #[derive(Deserialize)]
        struct Data {
            viewer: Viewer,
        }
        #[derive(Deserialize)]
        struct Viewer {
            name: String,
        }
        let data: Data = self
            .query(key, "query Viewer { viewer { name } }", json!({}))
            .await?;
        Ok(data.viewer.name)
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{header, method};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    async fn server_answering(template: ResponseTemplate) -> (MockServer, LinearClient) {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(template)
            .mount(&server)
            .await;
        let client = LinearClient::new(server.uri());
        (server, client)
    }

    #[tokio::test]
    async fn sends_the_key_without_bearer_and_reads_the_viewer() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(header("Authorization", "lin_api_test"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "data": { "viewer": { "name": "Hina" } } })),
            )
            .mount(&server)
            .await;
        let client = LinearClient::new(server.uri());
        assert_eq!(client.viewer_name("lin_api_test").await.unwrap(), "Hina");
    }

    #[tokio::test]
    async fn a_refused_key_is_invalid() {
        for template in [
            ResponseTemplate::new(401),
            ResponseTemplate::new(200).set_body_json(json!({
                "errors": [{ "message": "Authentication required", "extensions": { "code": "AUTHENTICATION_ERROR" } }]
            })),
        ] {
            let (_server, client) = server_answering(template).await;
            assert_eq!(client.viewer_name("bad").await, Err(LinearError::InvalidKey));
        }
    }

    #[tokio::test]
    async fn rate_limits_carry_the_retry_delay() {
        let (_server, client) =
            server_answering(ResponseTemplate::new(429).insert_header("retry-after", "42")).await;
        assert_eq!(
            client.viewer_name("k").await,
            Err(LinearError::RateLimited {
                retry_after: Some(42)
            })
        );
    }

    #[tokio::test]
    async fn graphql_errors_become_api_errors() {
        let (_server, client) = server_answering(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "errors": [{ "message": "Project not found" }] })),
        )
        .await;
        assert_eq!(
            client.viewer_name("k").await,
            Err(LinearError::Api("Project not found".into()))
        );
    }

    #[tokio::test]
    async fn an_unreachable_server_is_reported_as_such() {
        let client = LinearClient::new("http://127.0.0.1:9/graphql");
        assert!(matches!(
            client.viewer_name("k").await,
            Err(LinearError::Unreachable(_))
        ));
    }
}
