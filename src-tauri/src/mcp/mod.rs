//! Lets Claude read and write tasks: `deskboard.exe --mcp` is a stdio MCP server, started
//! by the MCP client (Claude Code, Claude Desktop). It speaks MCP itself and hands each
//! tool call to the running app through a local named pipe, one JSON line each way; the
//! app runs the tool on its config store and broadcasts the change, so widgets update at
//! once.
//!
//! The pipe refuses remote clients, and its default security only lets the current user
//! (and administrators) write to it. Tools only touch tasks: no secret, no action.

pub mod protocol;
pub mod tools;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The argument that starts the stdio MCP server instead of the app.
pub const MCP_ARG: &str = "--mcp";

const NOT_RUNNING: &str =
    "Deskboard is not running. Ask the user to start it, then call the tool again.";

/// One tool call sent through the pipe.
#[derive(Debug, Serialize, Deserialize)]
struct PipeRequest {
    tool: String,
    #[serde(default)]
    args: Value,
}

/// Its outcome: `ok` or `error`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum PipeReply {
    Ok(Value),
    Error(String),
}

impl From<tools::ToolResult> for PipeReply {
    fn from(result: tools::ToolResult) -> Self {
        match result {
            Ok(value) => Self::Ok(value),
            Err(message) => Self::Error(message),
        }
    }
}

/// The pipe of this build for this Windows user: the dev build has its own, like its
/// config and its credentials.
pub fn pipe_name() -> String {
    let user: String = std::env::var("USERNAME")
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    let build = if cfg!(debug_assertions) { "-dev" } else { "" };
    format!(r"\\.\pipe\deskboard{build}-mcp-{user}")
}

/// The path of this program, for the command that adds Deskboard to Claude.
#[tauri::command]
pub fn mcp_exe_path() -> crate::error::AppResult<String> {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|e| {
            crate::error::AppError::with_detail(crate::error::ErrorCode::Internal, e.to_string())
        })
}

/// The stdio MCP server: reads JSON-RPC lines from the client until it closes stdin.
pub fn run_bridge() {
    use std::io::{BufRead, Write};

    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    let mut pipe = bridge::Pipe::new(pipe_name());
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(message) => protocol::handle(&message, &mut |name, args| pipe.call(name, args)),
            Err(_) => Some(protocol::parse_error()),
        };
        if let Some(reply) = reply
            && (writeln!(stdout, "{reply}").is_err() || stdout.flush().is_err())
        {
            break;
        }
    }
}

mod bridge {
    use std::fs::{File, OpenOptions};
    use std::io::{BufRead, BufReader, Write};

    use serde_json::Value;

    use super::{NOT_RUNNING, PipeReply, PipeRequest, tools::ToolResult};

    /// The connection to the app, opened at the first call and again after a failure
    /// (the app was restarted).
    pub struct Pipe {
        name: String,
        open: Option<(BufReader<File>, File)>,
    }

    impl Pipe {
        pub fn new(name: String) -> Self {
            Self { name, open: None }
        }

        pub fn call(&mut self, tool: &str, args: &Value) -> ToolResult {
            let request = PipeRequest {
                tool: tool.to_owned(),
                args: args.clone(),
            };
            let line = serde_json::to_string(&request).map_err(|e| e.to_string())?;
            for _ in 0..2 {
                if self.open.is_none() {
                    self.open = open(&self.name);
                }
                let Some((reader, writer)) = self.open.as_mut() else {
                    return Err(NOT_RUNNING.into());
                };
                match exchange(reader, writer, &line) {
                    Some(reply) => {
                        return match reply {
                            PipeReply::Ok(value) => Ok(value),
                            PipeReply::Error(message) => Err(message),
                        };
                    }
                    None => self.open = None,
                }
            }
            Err(NOT_RUNNING.into())
        }
    }

    fn open(name: &str) -> Option<(BufReader<File>, File)> {
        let file = OpenOptions::new().read(true).write(true).open(name).ok()?;
        let reader = file.try_clone().ok()?;
        Some((BufReader::new(reader), file))
    }

    fn exchange(reader: &mut BufReader<File>, writer: &mut File, line: &str) -> Option<PipeReply> {
        writer.write_all(format!("{line}\n").as_bytes()).ok()?;
        writer.flush().ok()?;
        let mut answer = String::new();
        if reader.read_line(&mut answer).ok()? == 0 {
            return None; // the app closed the pipe
        }
        serde_json::from_str(&answer).ok()
    }
}

/// Runs one tool on the app's config; a change is saved and broadcast to the widgets.
fn run_tool(app: &tauri::AppHandle, tool: &str, args: &Value) -> tools::ToolResult {
    use tauri::Manager;

    use crate::config::ConfigStore;

    let store = app.state::<ConfigStore>();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    if tools::is_read_only(tool) {
        return tools::call(tool, args, &mut store.get(), now);
    }
    let mut outcome = Err(String::new());
    let saved = store
        .update(|config| outcome = tools::call(tool, args, config, now))
        .map_err(|e| format!("Deskboard could not save its config: {e}."))?;
    if outcome.is_ok() {
        crate::config::on_config_changed(app, &saved);
    }
    outcome
}

