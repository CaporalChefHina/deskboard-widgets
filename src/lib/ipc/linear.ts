import type { LinearStatus } from '$lib/bindings/LinearStatus';
import { call } from './invoke';

export type { LinearStatus };

/** Whether a key is stored and whose it is. The key itself never reaches the front. */
export function linearStatus(): Promise<LinearStatus> {
  return call<LinearStatus>('linear_status');
}

/** Checks the key against Linear, then stores it in the Windows Credential Manager. */
export function setLinearKey(key: string): Promise<LinearStatus> {
  return call<LinearStatus>('set_linear_key', { key });
}

export function deleteLinearKey(): Promise<LinearStatus> {
  return call<LinearStatus>('delete_linear_key');
}
