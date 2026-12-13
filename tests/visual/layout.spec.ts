import { expect, test } from '@playwright/test';
import { category, config, modules, task, widget } from './fixtures/configs';
import {
  WIDGET_SIZES,
  expectControlsInsideViewport,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  openWithFixture,
} from './helpers';

const full = widget({
  name: 'Deskboard',
  progress: {
    source: 'manual',
    display: 'global',
    linearProjectId: null,
    includeNoMilestone: true,
    segmentWidth: 'byIssueCount',
    milestoneColors: {},
    manualSegments: [
      { id: 's1', name: 'V1', done: 12, total: 20, color: '#4cb782' },
      { id: 's2', name: 'V2', done: 3, total: 10, color: '#f2c94c' },
    ],
  },
  modules: [
    ...modules('overall', 'actions'),
    category('Projet', [
      task('Scaffold', { done: true }),
      task('Grille d’icônes du bureau'),
      task('Mode édition façon macOS'),
      task('Mises en page par taille avec un intitulé très long qui déborde'),
      task('Fenêtre de configuration'),
      task('Galerie'),
    ]),
    ...modules('milestones'),
  ],
  links: [
    {
      id: 'l1',
      url: 'https://github.com/CaporalChefHina/deskboard',
      label: null,
      iconOverride: null,
    },
    { id: 'l2', url: 'https://linear.app/acme', label: 'Linear', iconOverride: null },
  ],
  actions: [
    {
      id: 'a1',
      label: 'Dossier',
      icon: 'folder',
      type: 'openFolder',
      path: 'C:\\Projets',
      url: null,
      command: null,
      args: [],
    },
    {
      id: 'a2',
      label: 'Claude',
      icon: 'terminal',
      type: 'claudeTerminal',
      path: 'C:\\Projets',
      url: null,
      command: null,
      args: [],
    },
  ],
});

for (const size of WIDGET_SIZES) {
  for (const [content, base] of [
    ['empty', widget()],
    ['full', full],
  ] as const) {
    for (const theme of ['dark', 'light'] as const) {
      test(`layout ${size.name} ${content} ${theme}`, async ({ page }) => {
        await page.setViewportSize({ width: size.width, height: size.height });
        const w = { ...base, size: size.size };
        const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
          window: `widget-${w.id}`,
          config: config([w], { theme }),
        });
        await expect(page.getByRole('heading', { level: 1 })).toHaveText(w.name);
        await expectNoHorizontalOverflow(page);
        await expectTruncatedTextHasTitle(page);
        const compact = size.size.rows <= 2;
        // Large sizes scroll inside the widget; compact ones never do.
        await expectControlsInsideViewport(page, { vertical: compact });
        if (compact) {
          // Compact widgets never scroll, as on iOS.
          const scrolls = await page.evaluate(() => {
            const body = document.querySelector<HTMLElement>('.body');
            return body ? body.scrollHeight > body.clientHeight + 1 : false;
          });
          expect(scrolls, 'compact widget content scrolls').toBe(false);
        }
        await page.screenshot({
          path: `test-results/visual/layout-${size.name}-${content}-${theme}.png`,
        });
        expect(errors).toEqual([]);
      });
    }
  }
}

test('a small widget shows the overall progress and its first module', async ({ page }) => {
  await page.setViewportSize({ width: 192, height: 168 });
  const w = { ...full, size: { cols: 2, rows: 2 } };
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await expect(page.locator('.overall').getByRole('progressbar')).toBeVisible();
  await expect(page.getByText('50 %')).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Actions' })).toBeVisible();
  // Below the fold: drawn faded, out of reach.
  await expect(
    page.locator('.cell[inert]', { has: page.getByRole('heading', { name: 'Projet' }) }),
  ).toHaveCount(1);
});

test('a collapsed medium widget shows its first row of modules', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = { ...full, size: { cols: 4, rows: 2 } };
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await expect(page.getByRole('heading', { name: 'Actions' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Projet' })).toBeVisible();
  // Below the fold: drawn faded, out of reach.
  await expect(
    page.locator('.cell[inert]', { has: page.getByRole('heading', { name: 'Progressions' }) }),
  ).toHaveCount(1);
});

test('nothing in a widget shows a scrollbar', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = { ...full, size: { cols: 4, rows: 2 } };
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  const content = page.locator('.module .content').first();
  await expect(content).toHaveCSS('scrollbar-width', 'none');
  // Wider than tall content would still scroll with the wheel: no scrollbar takes room.
  const gutter = await content.evaluate((e: HTMLElement) => e.offsetWidth - e.clientWidth);
  expect(gutter).toBe(0);
});
