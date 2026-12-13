import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, it } from 'vitest';
import { call } from '$lib/ipc/invoke';
import { setLanguage } from '$lib/i18n';
import { DeskboardError, isAppError, toDeskboardError } from './index';
import { ERROR_MESSAGES } from './messages';

afterEach(() => {
  clearMocks();
  setLanguage('fr');
});

describe('toDeskboardError', () => {
  it('keeps the code and detail of an error sent by Rust', () => {
    const error = toDeskboardError({ code: 'invalidArgument', detail: 'width' });
    expect(error).toBeInstanceOf(DeskboardError);
    expect(error.code).toBe('invalidArgument');
    expect(error.detail).toBe('width');
  });

  it('turns an unknown code into an internal error', () => {
    const error = toDeskboardError({ code: 'somethingNew', detail: null });
    expect(error.code).toBe('internal');
  });

  it('turns a plain Error or string into an internal error with its message', () => {
    expect(toDeskboardError(new Error('boom')).detail).toBe('boom');
    expect(toDeskboardError('oops').detail).toBe('oops');
  });

  it('returns the same instance for a DeskboardError', () => {
    const error = new DeskboardError('internal');
    expect(toDeskboardError(error)).toBe(error);
  });
});

describe('isAppError', () => {
  it('rejects values that do not look like an AppError', () => {
    expect(isAppError(null)).toBe(false);
    expect(isAppError({ code: 'internal', detail: 3 })).toBe(false);
    expect(isAppError({ code: 'internal' })).toBe(true);
  });
});

describe('ERROR_MESSAGES', () => {
  it('has a non-empty message for every code', () => {
    for (const message of Object.values(ERROR_MESSAGES)) {
      expect(message().length).toBeGreaterThan(0);
    }
  });

  it('follows the active language', () => {
    const error = new DeskboardError('internal');
    setLanguage('fr');
    const french = error.userMessage;
    setLanguage('en');
    expect(error.userMessage).not.toBe(french);
  });
});

describe('call', () => {
  it('returns the command result', async () => {
    mockIPC((cmd) => (cmd === 'ping' ? 'pong' : undefined));
    await expect(call<string>('ping')).resolves.toBe('pong');
  });

  it('rejects with a DeskboardError carrying the Rust code', async () => {
    mockIPC(() => {
      throw { code: 'invalidArgument', detail: 'bad' };
    });
    await expect(call('anything')).rejects.toMatchObject({
      name: 'DeskboardError',
      code: 'invalidArgument',
      detail: 'bad',
    });
  });
});
