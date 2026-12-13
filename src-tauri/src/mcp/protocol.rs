//! The MCP side spoken to Claude: JSON-RPC 2.0 messages, one per line on stdio (pure,
//! tested). Tool calls are handed to `run`, which reaches the running app.

use serde_json::{Value, json};

use super::tools::{self, ToolResult};

/// Protocol versions understood, newest first: a client asking for one of them gets it.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Deskboard shows one desktop widget per project. Tasks live in \
tasks modules (one per category) of a widget. Call list_widgets first to find a widget and \
its categories, then list_tasks to get task ids before changing them.";

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// The answer to a line that is not JSON.
pub fn parse_error() -> Value {
    error(Value::Null, PARSE_ERROR, "Parse error")
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn result(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// Answers one message from the client; notifications and responses get no answer.
pub fn handle(message: &Value, run: &mut dyn FnMut(&str, &Value) -> ToolResult) -> Option<Value> {
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        // A response from the client (we send no requests), or garbage with an id.
        return message
            .get("id")
            .filter(|_| message.get("result").is_none() && message.get("error").is_none())
            .map(|id| error(id.clone(), INVALID_REQUEST, "Invalid request"));
    };
    let id = message.get("id")?.clone(); // a notification: nothing to answer
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => result(id, initialize(&params)),
        "ping" => result(id, json!({})),
        "tools/list" => result(id, json!({ "tools": tools::definitions() })),
        "tools/call" => {
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return Some(error(id, INVALID_PARAMS, "Missing tool name"));
            };
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            result(id, tool_result(run(name, &args)))
        }
        _ => error(id, METHOD_NOT_FOUND, &format!("Method not found: {method}")),
    })
}

fn initialize(params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let version = asked
        .filter(|v| VERSIONS.contains(v))
        .unwrap_or(VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "deskboard", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

/// A tool's outcome as MCP content: errors are results too, so Claude can read them.
fn tool_result(outcome: ToolResult) -> Value {
    match outcome {
        Ok(value) => json!({
            "content": [{ "type": "text", "text": value.to_string() }],
            "structuredContent": value,
        }),
        Err(message) => json!({
            "content": [{ "type": "text", "text": message }],
            "isError": true,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(message: Value) -> Option<Value> {
        handle(&message, &mut |name, args| {
            if name == "fail" {
                Err("Deskboard is not running.".into())
            } else {
                Ok(json!({ "tool": name, "args": args }))
            }
        })
    }

    #[test]
    fn initializes_with_the_asked_version_or_the_newest() {
        let out = answer(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18" } }))
        .unwrap();
        assert_eq!(out["id"], 1);
        assert_eq!(out["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(out["result"]["serverInfo"]["name"], "deskboard");
        let out = answer(json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize",
            "params": { "protocolVersion": "1999-01-01" } }))
        .unwrap();
        assert_eq!(out["result"]["protocolVersion"], VERSIONS[0]);
    }

    #[test]
    fn notifications_get_no_answer() {
        assert_eq!(
            answer(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })),
            None
        );
    }

    #[test]
    fn lists_and_calls_tools() {
        let list = answer(json!({ "jsonrpc": "2.0", "id": "a", "method": "tools/list" })).unwrap();
        assert!(list["result"]["tools"].as_array().unwrap().len() >= 5);

        let call = answer(json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": "add_task", "arguments": { "title": "x" } } }))
        .unwrap();
        assert_eq!(call["result"]["structuredContent"]["args"]["title"], "x");
        assert_eq!(call["result"]["content"][0]["type"], "text");

        let failed = answer(json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call",
            "params": { "name": "fail" } }))
        .unwrap();
        assert_eq!(failed["result"]["isError"], true);
    }

    #[test]
    fn unknown_methods_and_bad_requests_are_errors() {
        let out = answer(json!({ "jsonrpc": "2.0", "id": 5, "method": "resources/list" })).unwrap();
        assert_eq!(out["error"]["code"], METHOD_NOT_FOUND);
        let out =
            answer(json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {} }))
                .unwrap();
        assert_eq!(out["error"]["code"], INVALID_PARAMS);
        assert_eq!(parse_error()["error"]["code"], PARSE_ERROR);
        assert_eq!(
            answer(json!({ "jsonrpc": "2.0", "id": 7, "result": {} })),
            None
        );
    }
}
