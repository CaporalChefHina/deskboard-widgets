import type { AppError } from '$lib/bindings/AppError';
import type { ErrorCode } from '$lib/bindings/ErrorCode';
import { ERROR_MESSAGES } from './messages';

export type { AppError, ErrorCode };

const KNOWN_CODES = new Set<string>(Object.keys(ERROR_MESSAGES));

/** Error thrown by every IPC wrapper: always carries a known code. */
export class DeskboardError extends Error {
  readonly code: ErrorCode;
  readonly detail: string | null;

  constructor(code: ErrorCode, detail: string | null = null) {
    super(detail ? `${code}: ${detail}` : code);
    this.name = 'DeskboardError';
    this.code = code;
    this.detail = detail;
  }

  /** Translated message for the user, in the active language. */
  get userMessage(): string {
    return ERROR_MESSAGES[this.code]();
  }
}

export function isAppError(value: unknown): value is AppError {
  if (typeof value !== 'object' || value === null) return false;
  const { code, detail } = value as Record<string, unknown>;
  return (
    typeof code === 'string' &&
    KNOWN_CODES.has(code) &&
    (detail === null || detail === undefined || typeof detail === 'string')
  );
}

/** Converts anything thrown by Tauri or by our code into a DeskboardError. */
export function toDeskboardError(error: unknown): DeskboardError {
  if (error instanceof DeskboardError) return error;
  if (isAppError(error)) return new DeskboardError(error.code, error.detail ?? null);
  const detail = error instanceof Error ? error.message : String(error);
  return new DeskboardError('internal', detail);
}

export function errorMessage(code: ErrorCode): string {
  return ERROR_MESSAGES[code]();
}
