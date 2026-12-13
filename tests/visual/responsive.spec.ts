import { expect, test } from '@playwright/test';
import { category, config, modules, task, widget } from './fixtures/configs';
import {
  expectControlsInsideViewport,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  followExpansion,
  openWithFixture,
} from './helpers';

/** Every kind of content, so each size is checked with something in every module. */
const full = widget({
  name: 'Un projet au nom plutôt long',
  links: [
    { id: 'l1', url: 'https://github.com/x/y', label: null, iconOverride: null },
    { id: 'l2', url: 'https://linear.app/team', label: 'Linear', iconOverride: null },
  ],
  actions: [
    {
      id: 'a1',
      label: 'Dossier',
      icon: 'folder',
      type: 'openFolder',
      path: 'C:/P',
      url: null,
      command: null,
      args: [],
    },
    {
      id: 'a2',
      label: 'Claude',
      icon: 'terminal',
      type: 'claudeTerminal',
      path: 'C:/P',
      url: null,
      command: null,
      args: [],
    },
  ],
  progress: {
    ...widget().progress,
    source: 'manual',
    manualSegments: [
      { id: 's1', name: 'Fondations', done: 12, total: 20, color: '#4cb782' },
      { id: 's2', name: 'Finitions avec un nom long', done: 3, total: 10, color: '#f2c94c' },
    ],
  },
  modules: [
    ...modules('overall', 'actions'),
    category('Backend', [
      task('Fait', { done: true }),
      task('Une tâche au titre assez long pour être coupé'),
      task('Deuxième tâche'),
      task('Troisième tâche'),
    ]),
    ...modules('milestones'),
  ],
});

const SIZES = [
  [2, 2],
  [3, 2],
  [4, 2],
  [6, 2],
  [2, 4],
  [3, 3],
  [5, 3],
  [8, 4],
  [8, 6],
] as const;

for (const [cols, rows] of SIZES) {
  for (const editing of [false, true]) {
    test(`a full ${cols}×${rows} widget, ${editing ? 'unlocked' : 'folded'}`, async ({ page }) => {
      const width = cols * 96;
      const height = rows * 84;
      await page.setViewportSize({ width, height });
      const w = { ...full, size: { cols, rows } };
      const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
        window: `widget-${w.id}`,
        config: config([w]),
        editing,
      });
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
      if (editing) await followExpansion(page, width);
      await expectNoHorizontalOverflow(page);
      await expectTruncatedTextHasTitle(page);
      await expectControlsInsideViewport(page, { vertical: false });
      await page.screenshot({
        path: `test-results/visual/responsive-${cols}x${rows}-${editing ? 'edit' : 'folded'}.png`,
      });
      expect(errors).toEqual([]);
    });
  }
}
