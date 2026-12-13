import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { chooseOption } from '$lib/testing/select';
import type { Config } from '$lib/bindings/Config';
import { config } from '$lib/testing/fixtures';
import { setLanguage } from '$lib/i18n';
import SettingsApp from './SettingsApp.svelte';

const base: Config = config();

/** Mocks commands; events are mocked too so `listen` works without a backend. */
function mock(handler: (cmd: string, args: unknown) => unknown) {
  mockIPC(handler, { shouldMockEvents: true });
}

beforeEach(() => mock(() => null));

afterEach(async () => {
  // Unmount first: unlistening is async and needs the IPC mocks still in place.
  cleanup();
  await new Promise((resolve) => setTimeout(resolve));
  clearMocks();
  setLanguage('fr');
});

describe('SettingsApp', () => {
  it('shows the empty state when there is no widget', () => {
    render(SettingsApp, { initialConfig: base });
    expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Paramètres');
    expect(screen.getByText(/Aucun widget/)).toBeTruthy();
  });

  it('sends only the settings when the theme changes', async () => {
    let sent: unknown;
    mock((cmd, args) => {
      if (cmd !== 'update_settings') return null;
      sent = args;
      return { ...base, settings: (args as { settings: Config['settings'] }).settings };
    });
    render(SettingsApp, { initialConfig: base });
    await fireEvent.click(screen.getByRole('tab', { name: 'Général' }));
    await chooseOption(screen.getByLabelText('Thème'), 'Clair');
    expect(sent).toEqual({ settings: { ...base.settings, theme: 'light' } });
  });

  it('clamps the refresh interval to the minimum', async () => {
    let sent: Config['settings'] | undefined;
    mock((cmd, args) => {
      sent = (args as { settings: Config['settings'] }).settings;
      return { ...base, settings: sent };
    });
    render(SettingsApp, { initialConfig: base });
    await fireEvent.click(screen.getByRole('tab', { name: 'Linear' }));
    await fireEvent.change(screen.getByLabelText('Rafraîchissement (minutes)'), {
      target: { value: '0' },
    });
    expect(sent?.linearRefreshMinutes).toBe(2);
  });

  it('asks for confirmation before deleting a widget', async () => {
    const calls: string[] = [];
    const withWidget = {
      ...base,
      widgets: [{ id: 'w1', name: 'Projet', accent: '#fff' }],
    } as unknown as Config;
    const status = new Set(['linear_status', 'github_status']);
    mock((cmd) => {
      if (cmd === 'mcp_exe_path') return 'C:\\Deskboard\\deskboard.exe';
      if (!status.has(cmd)) calls.push(cmd);
      return status.has(cmd) ? { configured: false, viewer: null } : base;
    });
    render(SettingsApp, { initialConfig: withWidget });
    await fireEvent.click(screen.getByRole('tab', { name: 'Widgets' }));
    await fireEvent.click(screen.getByRole('button', { name: 'Supprimer…' }));
    expect(calls).toEqual([]);
    await fireEvent.click(screen.getByRole('button', { name: 'Supprimer' }));
    expect(calls).toEqual(['delete_widget']);
  });

  it('shows the command that adds Deskboard to Claude Code', async () => {
    mock((cmd) => (cmd === 'mcp_exe_path' ? 'C:\\Deskboard\\deskboard.exe' : null));
    render(SettingsApp, { initialConfig: base });
    await fireEvent.click(screen.getByRole('tab', { name: 'Claude' }));
    const field = await screen.findByDisplayValue(/claude mcp add/);
    expect((field as HTMLInputElement).value).toBe(
      'claude mcp add --scope user deskboard -- "C:\\Deskboard\\deskboard.exe" --mcp',
    );
  });

  it('opens on the widgets without any, else on the general settings', () => {
    render(SettingsApp, { initialConfig: base });
    expect(screen.getByRole('tab', { selected: true }).textContent?.trim()).toBe('Widgets');
    cleanup();
    const withWidget = {
      ...base,
      widgets: [{ id: 'w1', name: 'Projet', accent: '#fff' }],
    } as unknown as Config;
    render(SettingsApp, { initialConfig: withWidget });
    expect(screen.getByRole('tab', { selected: true }).textContent?.trim()).toBe('Général');
  });

  it('moves between sections with the arrow keys', async () => {
    render(SettingsApp, { initialConfig: base });
    const widgets = screen.getByRole('tab', { name: 'Widgets' });
    await fireEvent.keyDown(widgets, { key: 'ArrowDown' });
    const linear = screen.getByRole('tab', { name: 'Linear' });
    expect(linear.getAttribute('aria-selected')).toBe('true');
    expect(document.activeElement).toBe(linear);
    expect(screen.getByLabelText('Rafraîchissement (minutes)')).toBeTruthy();
    await fireEvent.keyDown(linear, { key: 'Home' });
    expect(screen.getByRole('tab', { name: 'Général' }).getAttribute('aria-selected')).toBe('true');
  });

  it('shows the recovery notice', () => {
    render(SettingsApp, {
      initialConfig: base,
      notice: { code: 'configRecoveredFromBackup', detail: 'line 3' },
    });
    expect(screen.getByText(/version précédente a été restaurée/)).toBeTruthy();
  });
});
