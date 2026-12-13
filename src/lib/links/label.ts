import type { Link } from '$lib/bindings/Link';

/** What a link shows in its tooltip: its label, else its host (without `www.`), else the URL. */
export function linkLabel(link: Pick<Link, 'url' | 'label'>): string {
  const label = link.label?.trim();
  if (label) return label;
  try {
    const { hostname, pathname } = new URL(link.url);
    const host = hostname.replace(/^www\./, '');
    if (host) return host;
    return pathname || link.url;
  } catch {
    return link.url;
  }
}
