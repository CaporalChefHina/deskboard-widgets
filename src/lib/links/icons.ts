import {
  siDiscord,
  siFigma,
  siGithub,
  siGitlab,
  siGoogledrive,
  siItchdotio,
  siLinear,
  siNotion,
  siReddit,
  siSteam,
  siTrello,
  siVercel,
  siX,
  siYoutube,
  type SimpleIcon,
} from 'simple-icons';

/** Brand icons a link can show. Add an entry here to support a new brand. */
export const BRAND_ICONS = {
  notion: siNotion,
  linear: siLinear,
  github: siGithub,
  gitlab: siGitlab,
  discord: siDiscord,
  figma: siFigma,
  youtube: siYoutube,
  steam: siSteam,
  itchio: siItchdotio,
  trello: siTrello,
  googledrive: siGoogledrive,
  vercel: siVercel,
  x: siX,
  reddit: siReddit,
} as const satisfies Record<string, SimpleIcon>;

export type BrandIcon = keyof typeof BRAND_ICONS;

export interface IconRule {
  /** A domain; it also matches its subdomains (`github.com` matches `gist.github.com`). */
  domain: string;
  icon: string;
}

/** Built-in detection table. Users extend it with `settings.linkIcons` (checked first). */
export const DEFAULT_ICON_RULES: readonly IconRule[] = [
  { domain: 'notion.so', icon: 'notion' },
  { domain: 'notion.site', icon: 'notion' },
  { domain: 'linear.app', icon: 'linear' },
  { domain: 'github.com', icon: 'github' },
  { domain: 'gitlab.com', icon: 'gitlab' },
  { domain: 'discord.com', icon: 'discord' },
  { domain: 'discord.gg', icon: 'discord' },
  { domain: 'figma.com', icon: 'figma' },
  { domain: 'youtube.com', icon: 'youtube' },
  { domain: 'youtu.be', icon: 'youtube' },
  { domain: 'store.steampowered.com', icon: 'steam' },
  { domain: 'partner.steamgames.com', icon: 'steam' },
  { domain: 'steamcommunity.com', icon: 'steam' },
  { domain: 'itch.io', icon: 'itchio' },
  { domain: 'trello.com', icon: 'trello' },
  { domain: 'docs.google.com', icon: 'googledrive' },
  { domain: 'drive.google.com', icon: 'googledrive' },
  { domain: 'vercel.com', icon: 'vercel' },
  { domain: 'vercel.app', icon: 'vercel' },
  { domain: 'x.com', icon: 'x' },
  { domain: 'twitter.com', icon: 'x' },
  { domain: 'reddit.com', icon: 'reddit' },
];

/** Custom schemes that identify an app on their own (`notion://…`, `steam://…`). */
const SCHEME_ICONS: Record<string, BrandIcon> = {
  'notion:': 'notion',
  'linear:': 'linear',
  'discord:': 'discord',
  'steam:': 'steam',
};

/** Generic icon (lucide `link`) for anything not recognised; never fetched from the network. */
export const FALLBACK_ICON = 'link';

export function isBrandIcon(name: string): name is BrandIcon {
  return Object.hasOwn(BRAND_ICONS, name);
}

function matches(host: string, domain: string): boolean {
  const d = domain
    .trim()
    .toLowerCase()
    .replace(/^\*?\./, '');
  return d !== '' && (host === d || host.endsWith(`.${d}`));
}

/**
 * Icon for a link: its explicit override, else the first matching rule (user rules
 * first, then built-in ones), else the generic link icon.
 */
export function detectIcon(
  url: string,
  options: { override?: string | null; rules?: readonly IconRule[] } = {},
): string {
  if (options.override && options.override.trim() !== '') return options.override.trim();
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return FALLBACK_ICON;
  }
  const byScheme = SCHEME_ICONS[parsed.protocol];
  if (byScheme) return byScheme;
  const host = parsed.hostname.toLowerCase().replace(/^www\./, '');
  const rule = [...(options.rules ?? []), ...DEFAULT_ICON_RULES].find((r) =>
    matches(host, r.domain),
  );
  return rule?.icon ?? FALLBACK_ICON;
}
