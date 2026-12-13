//! The single refresh loop for Linear data (like a WidgetKit timeline provider): every
//! tick it looks at the projects widgets follow, fetches the ones that are due (one
//! request set per project, whatever the number of widgets), stores the result in
//! `cache.json` and tells every window.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use ts_rs::TS;

use super::LinearState;
use super::cache::{CacheEntry, LinearCache};
use super::client::LinearError;
use super::queries::{self, ProjectSummary};
use super::schedule::{ProjectSchedule, projects_to_track};
use crate::config::ConfigStore;
use crate::config::schema::ProgressSource;
use crate::error::{AppError, AppResult, ErrorCode};

/// Event with the full [`LinearSnapshot`] after each fetch.
pub const LINEAR_UPDATED_EVENT: &str = "linear-updated";
const TICK: Duration = Duration::from_secs(30);

/// What the front knows about Linear data: cached progress and the last error per project.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LinearSnapshot {
    pub entries: BTreeMap<String, CacheEntry>,
    pub errors: BTreeMap<String, AppError>,
}

#[derive(Default)]
pub struct SyncState {
    schedules: Mutex<HashMap<String, ProjectSchedule>>,
    errors: Mutex<BTreeMap<String, AppError>>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

pub fn snapshot(app: &AppHandle) -> LinearSnapshot {
    LinearSnapshot {
        entries: app.state::<LinearCache>().all(),
        errors: app
            .state::<SyncState>()
            .errors
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone(),
    }
}

/// Projects that at least one widget shows with the Linear source.
fn tracked_projects(app: &AppHandle) -> Vec<String> {
    let config = app.state::<ConfigStore>().get();
    projects_to_track(
        config
            .widgets
            .iter()
            .filter(|w| w.progress.source == ProgressSource::Linear)
            .filter_map(|w| w.progress.linear_project_id.as_deref()),
    )
    .into_iter()
    .collect()
}

/// Fetches one project and records the outcome (cache, schedule, error).
async fn refresh_project(app: &AppHandle, project_id: &str) {
    let linear = app.state::<LinearState>();
    let sync = app.state::<SyncState>();
    let now = now_ms();
    let result = match linear.key() {
        Ok(key) => queries::fetch_project(&linear.client, &key, project_id)
            .await
            .map_err(|e| (e.clone(), AppError::from(e))),
        Err(e) => Err((LinearError::InvalidKey, e)),
    };
    let mut schedules = sync.schedules.lock().unwrap_or_else(|e| e.into_inner());
    let schedule = schedules.entry(project_id.to_owned()).or_default();
    let mut errors = sync.errors.lock().unwrap_or_else(|e| e.into_inner());
    match result {
        Ok((milestones, issues)) => {
            schedule.succeeded(now);
            errors.remove(project_id);
            let entry = CacheEntry {
                fetched_at: now,
                progress: queries::aggregate(&milestones, &issues, ""),
            };
            if let Err(e) = app.state::<LinearCache>().put(project_id, entry) {
                eprintln!("could not write cache.json: {e}");
            }
        }
        Err((linear_error, app_error)) => {
            let retry_after = match linear_error {
                LinearError::RateLimited { retry_after } => retry_after,
                _ => None,
            };
            schedule.failed(now, retry_after);
            errors.insert(project_id.to_owned(), app_error);
        }
    }
}

fn broadcast(app: &AppHandle) {
    if let Err(e) = app.emit(LINEAR_UPDATED_EVENT, snapshot(app)) {
        eprintln!("could not broadcast Linear data: {e}");
    }
}

/// Starts the refresh loop. Nothing is requested while no widget uses Linear.
pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let interval_ms = u64::from(
                app.state::<ConfigStore>()
                    .get()
                    .settings
                    .linear_refresh_minutes,
            ) * 60_000;
            let now = now_ms();
            let due: Vec<String> = {
                let sync = app.state::<SyncState>();
                let schedules = sync.schedules.lock().unwrap_or_else(|e| e.into_inner());
                tracked_projects(&app)
                    .into_iter()
                    .filter(|id| {
                        schedules
                            .get(id)
                            .copied()
                            .unwrap_or_default()
                            .is_due(now, interval_ms)
                    })
                    .collect()
            };
            if !due.is_empty() {
                for project_id in &due {
                    refresh_project(&app, project_id).await;
                }
                broadcast(&app);
            }
            tokio::time::sleep(TICK).await;
        }
    });
}

#[tauri::command]
pub fn linear_snapshot(app: AppHandle) -> LinearSnapshot {
    snapshot(&app)
}

/// Refresh button: fetches now, unless the project was asked very recently or Linear
/// asked us to wait.
#[tauri::command]
pub async fn refresh_linear(app: AppHandle, project_id: String) -> AppResult<LinearSnapshot> {
    let allowed = app
        .state::<SyncState>()
        .schedules
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&project_id)
        .copied()
        .unwrap_or_default()
        .allows_manual(now_ms());
    if allowed {
        refresh_project(&app, &project_id).await;
        broadcast(&app);
    }
    Ok(snapshot(&app))
}

/// Projects to choose from in the configuration window.
#[tauri::command]
pub async fn list_linear_projects(state: State<'_, LinearState>) -> AppResult<Vec<ProjectSummary>> {
    let key = state.key()?;
    queries::list_projects(&state.client, &key)
        .await
        .map_err(|e| match e {
            LinearError::Api(detail) => AppError::with_detail(ErrorCode::LinearApi, detail),
            other => other.into(),
        })
}
