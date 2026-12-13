//! Where the Linear API key lives: the Windows Credential Manager, through `keyring`.
//! Never in `config.json`, never sent to the front, never logged.

use std::sync::Mutex;

use crate::error::{AppError, AppResult, ErrorCode};

pub trait SecretStore: Send + Sync {
    fn get(&self) -> AppResult<Option<String>>;
    fn set(&self, secret: &str) -> AppResult<()>;
    fn delete(&self) -> AppResult<()>;
}

fn store_error(e: keyring::Error) -> AppError {
    // The keyring error never contains the secret itself.
    AppError::with_detail(ErrorCode::SecretStore, e.to_string())
}

/// The Credential Manager entry `<service>` / `<user>` (`linear-api-key` by default).
pub struct KeyringStore {
    service: String,
    user: &'static str,
}

impl KeyringStore {
    const LINEAR_USER: &'static str = "linear-api-key";
    pub const GITHUB_USER: &'static str = "github-token";

    /// The Linear API key. Debug builds use their own entry, so development never
    /// touches the real key.
    pub fn for_app(identifier: &str) -> Self {
        Self::for_app_user(identifier, Self::LINEAR_USER)
    }

    /// Another secret of the app, under the entry name `user`.
    pub fn for_app_user(identifier: &str, user: &'static str) -> Self {
        let service = if cfg!(debug_assertions) && !identifier.ends_with(".dev") {
            format!("{identifier}.dev")
        } else {
            identifier.to_owned()
        };
        Self { service, user }
    }

    fn entry(&self) -> AppResult<keyring::Entry> {
        keyring::Entry::new(&self.service, self.user).map_err(store_error)
    }
}

impl SecretStore for KeyringStore {
    fn get(&self) -> AppResult<Option<String>> {
        match self.entry()?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(store_error(e)),
        }
    }

    fn set(&self, secret: &str) -> AppResult<()> {
        self.entry()?.set_password(secret).map_err(store_error)
    }

    fn delete(&self) -> AppResult<()> {
        match self.entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(store_error(e)),
        }
    }
}

/// In-memory store for tests.
#[derive(Default)]
pub struct MemoryStore(Mutex<Option<String>>);

impl SecretStore for MemoryStore {
    fn get(&self) -> AppResult<Option<String>> {
        Ok(self.0.lock().unwrap_or_else(|e| e.into_inner()).clone())
    }

    fn set(&self, secret: &str) -> AppResult<()> {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(secret.to_owned());
        Ok(())
    }

    fn delete(&self) -> AppResult<()> {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_builds_use_a_separate_entry() {
        let store = KeyringStore::for_app("com.caporalchefhina.deskboard");
        if cfg!(debug_assertions) {
            assert_eq!(store.service, "com.caporalchefhina.deskboard.dev");
        }
        let dev = KeyringStore::for_app("com.caporalchefhina.deskboard.dev");
        assert_eq!(dev.service, "com.caporalchefhina.deskboard.dev");
    }

    #[test]
    fn memory_store_round_trips() {
        let store = MemoryStore::default();
        assert_eq!(store.get().unwrap(), None);
        store.set("lin_api_x").unwrap();
        assert_eq!(store.get().unwrap().as_deref(), Some("lin_api_x"));
        store.delete().unwrap();
        assert_eq!(store.get().unwrap(), None);
    }
}
