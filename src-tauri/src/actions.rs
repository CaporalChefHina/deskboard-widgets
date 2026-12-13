//! Action buttons: open a folder, a terminal running Claude Code, a URL, or any program.
//!
//! Security rules (spec): the front only sends ids and the action is read back from the
//! config; programs are started with `std::process::Command` and separate arguments,
//! never through a shell string built by interpolation; the only text that ends up in a
//! PowerShell command is quoted with doubled single quotes; folders must exist.
//!
//! [`plan`] is pure (unit-tested); [`launch`] spawns the plan.

use std::path::{Path, PathBuf};

use crate::config::schema::{Action, ActionType};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::links::allowed_scheme;

/// What to start, fully decided before anything runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// Start `program` with `args` (each one a separate argument) in `cwd`.
    Spawn {
        program: String,
        args: Vec<String>,
        cwd: Option<PathBuf>,
        /// Console programs get their own window; GUI ones are fully detached.
        new_console: bool,
    },
    /// Open a URL with its default app (scheme already checked).
    OpenUrl(String),
}

/// Facts about the machine the plan depends on, injected so tests control them.
pub struct Environment<'a> {
    pub claude_command: &'a str,
    pub windows_terminal: Option<PathBuf>,
    pub dir_exists: &'a dyn Fn(&Path) -> bool,
}

/// Single-quoted PowerShell string literal: `'` is escaped by doubling it.
pub fn ps_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// PowerShell statement that runs `program` with `args`, every token quoted.
pub fn ps_invoke(program: &str, args: &[String]) -> String {
    std::iter::once(format!("& {}", ps_quote(program)))
        .chain(args.iter().map(|a| ps_quote(a)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Windows Terminal splits its command line on `;`: escape it in arguments.
fn wt_escape(arg: &str) -> String {
    arg.replace(';', "\\;")
}

fn invalid(detail: &str) -> AppError {
    AppError::with_detail(ErrorCode::ActionInvalid, detail)
}

fn existing_dir(path: Option<&str>, env: &Environment) -> AppResult<PathBuf> {
    let path = path
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .ok_or_else(|| invalid("path"))?;
    let path = PathBuf::from(path);
    if !(env.dir_exists)(&path) {
        return Err(AppError::with_detail(
            ErrorCode::FolderNotFound,
            path.display().to_string(),
        ));
    }
    Ok(path)
}

/// Decides how to run an action. Pure: no process is started here.
pub fn plan(action: &Action, env: &Environment) -> AppResult<Plan> {
    match action.kind {
        ActionType::OpenFolder => {
            let dir = existing_dir(action.path.as_deref(), env)?;
            Ok(Plan::Spawn {
                program: "explorer.exe".into(),
                args: vec![dir.display().to_string()],
                cwd: None,
                new_console: false,
            })
        }
        ActionType::ClaudeTerminal => {
            let dir = existing_dir(action.path.as_deref(), env)?;
            let program = action
                .command
                .as_deref()
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .unwrap_or(env.claude_command);
            let run = ps_invoke(program, &action.args);
            let dir_text = dir.display().to_string();
            Ok(match &env.windows_terminal {
                Some(wt) => Plan::Spawn {
                    program: wt.display().to_string(),
                    args: vec![
                        "-d".into(),
                        wt_escape(&dir_text),
                        "powershell".into(),
                        "-NoExit".into(),
                        "-Command".into(),
                        wt_escape(&run),
                    ],
                    cwd: None,
                    new_console: false,
                },
                None => Plan::Spawn {
                    program: "powershell.exe".into(),
                    args: vec![
                        "-NoExit".into(),
                        "-Command".into(),
                        format!("Set-Location -LiteralPath {}; {run}", ps_quote(&dir_text)),
                    ],
                    cwd: Some(dir),
                    new_console: true,
                },
            })
        }
        ActionType::OpenUrl => {
            let url = action
                .url
                .as_deref()
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .ok_or_else(|| invalid("url"))?;
            if allowed_scheme(url).is_none() {
                return Err(AppError::with_detail(ErrorCode::UrlNotAllowed, url));
            }
            Ok(Plan::OpenUrl(url.to_owned()))
        }
        ActionType::Command => {
            let program = action
                .command
                .as_deref()
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .ok_or_else(|| invalid("command"))?;
            let cwd = match action.path.as_deref().map(str::trim) {
                Some(p) if !p.is_empty() => Some(existing_dir(Some(p), env)?),
                _ => None,
            };
            Ok(Plan::Spawn {
                program: program.to_owned(),
                args: action.args.clone(),
                cwd,
                new_console: false,
            })
        }
    }
}

/// `wt.exe` if Windows Terminal is installed (on the PATH or in the WindowsApps folder).
pub fn find_windows_terminal() -> Option<PathBuf> {
    let on_path = std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join("wt.exe"))
            .find(|p| p.is_file())
    });
    on_path.or_else(|| {
        let local = std::env::var_os("LOCALAPPDATA")?;
        let wt = Path::new(&local).join("Microsoft/WindowsApps/wt.exe");
        wt.exists().then_some(wt)
    })
}

