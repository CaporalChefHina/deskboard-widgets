import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import GithubToken from './GithubToken.svelte';

afterEach(async () => {
  cleanup();
  await new Promise((resolve) => setTimeout(resolve));
  clearMocks();
});

describe('GithubToken', () => {
  it('checks and saves a token, then forgets the typed value', async () => {
    const sent: unknown[] = [];
    mockIPC((cmd, args) => {
      if (cmd === 'github_status') return { configured: false, viewer: null };
      if (cmd === 'set_github_token') {
        sent.push(args);
        return { configured: true, viewer: 'Hina' };
      }
      return null;
    });
    render(GithubToken);
    const field = screen.getByLabelText('Jeton GitHub') as HTMLInputElement;
    expect(field.type).toBe('password');
    await fireEvent.input(field, { target: { value: 'github_pat_123' } });
    await fireEvent.submit(field.closest('form')!);
    expect(sent).toEqual([{ token: 'github_pat_123' }]);
    expect(await screen.findByText('Jeton valide pour Hina.')).toBeTruthy();
    expect(field.value).toBe('');
  });

  it('shows why a token was refused', async () => {
    mockIPC((cmd) => {
      if (cmd === 'github_status') return { configured: false, viewer: null };
      throw { code: 'githubTokenInvalid', detail: null };
    });
    render(GithubToken);
    const field = screen.getByLabelText('Jeton GitHub');
    await fireEvent.input(field, { target: { value: 'nope' } });
    await fireEvent.submit(field.closest('form')!);
    expect(await screen.findByRole('alert')).toHaveProperty(
      'textContent',
      'GitHub a refusé ce jeton.',
    );
  });
});
