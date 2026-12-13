import { describe, expect, it } from 'vitest';
import { claudeCodeCommand } from './mcp';

describe('claudeCodeCommand', () => {
  it('adds Deskboard for every project, quoting a path with spaces', () => {
    expect(claudeCodeCommand('C:\\Program Files\\Deskboard\\deskboard.exe')).toBe(
      'claude mcp add --scope user deskboard -- "C:\\Program Files\\Deskboard\\deskboard.exe" --mcp',
    );
  });
});
