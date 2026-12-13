import { describe, expect, it } from 'vitest';
import { BRAND_ICONS, DEFAULT_ICON_RULES, FALLBACK_ICON, detectIcon, isBrandIcon } from './icons';
import { isAllowedUrl } from './schemes';

describe('detectIcon', () => {
  it.each([
    ['https://www.notion.so/workspace/Page-123', 'notion'],
    ['https://team.notion.site/doc', 'notion'],
    ['https://linear.app/acme/issue/ENG-1', 'linear'],
    ['https://github.com/CaporalChefHina/deskboard', 'github'],
    ['https://gist.github.com/x', 'github'],
    ['https://gitlab.com/group/project', 'gitlab'],
    ['https://discord.com/channels/1/2', 'discord'],
    ['https://discord.gg/abc', 'discord'],
    ['https://www.figma.com/file/x', 'figma'],
    ['https://www.youtube.com/watch?v=1', 'youtube'],
    ['https://youtu.be/1', 'youtube'],
    ['https://store.steampowered.com/app/1', 'steam'],
    ['https://partner.steamgames.com/apps', 'steam'],
    ['https://steamcommunity.com/id/me', 'steam'],
    ['https://someone.itch.io/game', 'itchio'],
    ['https://trello.com/b/x', 'trello'],
    ['https://docs.google.com/document/d/1', 'googledrive'],
    ['https://drive.google.com/drive/folders/1', 'googledrive'],
    ['https://vercel.com/dashboard', 'vercel'],
    ['https://my-app.vercel.app', 'vercel'],
    ['https://x.com/someone', 'x'],
    ['https://twitter.com/someone', 'x'],
    ['https://www.reddit.com/r/rust', 'reddit'],
  ])('%s → %s', (url, icon) => {
    expect(detectIcon(url)).toBe(icon);
  });

  it('recognises app schemes on their own', () => {
    expect(detectIcon('notion://www.notion.so/page')).toBe('notion');
    expect(detectIcon('steam://run/570')).toBe('steam');
    expect(detectIcon('linear://acme/issue/ENG-1')).toBe('linear');
  });

  it('falls back to the generic link icon, without guessing look-alike domains', () => {
    expect(detectIcon('https://example.com')).toBe(FALLBACK_ICON);
    expect(detectIcon('https://notgithub.com')).toBe(FALLBACK_ICON);
    expect(detectIcon('https://github.com.evil.example')).toBe(FALLBACK_ICON);
    expect(detectIcon('pas une url')).toBe(FALLBACK_ICON);
  });

  it('uses the override first, then user rules before built-in ones', () => {
    expect(detectIcon('https://github.com/x', { override: 'gitlab' })).toBe('gitlab');
    expect(detectIcon('https://github.com/x', { override: '  ' })).toBe('github');
    const rules = [
      { domain: 'git.mycompany.fr', icon: 'gitlab' },
      { domain: 'github.com', icon: 'trello' },
    ];
    expect(detectIcon('https://git.mycompany.fr/repo', { rules })).toBe('gitlab');
    expect(detectIcon('https://github.com/x', { rules })).toBe('trello');
  });

  it('only points at icons that exist', () => {
    for (const rule of DEFAULT_ICON_RULES) expect(isBrandIcon(rule.icon), rule.icon).toBe(true);
    expect(Object.keys(BRAND_ICONS)).toHaveLength(14);
  });
});

describe('isAllowedUrl', () => {
  it.each([
    'https://example.com',
    'http://localhost:3000',
    'notion://www.notion.so/x',
    'discord://discord.com/channels/1',
    'steam://run/570',
    'linear://team/issue/1',
    '  HTTPS://EXAMPLE.COM  ',
  ])('allows %s', (url) => {
    expect(isAllowedUrl(url)).toBe(true);
  });

  it.each([
    'javascript:alert(1)',
    'file:///C:/Windows/System32/cmd.exe',
    'ms-settings:privacy',
    'data:text/html,<script>',
    'vscode://file/x',
    'pas une url',
    '',
  ])('refuses %s', (url) => {
    expect(isAllowedUrl(url)).toBe(false);
  });
});
