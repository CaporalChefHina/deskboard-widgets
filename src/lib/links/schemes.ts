/**
 * URL schemes a link or an `openUrl` action may open. Mirrors `ALLOWED_SCHEMES` in
 * `src-tauri/src/links.rs`, which re-checks before opening anything.
 */
export const ALLOWED_SCHEMES = [
  'http:',
  'https:',
  'notion:',
  'discord:',
  'steam:',
  'linear:',
] as const;

export function isAllowedUrl(url: string): boolean {
  try {
    const { protocol } = new URL(url.trim());
    return (ALLOWED_SCHEMES as readonly string[]).includes(protocol.toLowerCase());
  } catch {
    return false;
  }
}
