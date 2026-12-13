//! Tickets created from tasks: a tasks module may send each new task to a Linear project
//! or a GitHub repository, titled with a prefix (`[Deskboard] …`) to tell where it comes
//! from. One request per task for GitHub, two for Linear; nothing runs in the background.

pub mod github;

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use ts_rs::TS;

use crate::config::schema::{Config, Module, TicketLink, TicketService, Widget};
use crate::config::{ConfigStore, on_config_changed};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::linear::LinearState;
use crate::linear::secret::SecretStore;
use github::{GithubClient, parse_repo};

pub struct GithubState {
    pub client: GithubClient,
    pub store: Box<dyn SecretStore>,
    /// Owner of the token, remembered after a successful check (never the token itself).
    viewer: Mutex<Option<String>>,
}

/// What the front may know about the GitHub token: whether there is one and whose it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GithubStatus {
    pub configured: bool,
    pub viewer: Option<String>,
}

impl GithubState {
    pub fn new(client: GithubClient, store: Box<dyn SecretStore>) -> Self {
        Self {
            client,
            store,
            viewer: Mutex::new(None),
        }
    }

    pub fn token(&self) -> AppResult<String> {
        self.store
            .get()?
            .ok_or_else(|| AppError::new(ErrorCode::GithubTokenMissing))
    }

    fn set_viewer(&self, viewer: Option<String>) {
        *self.viewer.lock().unwrap_or_else(|e| e.into_inner()) = viewer;
    }

    pub fn status(&self) -> AppResult<GithubStatus> {
        Ok(GithubStatus {
            configured: self.store.get()?.is_some(),
            viewer: self
                .viewer
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
        })
    }

    /// Checks the token against GitHub, then stores it. A refused token is not stored.
    pub async fn save_token(&self, token: &str) -> AppResult<GithubStatus> {
        let token = token.trim();
        if token.is_empty() {
            return Err(AppError::new(ErrorCode::GithubTokenInvalid));
        }
        let viewer = self.client.viewer_login(token).await?;
        self.store.set(token)?;
        self.set_viewer(Some(viewer));
        self.status()
    }

    pub fn delete_token(&self) -> AppResult<GithubStatus> {
        self.store.delete()?;
        self.set_viewer(None);
        self.status()
    }
}

/// Title of the ticket: the prefix, a space, then the task's title.
pub fn ticket_title(prefix: &str, title: &str) -> String {
    let prefix = prefix.trim();
    if prefix.is_empty() {
        title.trim().to_owned()
    } else {
        format!("{prefix} {}", title.trim())
    }
}

/// A task's ticket links survive a widget saved by the front: links are only ever set by
/// Rust, and a window may send its widget while a ticket is being created.
pub fn keep_ticket_links(current: &Widget, next: &mut Widget) {
    for module in &mut next.modules {
        for task in module.tasks.iter_mut().filter(|t| t.ticket.is_none()) {
            task.ticket = current
                .modules
                .iter()
                .flat_map(|m| &m.tasks)
                .find(|t| t.id == task.id)
                .and_then(|t| t.ticket.clone());
        }
    }
}

/// Where a ticket is about to go, read from the config (never from the front).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    Linear { project_id: String },
    Github { owner: String, name: String },
}

/// What to create for a task: its destination, title and body. `Ok(None)` when the task
/// already has its ticket.
pub fn plan(
    config: &Config,
    widget_id: &str,
    module_id: &str,
    task_id: &str,
) -> AppResult<Option<(Destination, String, String)>> {
    let widget = config
        .widgets
        .iter()
        .find(|w| w.id == widget_id)
        .ok_or_else(|| AppError::with_detail(ErrorCode::WidgetNotFound, widget_id))?;
    let module: &Module = widget
        .modules
        .iter()
        .find(|m| m.id == module_id)
        .ok_or_else(|| AppError::with_detail(ErrorCode::InvalidArgument, module_id))?;
    let task = module
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .ok_or_else(|| AppError::with_detail(ErrorCode::InvalidArgument, task_id))?;
    if task.ticket.is_some() {
        return Ok(None);
    }
    let target = &module.tickets;
    let destination = match target.service {
        TicketService::None => return Err(AppError::new(ErrorCode::TicketTargetInvalid)),
        TicketService::Linear if target.linear_project_id.trim().is_empty() => {
            return Err(AppError::new(ErrorCode::TicketTargetInvalid));
        }
        TicketService::Linear => Destination::Linear {
            project_id: target.linear_project_id.trim().to_owned(),
        },
        TicketService::Github => {
            let (owner, name) = parse_repo(&target.github_repo).ok_or_else(|| {
                AppError::with_detail(ErrorCode::TicketTargetInvalid, &target.github_repo)
            })?;
            Destination::Github {
                owner: owner.to_owned(),
                name: name.to_owned(),
            }
        }
    };
    Ok(Some((
        destination,
        ticket_title(&config.settings.ticket_prefix, &task.title),
        task.description.clone(),
    )))
}

