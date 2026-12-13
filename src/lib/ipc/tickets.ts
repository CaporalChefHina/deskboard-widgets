import type { Config } from '$lib/bindings/Config';
import type { GithubStatus } from '$lib/bindings/GithubStatus';
import { call } from './invoke';

export type { GithubStatus };

/** Whether a GitHub token is stored and whose it is. The token never reaches the front. */
export function githubStatus(): Promise<GithubStatus> {
  return call<GithubStatus>('github_status');
}

/** Checks the token against GitHub, then stores it in the Windows Credential Manager. */
export function setGithubToken(token: string): Promise<GithubStatus> {
  return call<GithubStatus>('set_github_token', { token });
}

export function deleteGithubToken(): Promise<GithubStatus> {
  return call<GithubStatus>('delete_github_token');
}

/**
 * Creates the ticket of a saved task where its module sends tickets (Linear or GitHub),
 * and saves the link on the task. Only ids are sent: Rust reads the task from the config.
 */
export function createTaskTicket(
  widgetId: string,
  moduleId: string,
  taskId: string,
): Promise<Config> {
  return call<Config>('create_task_ticket', { widgetId, moduleId, taskId });
}
