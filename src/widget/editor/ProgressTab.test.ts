import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { chooseOption } from '$lib/testing/select';
import { widget } from '$lib/testing/fixtures';
import ProgressTab from './ProgressTab.svelte';

beforeEach(() => {
  mockIPC((cmd) => {
    if (cmd === 'list_linear_projects') return [{ id: 'p1', name: 'Deskboard' }];
    if (cmd === 'linear_snapshot') return { entries: {}, errors: {} };
    return null;
  });
});

afterEach(async () => {
  cleanup();
  await new Promise((resolve) => setTimeout(resolve));
  clearMocks();
});

describe('ProgressTab', () => {
  it('switching to Linear loads the projects to choose from', async () => {
    const onchange = vi.fn();
    const progress = widget().progress;
    const { rerender } = render(ProgressTab, { progress, onchange });
    await fireEvent.click(screen.getByRole('radio', { name: 'Projet Linear' }));
    expect(onchange).toHaveBeenLastCalledWith({ ...progress, source: 'linear' });
    await rerender({ progress: { ...progress, source: 'linear' }, onchange });
    const select = await screen.findByLabelText('Projet');
    await chooseOption(select, 'Deskboard');
    expect(onchange).toHaveBeenLastCalledWith({
      ...progress,
      source: 'linear',
      linearProjectId: 'p1',
    });
  });

  it('edits manual segments and never stores negative counts', async () => {
    const onchange = vi.fn();
    const progress = {
      ...widget().progress,
      source: 'manual' as const,
      manualSegments: [{ id: 's1', name: 'V1', done: 2, total: 10, color: '#fff' }],
    };
    render(ProgressTab, { progress, onchange, palette: ['#4ea7fc'] });
    await fireEvent.change(screen.getByLabelText('Fait'), { target: { value: '-4' } });
    expect(onchange.mock.lastCall?.[0].manualSegments[0].done).toBe(0);
    await fireEvent.click(screen.getByRole('button', { name: '+ Ajouter un palier' }));
    expect(onchange.mock.lastCall?.[0].manualSegments).toHaveLength(2);
  });
});