/// Records the created ticket on its task (if the task still exists).
fn record(config: &mut Config, ids: (&str, &str, &str), link: TicketLink) {
    let (widget_id, module_id, task_id) = ids;
    if let Some(task) = config
        .widgets
        .iter_mut()
        .filter(|w| w.id == widget_id)
        .flat_map(|w| w.modules.iter_mut())
        .filter(|m| m.id == module_id)
        .flat_map(|m| m.tasks.iter_mut())
        .find(|t| t.id == task_id)
    {
        task.ticket = Some(link);
    }
}

#[tauri::command]
pub fn github_status(state: State<'_, GithubState>) -> AppResult<GithubStatus> {
    state.status()
}

#[tauri::command]
pub async fn set_github_token(
    state: State<'_, GithubState>,
    token: String,
) -> AppResult<GithubStatus> {
    state.save_token(&token).await
}

#[tauri::command]
pub fn delete_github_token(state: State<'_, GithubState>) -> AppResult<GithubStatus> {
    state.delete_token()
}

/// Creates the ticket of one task, as its module says, and saves its link on the task.
/// Only ids come from the front: what is sent is read from the config.
#[tauri::command]
pub async fn create_task_ticket(
    app: AppHandle,
    widget_id: String,
    module_id: String,
    task_id: String,
) -> AppResult<Config> {
    let store = app.state::<ConfigStore>();
    let Some((destination, title, body)) = plan(&store.get(), &widget_id, &module_id, &task_id)?
    else {
        return Ok(store.get());
    };
    let link = match destination {
        Destination::Linear { project_id } => {
            let linear = app.state::<LinearState>();
            let key = linear.key()?;
            let issue = crate::linear::queries::create_issue(
                &linear.client,
                &key,
                &project_id,
                &title,
                &body,
            )
            .await?;
            TicketLink {
                key: issue.identifier,
                url: issue.url,
            }
        }
        Destination::Github { owner, name } => {
            let github = app.state::<GithubState>();
            let token = github.token()?;
            let issue = github
                .client
                .create_issue(&token, (&owner, &name), &title, &body)
                .await?;
            TicketLink {
                key: format!("#{}", issue.number),
                url: issue.html_url,
            }
        }
    };
    let saved = store.update(|config| record(config, (&widget_id, &module_id, &task_id), link))?;
    on_config_changed(&app, &saved);
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::schema::{
        DEFAULT_TICKET_PREFIX, ModuleKind, Task, TicketTarget, WidgetDefaults,
    };
    use crate::linear::secret::MemoryStore;

    fn task(id: &str, ticket: Option<&str>) -> Task {
        Task {
            id: id.into(),
            title: "  Fix it ".into(),
            description: "Details".into(),
            ticket: ticket.map(|k| TicketLink {
                key: k.into(),
                url: format!("https://x/{k}"),
            }),
            ..Task::default()
        }
    }

    fn config(target: TicketTarget, tasks: Vec<Task>) -> Config {
        let mut widget = Widget::new("W", &WidgetDefaults::default(), 0.0, 0.0);
        widget.id = "w".into();
        let mut module = Module::new(ModuleKind::Todos);
        module.id = "m".into();
        module.tickets = target;
        module.tasks = tasks;
        widget.modules = vec![module];
        let mut config = Config::default();
        config.widgets.push(widget);
        config
    }

    fn github(repo: &str) -> TicketTarget {
        TicketTarget {
            service: TicketService::Github,
            github_repo: repo.into(),
            ..TicketTarget::default()
        }
    }

    #[test]
    fn titles_start_with_the_prefix() {
        assert_eq!(
            ticket_title(DEFAULT_TICKET_PREFIX, " Fix it "),
            "[Deskboard] Fix it"
        );
        assert_eq!(ticket_title("  ", "Fix it"), "Fix it");
    }

    #[test]
    fn plans_a_github_issue_from_the_config() {
        let config = config(github("o/r"), vec![task("t", None)]);
        assert_eq!(
            plan(&config, "w", "m", "t").unwrap(),
            Some((
                Destination::Github {
                    owner: "o".into(),
                    name: "r".into()
                },
                "[Deskboard] Fix it".into(),
                "Details".into()
            ))
        );
    }

    #[test]
    fn plans_a_linear_issue_in_the_chosen_project() {
        let target = TicketTarget {
            service: TicketService::Linear,
            linear_project_id: "p1".into(),
            ..TicketTarget::default()
        };
        let config = config(target, vec![task("t", None)]);
        let (destination, _, _) = plan(&config, "w", "m", "t").unwrap().unwrap();
        assert_eq!(
            destination,
            Destination::Linear {
                project_id: "p1".into()
            }
        );
    }

    #[test]
    fn a_task_gets_one_ticket_only() {
        let config = config(github("o/r"), vec![task("t", Some("#1"))]);
        assert_eq!(plan(&config, "w", "m", "t").unwrap(), None);
    }

    #[test]
    fn nowhere_to_send_is_an_invalid_target() {
        for target in [
            TicketTarget::default(),
            github("not a repo"),
            TicketTarget {
                service: TicketService::Linear,
                ..TicketTarget::default()
            },
        ] {
            let config = config(target, vec![task("t", None)]);
            assert_eq!(
                plan(&config, "w", "m", "t").unwrap_err().code,
                ErrorCode::TicketTargetInvalid
            );
        }
    }

    #[test]
    fn unknown_ids_are_errors() {
        let config = config(github("o/r"), vec![task("t", None)]);
        assert_eq!(
            plan(&config, "x", "m", "t").unwrap_err().code,
            ErrorCode::WidgetNotFound
        );
        assert_eq!(
            plan(&config, "w", "m", "x").unwrap_err().code,
            ErrorCode::InvalidArgument
        );
    }

    #[test]
    fn the_link_is_recorded_on_its_task() {
        let mut config = config(github("o/r"), vec![task("a", None), task("t", None)]);
        let link = TicketLink {
            key: "#4".into(),
            url: "https://github.com/o/r/issues/4".into(),
        };
        record(&mut config, ("w", "m", "t"), link.clone());
        let tasks = &config.widgets[0].modules[0].tasks;
        assert_eq!(tasks[0].ticket, None);
        assert_eq!(tasks[1].ticket, Some(link));
    }

    #[test]
    fn a_widget_sent_by_the_front_keeps_its_ticket_links() {
        let current = config(github("o/r"), vec![task("t", Some("#4"))]).widgets[0].clone();
        let mut next =
            config(github("o/r"), vec![task("t", None), task("new", None)]).widgets[0].clone();
        keep_ticket_links(&current, &mut next);
        let tasks = &next.modules[0].tasks;
        assert_eq!(tasks[0].ticket.as_ref().map(|l| l.key.as_str()), Some("#4"));
        assert_eq!(tasks[1].ticket, None);
    }

    #[tokio::test]
    async fn a_refused_token_is_not_stored_and_never_shown() {
        use wiremock::matchers::method;
        use wiremock::{Mock, MockServer, ResponseTemplate};
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let state = GithubState::new(
            GithubClient::new(server.uri()),
            Box::new(MemoryStore::default()),
        );
        let err = state.save_token("ghp_secret_value").await.unwrap_err();
        assert_eq!(err.code, ErrorCode::GithubTokenInvalid);
        assert!(!format!("{err:?}").contains("ghp_secret_value"));
        assert!(!state.status().unwrap().configured);
        assert_eq!(
            state.token().unwrap_err().code,
            ErrorCode::GithubTokenMissing
        );
    }
}
