//! Persistent configuration: schema, migrations, storage and the Tauri commands over them.

pub mod legacy_todos;
pub mod migrate;
pub mod schema;
pub mod store;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use ts_rs::TS;

pub use schema::Config;
pub use store::ConfigStore;

use crate::error::{AppError, AppResult};

/// What the front receives at startup: the config, plus a notice if it had to be recovered.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConfigSnapshot {
    pub config: Config,
    pub notice: Option<AppError>,
}

#[tauri::command]
pub fn get_config(store: State<'_, ConfigStore>) -> ConfigSnapshot {
    ConfigSnapshot {
        config: store.get(),
        notice: store.notice_error(),
    }
}

/// Event sent to every window after the config changes, with the new config.
pub const CONFIG_CHANGED_EVENT: &str = "config-changed";

#[tauri::command]
pub fn save_config(
    app: AppHandle,
    store: State<'_, ConfigStore>,
    config: Config,
) -> AppResult<Config> {
    let saved = store.save(config)?;
    on_config_changed(&app, &saved);
    Ok(saved)
}

/// Propagates a saved config to the tray and to every open window.
pub fn on_config_changed(app: &AppHandle, config: &Config) {
    crate::windows::apply_layout(app, config);
    if let Err(e) = crate::tray::refresh(app, config) {
        eprintln!("could not refresh the tray menu: {e}");
    }
    if let Err(e) = app.emit(CONFIG_CHANGED_EVENT, config) {
        eprintln!("could not broadcast the config change: {e}");
    }
}

/// Replaces the global settings only, so widget geometry saved meanwhile is kept.
#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    store: State<'_, ConfigStore>,
    settings: schema::Settings,
) -> AppResult<Config> {
    let saved = store.update(|c| c.settings = settings)?;
    on_config_changed(&app, &saved);
    Ok(saved)
}

// Window-creating commands are async: on Windows, creating a window from a synchronous
// command deadlocks the event loop.

/// Size of one desktop icon cell (logical pixels): widgets lay their modules out on it.
#[tauri::command]
pub fn grid_cell(app: AppHandle) -> crate::grid::Cell {
    crate::windows::current_cell(&app)
}

/// Adds a 4 × 2 widget, which opens its editor.
#[tauri::command]
pub async fn create_widget(app: AppHandle) -> AppResult<Config> {
    crate::windows::create_widget(&app)
}

#[tauri::command]
pub async fn duplicate_widget(app: AppHandle, id: String) -> AppResult<Config> {
    crate::windows::duplicate_widget(&app, &id)
}

#[tauri::command]
pub async fn delete_widget(app: AppHandle, id: String) -> AppResult<Config> {
    crate::windows::delete_widget(&app, &id)
}

/// Opens the editor inside a widget (there is no separate configuration window).
#[tauri::command]
pub async fn open_widget_config(app: AppHandle, id: String, tab: Option<String>) -> AppResult<()> {
    crate::windows::open_widget_config(&app, &id, tab.as_deref())
}

/// The editor request waiting for a widget window that was still loading, if any.
#[tauri::command]
pub fn take_editor_request(
    state: tauri::State<'_, crate::windows::EditorRequests>,
    id: String,
) -> Option<crate::windows::EditorRequest> {
    state.take(&id)
}

#[tauri::command]
pub fn update_widget(app: AppHandle, widget: schema::Widget) -> AppResult<Config> {
    crate::windows::update_widget(&app, widget)
}
