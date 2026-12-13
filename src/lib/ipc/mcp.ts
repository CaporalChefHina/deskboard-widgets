import { call } from './invoke';

/** Path of the Deskboard program, which also serves MCP to Claude with `--mcp`. */
export function mcpExePath(): Promise<string> {
  return call<string>('mcp_exe_path');
}

/** The Claude Code command that adds Deskboard as an MCP server for every project. */
export function claudeCodeCommand(exePath: string): string {
  return `claude mcp add --scope user deskboard -- "${exePath}" --mcp`;
}