/// Listens on the pipe for the life of the app.
#[cfg(windows)]
pub fn serve(app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        let handler: server::Handler =
            std::sync::Arc::new(move |tool, args| run_tool(&app, tool, args));
        if let Err(e) = server::listen(&pipe_name(), handler).await {
            eprintln!("the MCP pipe stopped: {e}");
        }
    });
}

#[cfg(not(windows))]
pub fn serve(_app: tauri::AppHandle) {}

#[cfg(windows)]
mod server {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

    use std::sync::Arc;

    use serde_json::Value;
    use tokio::io::AsyncReadExt;

    use super::{PipeReply, PipeRequest, tools::ToolResult};

    /// Runs one tool call received on the pipe.
    pub type Handler = Arc<dyn Fn(&str, &Value) -> ToolResult + Send + Sync>;

    /// A request longer than this is refused: tasks are short texts.
    const MAX_LINE: usize = 1 << 20;

    pub async fn listen(name: &str, handler: Handler) -> std::io::Result<()> {
        let mut server = ServerOptions::new()
            .first_pipe_instance(true)
            .reject_remote_clients(true)
            .create(name)?;
        loop {
            server.connect().await?;
            let next = ServerOptions::new()
                .reject_remote_clients(true)
                .create(name)?;
            let client = std::mem::replace(&mut server, next);
            let handler = handler.clone();
            tokio::spawn(async move {
                let _ = answer(handler, client).await;
            });
        }
    }

    async fn answer(handler: Handler, pipe: NamedPipeServer) -> std::io::Result<()> {
        let (read, mut write) = tokio::io::split(pipe);
        let mut reader = BufReader::new(read);
        let mut line = String::new();
        loop {
            line.clear();
            let read = (&mut reader)
                .take(MAX_LINE as u64)
                .read_line(&mut line)
                .await?;
            if read == 0 || !line.ends_with('\n') {
                return Ok(()); // closed, or a line too long: hang up
            }
            let reply: PipeReply = match serde_json::from_str::<PipeRequest>(&line) {
                Ok(request) => handler(&request.tool, &request.args).into(),
                Err(e) => PipeReply::Error(format!("Bad request: {e}.")),
            };
            let mut out = serde_json::to_string(&reply).map_err(std::io::Error::other)?;
            out.push('\n');
            write.write_all(out.as_bytes()).await?;
            write.flush().await?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pipe_belongs_to_the_build_and_the_user() {
        let name = pipe_name();
        assert!(name.starts_with(r"\\.\pipe\deskboard-dev-mcp-"), "{name}");
    }

    /// Claude's side (MCP over the bridge) against the app's side (pipe server running
    /// the tools on a config), on a pipe of their own.
    #[cfg(windows)]
    #[tokio::test(flavor = "multi_thread")]
    async fn a_task_added_through_the_pipe_lands_in_the_config() {
        use std::sync::{Arc, Mutex};

        use serde_json::json;

        use crate::config::Config;
        use crate::config::schema::{Module, ModuleKind, Widget};

        let mut config = Config::default();
        let mut widget = Widget::new("Deck", &config.settings.widget_defaults, 0.0, 0.0);
        widget.modules = vec![Module::new(ModuleKind::Todos)];
        config.widgets.push(widget);
        let config = Arc::new(Mutex::new(config));

        let name = format!(r"\\.\pipe\deskboard-test-mcp-{}", uuid::Uuid::new_v4());
        let shared = config.clone();
        let handler: server::Handler =
            Arc::new(move |tool, args| tools::call(tool, args, &mut shared.lock().unwrap(), 5));
        let listening = name.clone();
        tokio::spawn(async move { server::listen(&listening, handler).await });
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        let reply = tokio::task::spawn_blocking(move || {
            let mut pipe = bridge::Pipe::new(name);
            let message = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": "add_task", "arguments": { "widget": "deck", "title": "From Claude" } } });
            protocol::handle(&message, &mut |tool, args| pipe.call(tool, args)).unwrap()
        })
        .await
        .unwrap();

        assert_eq!(reply["result"]["structuredContent"]["title"], "From Claude");
        let config = config.lock().unwrap();
        assert_eq!(config.widgets[0].modules[0].tasks[0].title, "From Claude");
    }

    #[test]
    fn without_the_app_tools_say_it_is_not_running() {
        let mut pipe = bridge::Pipe::new(r"\\.\pipe\deskboard-test-mcp-nobody".into());
        assert_eq!(
            pipe.call("list_widgets", &Value::Null),
            Err(NOT_RUNNING.into())
        );
    }

    #[test]
    fn replies_round_trip_through_json() {
        let ok: PipeReply = serde_json::from_str(
            &serde_json::to_string(&PipeReply::Ok(serde_json::json!(1))).unwrap(),
        )
        .unwrap();
        assert!(matches!(ok, PipeReply::Ok(v) if v == 1));
        let line = serde_json::to_string(&PipeReply::Error("x".into())).unwrap();
        assert_eq!(line, r#"{"error":"x"}"#);
    }
}
