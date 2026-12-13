// Prevents an additional console window on Windows in release. Do not remove.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Started by an MCP client (Claude): serve MCP on stdio, not the app.
    if std::env::args().any(|a| a == deskboard_lib::mcp::MCP_ARG) {
        deskboard_lib::mcp::run_bridge();
        return;
    }
    deskboard_lib::run()
}
