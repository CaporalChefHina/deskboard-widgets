import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import LinearKey from './LinearKey.svelte';

afterEach(async () => {
  cleanup();
  await new Promise((resolve) => setTimeout(resolve));
  clearMocks();
});

describe('LinearKey', () => {
  it('checks and saves a key, then forgets the typed value', async () => {
    const sent: unknown[] = [];
    mockIPC((cmd, args) => {
      if (cmd === 'linear_status') return { configured: false, viewer: null };
      if (cmd === 'set_linear_key') {
        sent.push(args);
        return { configured: true, viewer: 'Hina' };
      }
      return null;
    });
    render(LinearKey);
    const field = screen.getByLabelText('Clé API Linear') as HTMLInputElement;
    expect(field.type).toBe('password');
    await fireEvent.input(field, { target: { value: 'lin_api_123' } });
    await fireEvent.submit(field.closest('form')!);
    expect(sent).toEqual([{ key: 'lin_api_123' }]);
    expect(await screen.findByText('Clé valide pour Hina.')).toBeTruthy();
    expect(field.value).toBe('');
  });

  it('shows why a key was refused', async () => {
    mockIPC((cmd) => {
      if (cmd === 'linear_status') return { configured: false, viewer: null };
      throw { code: 'linearKeyInvalid', detail: null };
    });
    render(LinearKey);
    const field = screen.getByLabelText('Clé API Linear');
    await fireEvent.input(field, { target: { value: 'nope' } });
    await fireEvent.submit(field.closest('form')!);
    expect(await screen.findByRole('alert')).toHaveProperty(
      'textContent',
      'Linear a refusé cette clé API.',
    );
  });
});