/// Starts a planned program, detached from Deskboard.
pub fn spawn(plan: &Plan) -> AppResult<()> {
    let Plan::Spawn {
        program,
        args,
        cwd,
        new_console,
    } = plan
    else {
        return Err(invalid("not a program"));
    };
    let mut command = std::process::Command::new(program);
    command.args(args);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        let console = if *new_console {
            CREATE_NEW_CONSOLE
        } else {
            DETACHED_PROCESS
        };
        command.creation_flags(console | CREATE_NEW_PROCESS_GROUP);
    }
    #[cfg(not(windows))]
    let _ = new_console;
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    match command.spawn() {
        Ok(_child) => Ok(()), // not waited on: the program lives on its own
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(AppError::with_detail(
            ErrorCode::ProgramNotFound,
            program.clone(),
        )),
        Err(e) => Err(AppError::with_detail(ErrorCode::OpenFailed, e.to_string())),
    }
}

/// Runs an action of a widget. Only ids come from the front: the action itself is read
/// back from the config, so a window cannot make Deskboard run arbitrary commands.
#[tauri::command]
pub async fn run_action(
    app: tauri::AppHandle,
    widget_id: String,
    action_id: String,
) -> AppResult<()> {
    use tauri::Manager;
    use tauri_plugin_opener::OpenerExt;

    let config = app.state::<crate::config::ConfigStore>().get();
    let action = config
        .widgets
        .iter()
        .find(|w| w.id == widget_id)
        .ok_or_else(|| AppError::with_detail(ErrorCode::WidgetNotFound, &widget_id))?
        .actions
        .iter()
        .find(|a| a.id == action_id)
        .ok_or_else(|| invalid("action"))?
        .clone();
    let env = Environment {
        claude_command: &config.settings.claude_command,
        windows_terminal: find_windows_terminal(),
        dir_exists: &|p: &Path| p.is_dir(),
    };
    match plan(&action, &env)? {
        Plan::OpenUrl(url) => app
            .opener()
            .open_url(url, None::<&str>)
            .map_err(|e| AppError::with_detail(ErrorCode::OpenFailed, e.to_string())),
        spawnable => spawn(&spawnable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(kind: ActionType) -> Action {
        Action {
            id: "a".into(),
            label: "A".into(),
            icon: "folder".into(),
            kind,
            path: Some(r"C:\Projets\Mon jeu".into()),
            url: None,
            command: None,
            args: vec![],
        }
    }

    fn env<'a>(wt: Option<&str>, exists: &'a dyn Fn(&Path) -> bool) -> Environment<'a> {
        Environment {
            claude_command: "claude",
            windows_terminal: wt.map(PathBuf::from),
            dir_exists: exists,
        }
    }

    const YES: &dyn Fn(&Path) -> bool = &|_| true;
    const NO: &dyn Fn(&Path) -> bool = &|_| false;

    fn spawn_parts(plan: Plan) -> (String, Vec<String>, Option<PathBuf>, bool) {
        match plan {
            Plan::Spawn {
                program,
                args,
                cwd,
                new_console,
            } => (program, args, cwd, new_console),
            Plan::OpenUrl(u) => panic!("expected a program, got {u}"),
        }
    }

    #[test]
    fn quotes_powershell_strings_by_doubling_single_quotes() {
        assert_eq!(ps_quote("C:\\Projets"), "'C:\\Projets'");
        assert_eq!(ps_quote("L'atelier d'été"), "'L''atelier d''été'");
        assert_eq!(
            ps_quote("$(rm -r C:\\); `whoami`"),
            "'$(rm -r C:\\); `whoami`'"
        );
    }

    #[test]
    fn invokes_a_program_with_every_token_quoted() {
        assert_eq!(
            ps_invoke("claude", &["--model".into(), "it's".into()]),
            "& 'claude' '--model' 'it''s'"
        );
    }

    #[test]
    fn open_folder_uses_explorer_with_the_path_as_one_argument() {
        let (program, args, _, _) =
            spawn_parts(plan(&action(ActionType::OpenFolder), &env(None, YES)).unwrap());
        assert_eq!(program, "explorer.exe");
        assert_eq!(args, vec![r"C:\Projets\Mon jeu".to_string()]);
    }

    #[test]
    fn a_missing_folder_is_a_typed_error() {
        for kind in [ActionType::OpenFolder, ActionType::ClaudeTerminal] {
            let err = plan(&action(kind), &env(None, NO)).unwrap_err();
            assert_eq!(err.code, ErrorCode::FolderNotFound);
        }
    }

    #[test]
    fn claude_terminal_prefers_windows_terminal() {
        let mut a = action(ActionType::ClaudeTerminal);
        a.path = Some(r"C:\Projets\A;B l'été".into());
        let (program, args, cwd, console) =
            spawn_parts(plan(&a, &env(Some(r"C:\wt.exe"), YES)).unwrap());
        assert_eq!(program, r"C:\wt.exe");
        assert_eq!(
            args,
            vec![
                "-d",
                r"C:\Projets\A\;B l'été",
                "powershell",
                "-NoExit",
                "-Command",
                "& 'claude'"
            ]
        );
        assert_eq!(cwd, None);
        assert!(!console);
    }

    #[test]
    fn claude_terminal_falls_back_to_powershell_with_a_quoted_path() {
        let mut a = action(ActionType::ClaudeTerminal);
        a.path = Some(r"C:\Projets\L'été; rm".into());
        let (program, args, cwd, console) = spawn_parts(plan(&a, &env(None, YES)).unwrap());
        assert_eq!(program, "powershell.exe");
        assert_eq!(
            args,
            vec![
                "-NoExit".to_string(),
                "-Command".to_string(),
                r"Set-Location -LiteralPath 'C:\Projets\L''été; rm'; & 'claude'".to_string(),
            ]
        );
        assert_eq!(cwd, Some(PathBuf::from(r"C:\Projets\L'été; rm")));
        assert!(console);
    }

    #[test]
    fn claude_terminal_uses_the_action_command_when_set() {
        let mut a = action(ActionType::ClaudeTerminal);
        a.command = Some("claude-dev".into());
        a.args = vec!["--resume".into()];
        let (_, args, _, _) = spawn_parts(plan(&a, &env(None, YES)).unwrap());
        assert!(
            args[2].ends_with("& 'claude-dev' '--resume'"),
            "{}",
            args[2]
        );
    }

    #[test]
    fn open_url_checks_the_scheme() {
        let mut a = action(ActionType::OpenUrl);
        a.url = Some("https://linear.app".into());
        assert_eq!(
            plan(&a, &env(None, YES)).unwrap(),
            Plan::OpenUrl("https://linear.app".into())
        );
        a.url = Some("file:///C:/Windows/System32/cmd.exe".into());
        assert_eq!(
            plan(&a, &env(None, YES)).unwrap_err().code,
            ErrorCode::UrlNotAllowed
        );
        a.url = None;
        assert_eq!(
            plan(&a, &env(None, YES)).unwrap_err().code,
            ErrorCode::ActionInvalid
        );
    }

    #[test]
    fn command_keeps_arguments_separate_and_checks_its_folder() {
        let mut a = action(ActionType::Command);
        a.command = Some(r"C:\Program Files\Godot\godot.exe".into());
        a.args = vec![
            "--path".into(),
            "C:\\Projets\\Mon jeu".into(),
            "&& del *".into(),
        ];
        let (program, args, cwd, console) = spawn_parts(plan(&a, &env(None, YES)).unwrap());
        assert_eq!(program, r"C:\Program Files\Godot\godot.exe");
        assert_eq!(args, a.args);
        assert_eq!(cwd, Some(PathBuf::from(r"C:\Projets\Mon jeu")));
        assert!(!console);
        assert_eq!(
            plan(&a, &env(None, NO)).unwrap_err().code,
            ErrorCode::FolderNotFound
        );
        a.path = None;
        assert!(matches!(
            plan(&a, &env(None, NO)),
            Ok(Plan::Spawn { cwd: None, .. })
        ));
        a.command = Some("  ".into());
        assert_eq!(
            plan(&a, &env(None, YES)).unwrap_err().code,
            ErrorCode::ActionInvalid
        );
    }

    #[test]
    fn spawning_a_missing_program_is_a_typed_error() {
        let plan = Plan::Spawn {
            program: "deskboard-no-such-program-xyz.exe".into(),
            args: vec![],
            cwd: None,
            new_console: false,
        };
        assert_eq!(spawn(&plan).unwrap_err().code, ErrorCode::ProgramNotFound);
    }
}
