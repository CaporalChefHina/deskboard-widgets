//! Minimal GitHub REST client (https://api.github.com): who owns a token, and creating an
//! issue. The token comes from the Credential Manager; the front never sees it.

use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

use crate::error::{AppError, ErrorCode};

pub const GITHUB_API: &str = "https://api.github.com";
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GithubError {
    #[error("the token was refused")]
    InvalidToken,
    #[error("GitHub could not be reached: {0}")]
    Unreachable(String),
    #[error("GitHub returned an error: {0}")]
    Api(String),
}

impl From<GithubError> for AppError {
    fn from(e: GithubError) -> Self {
        let code = match e {
            GithubError::InvalidToken => ErrorCode::GithubTokenInvalid,
            GithubError::Unreachable(_) => ErrorCode::GithubUnreachable,
            GithubError::Api(_) => ErrorCode::GithubApi,
        };
        AppError::with_detail(code, e.to_string())
    }
}

/// A created issue: its number and address.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CreatedIssue {
    pub number: u64,
    pub html_url: String,
}

/// `owner/name` of a repository, checked: GitHub's characters only, one slash.
pub fn parse_repo(repo: &str) -> Option<(&str, &str)> {
    let (owner, name) = repo.trim().split_once('/')?;
    let valid = |s: &str| {
        !s.is_empty()
            && s != "."
            && s != ".."
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (valid(owner) && valid(name)).then_some((owner, name))
}

#[derive(Clone)]
pub struct GithubClient {
    http: reqwest::Client,
    base: String,
}

impl GithubClient {
    pub fn new(base: impl Into<String>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .user_agent(concat!("Deskboard/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("the HTTP client configuration is valid");
        Self {
            http,
            base: base.into(),
        }
    }

    fn request(&self, method: reqwest::Method, path: &str, token: &str) -> reqwest::RequestBuilder {
        self.http
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
    }

    async fn send<T: serde::de::DeserializeOwned>(
        request: reqwest::RequestBuilder,
    ) -> Result<T, GithubError> {
        let response = request
            .send()
            .await
            .map_err(|e| GithubError::Unreachable(e.without_url().to_string()))?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(GithubError::InvalidToken);
        }
        if !status.is_success() {
            #[derive(Deserialize)]
            struct Message {
                message: String,
            }
            let message = response
                .json::<Message>()
                .await
                .map(|m| m.message)
                .unwrap_or_default();
            return Err(GithubError::Api(format!("{} {message}", status.as_u16())));
        }
        response
            .json()
            .await
            .map_err(|e| GithubError::Api(e.without_url().to_string()))
    }

    /// Login of the token's owner: the cheapest call that proves a token works.
    pub async fn viewer_login(&self, token: &str) -> Result<String, GithubError> {
        #[derive(Deserialize)]
        struct User {
            login: String,
        }
        let user: User = Self::send(self.request(reqwest::Method::GET, "/user", token)).await?;
        Ok(user.login)
    }

    /// Creates an issue in `owner/name`.
    pub async fn create_issue(
        &self,
        token: &str,
        (owner, name): (&str, &str),
        title: &str,
        body: &str,
    ) -> Result<CreatedIssue, GithubError> {
        let path = format!("/repos/{owner}/{name}/issues");
        Self::send(
            self.request(reqwest::Method::POST, &path, token)
                .json(&json!({ "title": title, "body": body })),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{body_partial_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    #[test]
    fn repositories_are_owner_slash_name() {
        assert_eq!(
            parse_repo(" CaporalChefHina/deskboard "),
            Some(("CaporalChefHina", "deskboard"))
        );
        assert_eq!(parse_repo("a/b.c-d_e"), Some(("a", "b.c-d_e")));
        for bad in [
            "",
            "deskboard",
            "a/",
            "/b",
            "a/b/c",
            "a/../b",
            "a b/c",
            "a/..",
            "a/?x",
        ] {
            assert_eq!(parse_repo(bad), None, "{bad}");
        }
    }

    #[tokio::test]
    async fn creates_an_issue_with_the_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/repos/o/r/issues"))
            .and(header("Authorization", "Bearer ghp_test"))
            .and(body_partial_json(
                json!({ "title": "[Deskboard] Fix it", "body": "Details" }),
            ))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({
                "number": 4, "html_url": "https://github.com/o/r/issues/4"
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = GithubClient::new(server.uri());
        let created = client
            .create_issue("ghp_test", ("o", "r"), "[Deskboard] Fix it", "Details")
            .await
            .unwrap();
        assert_eq!(created.number, 4);
        assert_eq!(created.html_url, "https://github.com/o/r/issues/4");
    }

    #[tokio::test]
    async fn a_refused_token_is_invalid_and_other_failures_are_api_errors() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/user"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(404).set_body_json(json!({ "message": "Not Found" })),
            )
            .mount(&server)
            .await;
        let client = GithubClient::new(server.uri());
        assert_eq!(
            client.viewer_login("bad").await,
            Err(GithubError::InvalidToken)
        );
        assert_eq!(
            client.create_issue("t", ("o", "gone"), "x", "").await,
            Err(GithubError::Api("404 Not Found".into()))
        );
    }

    #[tokio::test]
    async fn an_unreachable_server_is_reported_as_such() {
        let client = GithubClient::new("http://127.0.0.1:9");
        assert!(matches!(
            client.viewer_login("t").await,
            Err(GithubError::Unreachable(_))
        ));
    }
}
