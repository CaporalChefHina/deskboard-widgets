//! Linear integration: the API key (Credential Manager) and the GraphQL client.

pub mod cache;
pub mod client;
pub mod queries;
pub mod schedule;
pub mod secret;
pub mod sync;

use std::sync::Mutex;

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::error::{AppError, AppResult, ErrorCode};
use client::LinearClient;
use secret::SecretStore;

pub struct LinearState {
    pub client: LinearClient,
    pub store: Box<dyn SecretStore>,
    /// Owner of the key, remembered after a successful check (never the key itself).
    viewer: Mutex<Option<String>>,
}

impl LinearState {
    pub fn new(client: LinearClient, store: Box<dyn SecretStore>) -> Self {
        Self {
            client,
            store,
            viewer: Mutex::new(None),
        }
    }

    /// The stored key, or `LinearKeyMissing`.
    pub fn key(&self) -> AppResult<String> {
        self.store
            .get()?
            .ok_or_else(|| AppError::new(ErrorCode::LinearKeyMissing))
    }

    fn set_viewer(&self, viewer: Option<String>) {
        *self.viewer.lock().unwrap_or_else(|e| e.into_inner()) = viewer;
    }

    pub fn status(&self) -> AppResult<LinearStatus> {
        Ok(LinearStatus {
            configured: self.store.get()?.is_some(),
            viewer: self
                .viewer
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
        })
    }

    /// Checks the key against Linear, then stores it. A refused key is not stored.
    pub async fn save_key(&self, key: &str) -> AppResult<LinearStatus> {
        let key = key.trim();
        if key.is_empty() {
            return Err(AppError::new(ErrorCode::LinearKeyInvalid));
        }
        let viewer = self.client.viewer_name(key).await?;
        self.store.set(key)?;
        self.set_viewer(Some(viewer));
        self.status()
    }

    pub fn delete_key(&self) -> AppResult<LinearStatus> {
        self.store.delete()?;
        self.set_viewer(None);
        self.status()
    }
}

/// What the front may know about the key: whether there is one and whose it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LinearStatus {
    pub configured: bool,
    pub viewer: Option<String>,
}

#[tauri::command]
pub fn linear_status(state: State<'_, LinearState>) -> AppResult<LinearStatus> {
    state.status()
}

#[tauri::command]
pub async fn set_linear_key(state: State<'_, LinearState>, key: String) -> AppResult<LinearStatus> {
    state.save_key(&key).await
}

#[tauri::command]
pub fn delete_linear_key(state: State<'_, LinearState>) -> AppResult<LinearStatus> {
    state.delete_key()
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::secret::MemoryStore;
    use super::*;

    async fn state_with(template: ResponseTemplate) -> (MockServer, LinearState) {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(template)
            .mount(&server)
            .await;
        let state = LinearState::new(
            LinearClient::new(server.uri()),
            Box::new(MemoryStore::default()),
        );
        (server, state)
    }

    #[tokio::test]
    async fn a_valid_key_is_stored_and_its_owner_shown() {
        let (_s, state) = state_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "viewer": { "name": "Hina" } } })),
        )
        .await;
        let status = state.save_key("  lin_api_ok \n").await.unwrap();
        assert_eq!(
            status,
            LinearStatus {
                configured: true,
                viewer: Some("Hina".into())
            }
        );
        assert_eq!(state.key().unwrap(), "lin_api_ok");
    }

    #[tokio::test]
    async fn a_refused_key_is_not_stored() {
        let (_s, state) = state_with(ResponseTemplate::new(401)).await;
        let err = state.save_key("lin_api_bad").await.unwrap_err();
        assert_eq!(err.code, ErrorCode::LinearKeyInvalid);
        assert!(!state.status().unwrap().configured);
        assert_eq!(state.key().unwrap_err().code, ErrorCode::LinearKeyMissing);
    }

    #[tokio::test]
    async fn errors_never_contain_the_key() {
        let (_s, state) = state_with(ResponseTemplate::new(401)).await;
        let err = state.save_key("lin_api_secret_value").await.unwrap_err();
        assert!(!format!("{err:?}").contains("lin_api_secret_value"));
    }

    #[tokio::test]
    async fn deleting_forgets_the_key_and_its_owner() {
        let (_s, state) = state_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "viewer": { "name": "Hina" } } })),
        )
        .await;
        state.save_key("lin_api_ok").await.unwrap();
        assert_eq!(
            state.delete_key().unwrap(),
            LinearStatus {
                configured: false,
                viewer: None
            }
        );
    }
}
