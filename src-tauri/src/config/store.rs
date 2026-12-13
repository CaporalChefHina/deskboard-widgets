//! Loading and saving `config.json`: atomic writes, `.bak` copy, recovery, single writer.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use super::migrate::{MigrateError, migrate};
use super::schema::Config;
use crate::error::{AppError, AppResult, ErrorCode};

pub const CONFIG_FILE: &str = "config.json";
pub const BACKUP_FILE: &str = "config.json.bak";
const TEMP_FILE: &str = "config.json.tmp";
pub const CONFIG_DIR_ENV: &str = "DESKBOARD_CONFIG_DIR";

/// Where the config lives: `DESKBOARD_CONFIG_DIR` if set, else `<app data>/dev` for debug
/// builds (so development never touches the real config), else `<app data>`.
pub fn resolve_config_dir(env: Option<OsString>, app_data: &Path, debug: bool) -> PathBuf {
    match env.filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None if debug => app_data.join("dev"),
        None => app_data.to_path_buf(),
    }
}

/// How the config was obtained, when it is worth telling the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadNotice {
    /// `config.json` was unreadable; it was set aside and `.bak` was used.
    RecoveredFromBackup,
    /// Neither file was readable; both were set aside and defaults are used.
    Reset,
    /// The file comes from a newer app: shown read-only, never overwritten.
    TooNew,
}

impl LoadNotice {
    pub fn code(self) -> ErrorCode {
        match self {
            Self::RecoveredFromBackup => ErrorCode::ConfigRecoveredFromBackup,
            Self::Reset => ErrorCode::ConfigReset,
            Self::TooNew => ErrorCode::ConfigTooNew,
        }
    }
}

#[derive(Debug)]
enum ReadError {
    Missing,
    Unreadable(String),
    TooNew,
}

fn read_config(path: &Path) -> Result<(Config, bool), ReadError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(ReadError::Missing),
        Err(e) => return Err(ReadError::Unreadable(e.to_string())),
    };
    let value = serde_json::from_str(&text).map_err(|e| ReadError::Unreadable(e.to_string()))?;
    let migrated = migrate(value).map_err(|e| match e {
        MigrateError::TooNew { .. } => ReadError::TooNew,
        other => ReadError::Unreadable(other.to_string()),
    })?;
    let was_migrated = migrated.from_version != super::schema::CURRENT_VERSION;
    let mut config: Config =
        serde_json::from_value(migrated.value).map_err(|e| ReadError::Unreadable(e.to_string()))?;
    config.normalize();
    Ok((config, was_migrated))
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Moves an unreadable file out of the way, keeping it for inspection.
fn set_aside(path: &Path, label: &str) -> io::Result<PathBuf> {
    let target = path.with_file_name(format!("config.{label}-{}.json", timestamp()));
    fs::rename(path, &target)?;
    Ok(target)
}

