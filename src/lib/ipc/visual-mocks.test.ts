import { clearMocks } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, it } from 'vitest';
import type { Config } from '$lib/bindings/Config';
import { getConfig, saveConfig } from './config';
import { installVisualMocks } from './visual-mocks';

afterEach(() => clearMocks());

describe('installVisualMocks', () => {
  it('answers get_config from the fixture and keeps saved changes', async () => {
    const config = { version: 1, settings: {}, widgets: [] } as unknown as Config;
    installVisualMocks({ window: 'settings', config });
    expect((await getConfig()).config).toEqual(config);
    await saveConfig({ ...config, version: 2 });
    expect((await getConfig()).config.version).toBe(2);
  });
});
