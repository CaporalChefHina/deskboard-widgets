import { call } from './invoke';

/** Runs an action. Only ids are sent: Rust reads the action back from the config. */
export function runAction(widgetId: string, actionId: string): Promise<void> {
  return call<void>('run_action', { widgetId, actionId });
}