/// Writes `bytes` to `dir/CONFIG_FILE` atomically, copying the previous file to `.bak` first.
fn write_atomically(dir: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let temp = dir.join(TEMP_FILE);
    {
        let mut file = fs::File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    let target = dir.join(CONFIG_FILE);
    if target.exists() {
        fs::copy(&target, dir.join(BACKUP_FILE))?;
    }
    // On Windows, std::fs::rename replaces an existing target (MoveFileExW REPLACE_EXISTING).
    fs::rename(&temp, &target)
}

fn write_error(e: impl ToString) -> AppError {
    AppError::with_detail(ErrorCode::ConfigWrite, e.to_string())
}

pub struct ConfigStore {
    dir: PathBuf,
    state: Mutex<State>,
}

struct State {
    config: Config,
    notice: Option<LoadNotice>,
    /// Why `config.json` was unreadable, for the tooltip of the notice.
    notice_detail: Option<String>,
}

impl ConfigStore {
    /// Loads the config from `dir`, creating it from `defaults` on first launch.
    pub fn load(dir: PathBuf, defaults: impl FnOnce() -> Config) -> AppResult<Self> {
        let main = dir.join(CONFIG_FILE);
        let mut detail = None;
        let (config, notice, needs_write) = match read_config(&main) {
            Ok((config, migrated)) => (config, None, migrated),
            Err(ReadError::Missing) => (defaults(), None, true),
            Err(ReadError::TooNew) => (defaults(), Some(LoadNotice::TooNew), false),
            Err(ReadError::Unreadable(reason)) => {
                set_aside(&main, "corrupt").map_err(write_error)?;
                detail = Some(reason);
                let backup = dir.join(BACKUP_FILE);
                match read_config(&backup) {
                    Ok((config, _)) => (config, Some(LoadNotice::RecoveredFromBackup), true),
                    Err(ReadError::TooNew) => (defaults(), Some(LoadNotice::TooNew), false),
                    Err(error) => {
                        if !matches!(error, ReadError::Missing) {
                            set_aside(&backup, "corrupt-bak").map_err(write_error)?;
                        }
                        (defaults(), Some(LoadNotice::Reset), true)
                    }
                }
            }
        };
        let store = Self {
            dir,
            state: Mutex::new(State {
                config,
                notice,
                notice_detail: detail,
            }),
        };
        if needs_write {
            let config = store.get();
            store.write(&config)?;
        }
        Ok(store)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        // A panic while holding the lock cannot leave the config half-written in memory:
        // it is only ever replaced whole.
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn get(&self) -> Config {
        self.lock().config.clone()
    }

    pub fn notice(&self) -> Option<LoadNotice> {
        self.lock().notice
    }

    /// The load notice as an error for the front, with the parse error as detail.
    pub fn notice_error(&self) -> Option<AppError> {
        let state = self.lock();
        state.notice.map(|n| AppError {
            code: n.code(),
            detail: state.notice_detail.clone(),
        })
    }

    fn write(&self, config: &Config) -> AppResult<()> {
        let bytes = serde_json::to_vec_pretty(config).map_err(write_error)?;
        write_atomically(&self.dir, &bytes).map_err(write_error)
    }

    /// Normalizes, persists and returns the new config. Refused while the file on disk
    /// comes from a newer version of the app.
    pub fn save(&self, config: Config) -> AppResult<Config> {
        let mut state = self.lock();
        self.save_locked(&mut state, config)
    }

    /// Applies `change` to the current config and saves it, under the same lock, so two
    /// windows changing different fields cannot overwrite each other.
    pub fn update(&self, change: impl FnOnce(&mut Config)) -> AppResult<Config> {
        let mut state = self.lock();
        let mut config = state.config.clone();
        change(&mut config);
        self.save_locked(&mut state, config)
    }

    fn save_locked(&self, state: &mut State, mut config: Config) -> AppResult<Config> {
        if state.notice == Some(LoadNotice::TooNew) {
            return Err(ErrorCode::ConfigTooNew.into());
        }
        config.version = super::schema::CURRENT_VERSION;
        config.normalize();
        self.write(&config)?;
        state.config = config.clone();
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::schema::{Widget, WidgetDefaults};

    fn sample() -> Config {
        let mut config = Config::default();
        config.widgets.push(Widget::new(
            "Projet",
            &WidgetDefaults::default(),
            10.0,
            20.0,
        ));
        config
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn resolves_the_config_dir() {
        let app = Path::new("C:/AppData/deskboard");
        assert_eq!(
            resolve_config_dir(Some("D:/cfg".into()), app, true),
            PathBuf::from("D:/cfg")
        );
        assert_eq!(
            resolve_config_dir(Some("".into()), app, true),
            app.join("dev")
        );
        assert_eq!(resolve_config_dir(None, app, true), app.join("dev"));
        assert_eq!(resolve_config_dir(None, app, false), app.to_path_buf());
    }

    #[test]
    fn first_launch_writes_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::load(dir.path().into(), sample).unwrap();
        assert_eq!(store.get(), sample_normalized(&store));
        assert_eq!(files(dir.path()), [CONFIG_FILE]);
        assert_eq!(store.notice(), None);
    }

    fn sample_normalized(store: &ConfigStore) -> Config {
        // ids are random: compare against what was saved
        let text = fs::read_to_string(store.dir().join(CONFIG_FILE)).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn save_round_trips_and_keeps_the_previous_file_as_backup() {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::load(dir.path().into(), sample).unwrap();
        let first = store.get();

        let saved = store
            .update(|c| c.widgets[0].name = "Renommé".into())
            .unwrap();

        let reloaded = ConfigStore::load(dir.path().into(), Config::default).unwrap();
        assert_eq!(reloaded.get(), saved);
        let backup: Config =
            serde_json::from_str(&fs::read_to_string(dir.path().join(BACKUP_FILE)).unwrap())
                .unwrap();
        assert_eq!(backup, first);
        assert_eq!(files(dir.path()), [CONFIG_FILE, BACKUP_FILE]);
    }

    #[test]
    fn a_corrupt_file_is_set_aside_and_the_backup_is_used() {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::load(dir.path().into(), sample).unwrap();
        let good = store
            .update(|c| c.settings.linear_refresh_minutes = 30)
            .unwrap();
        drop(store);
        // .bak now holds the first version; config.json the second. Corrupt the main file.
        fs::write(dir.path().join(CONFIG_FILE), "{ not json").unwrap();

        let store = ConfigStore::load(dir.path().into(), Config::default).unwrap();

        assert_eq!(store.notice(), Some(LoadNotice::RecoveredFromBackup));
        assert_eq!(store.get().widgets, good.widgets);
        assert!(
            store.get().settings.linear_refresh_minutes != 30,
            "the backup is the previous version"
        );
        let names = files(dir.path());
        assert!(names.iter().any(|n| n.starts_with("config.corrupt-")));
        assert!(names.contains(&CONFIG_FILE.to_string()));
    }

    #[test]
    fn with_both_files_corrupt_it_starts_over_without_deleting_anything() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(CONFIG_FILE), "[]").unwrap();
        fs::write(dir.path().join(BACKUP_FILE), "nope").unwrap();

        let store = ConfigStore::load(dir.path().into(), sample).unwrap();

        assert_eq!(store.notice(), Some(LoadNotice::Reset));
        assert_eq!(store.get().widgets.len(), 1);
        let names = files(dir.path());
        assert!(names.iter().any(|n| n.starts_with("config.corrupt-")));
        assert!(names.iter().any(|n| n.starts_with("config.corrupt-bak-")));
    }

    #[test]
    fn a_file_from_a_newer_app_is_never_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let future = r#"{ "version": 999, "widgets": [] }"#;
        fs::write(dir.path().join(CONFIG_FILE), future).unwrap();

        let store = ConfigStore::load(dir.path().into(), sample).unwrap();

        assert_eq!(store.notice(), Some(LoadNotice::TooNew));
        assert_eq!(
            store.save(sample()).unwrap_err().code,
            ErrorCode::ConfigTooNew
        );
        assert_eq!(
            fs::read_to_string(dir.path().join(CONFIG_FILE)).unwrap(),
            future
        );
    }

    #[test]
    fn missing_fields_are_filled_and_the_file_loads() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(CONFIG_FILE), r#"{ "version": 1 }"#).unwrap();
        let store = ConfigStore::load(dir.path().into(), sample).unwrap();
        assert_eq!(store.notice(), None);
        assert_eq!(store.get(), Config::default());
    }

    #[test]
    fn save_normalizes_before_writing() {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::load(dir.path().into(), sample).unwrap();
        let saved = store
            .update(|c| c.widgets[0].window.opacity = 42.0)
            .unwrap();
        assert_eq!(saved.widgets[0].window.opacity, 1.0);
    }

    #[test]
    fn no_temporary_file_is_left_behind() {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::load(dir.path().into(), sample).unwrap();
        store
            .update(|c| c.settings.linear_refresh_minutes = 30)
            .unwrap();
        assert!(!dir.path().join(TEMP_FILE).exists());
    }
}
