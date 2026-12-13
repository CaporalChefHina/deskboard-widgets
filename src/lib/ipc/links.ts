import { call } from './invoke';

/** Opens a link with its default app. Rust re-checks the scheme (`UrlNotAllowed`). */
export function openUrl(url: string): Promise<void> {
  return call<void>('open_url', { url });
}
