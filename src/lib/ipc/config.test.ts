import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, it } from 'vitest';
import type { Config } from '$lib/bindings/Config';
import { config as makeConfig } from '$lib/testing/fixtures';
import { getConfig, saveConfig } from './config';

afterEach(() => clearMocks());

const config: Config = makeConfig();

describe('config IPC', () => {
  it('reads the snapshot from get_config', async () => {
    mockIPC((cmd) => (cmd === 'get_config' ? { config, notice: null } : undefined));
    await expect(getConfig()).resolves.toEqual({ config, notice: null });
  });

  it('sends the config to save_config and returns what Rust stored', async () => {
    let received: unknown;
    mockIPC((cmd, args) => {
      if (cmd !== 'save_config') return undefined;
      received = args;
      return { ...config, settings: { ...config.settings, linearRefreshMinutes: 30 } };
    });
    const saved = await saveConfig(config);
    expect(received).toEqual({ config });
    expect(saved.settings.linearRefreshMinutes).toBe(30);
  });

  it('surfaces a write failure as a typed error', async () => {
    mockIPC(() => {
      throw { code: 'configWrite', detail: 'disk full' };
    });
    await expect(saveConfig(config)).rejects.toMatchObject({ code: 'configWrite' });
  });
});
