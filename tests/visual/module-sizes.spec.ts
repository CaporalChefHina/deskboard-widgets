import { expect, test } from '@playwright/test';
import type { ModuleKind } from '../../src/lib/bindings/ModuleKind';
import { LIMITS } from '../../src/lib/widgets/modules';
import { category, config, modules, task, widget } from './fixtures/configs';
import {
  expectControlsInsideModules,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  followExpansion,
  openWithFixture,
} from './helpers';

/** A widget as wide as the widest module checked, holding one module of `kind`. */
const COLS = 4;

function single(kind: ModuleKind, w: number, h: number) {
  const module =
    kind === 'todos'
      ? category('Une catégorie au nom long', [
          task('Fait', { done: true }),
          task('Une tâche au titre assez long pour être coupé'),
          task('Deuxième tâche'),
        ])
      : modules(kind)[0]!;
  return widget({
    name: 'Projet',
    size: { cols: COLS, rows: Math.max(2, Math.ceil(h / 2) + 1) },
    links: [{ id: 'l1', url: 'https://github.com/x/y', label: null, iconOverride: null }],
    actions: [
      {
        id: 'a1',
        label: 'Dossier du projet',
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
    modules: [{ ...module, w, h }],
  });
}

/** Every width from the kind's minimum, at its minimum height and a few taller ones. */
function sizesOf(kind: ModuleKind): [number, number][] {
  const { minW, minH, maxH } = LIMITS[kind];
  const heights = [...new Set([minH, 2, 3, 4])].filter((h) => h >= minH && h <= (maxH ?? 24));
  const sizes: [number, number][] = [];
  for (let w = minW; w <= COLS; w++) for (const h of heights) sizes.push([w, h]);
  return sizes;
}

for (const kind of ['overall', 'actions', 'todos', 'milestones'] as const) {
  for (const [w, h] of sizesOf(kind)) {
    for (const editing of [false, true]) {
      test(`${kind} module ${w}×${h}, ${editing ? 'unlocked' : 'unfolded'}`, async ({ page }) => {
        const widget = single(kind, w, h);
        const width = COLS * 96;
        await page.setViewportSize({ width, height: widget.size.rows * 84 });
        const errors = await openWithFixture(page, `/widget.html?id=${widget.id}`, {
          window: `widget-${widget.id}`,
          config: config([widget]),
          editing,
        });
        await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
        if (editing) await followExpansion(page, width);
        await expectNoHorizontalOverflow(page);
        await expectTruncatedTextHasTitle(page);
        await expectControlsInsideModules(page);
        await page.screenshot({
          path: `test-results/visual/module-${kind}-${w}x${h}-${editing ? 'edit' : 'rest'}.png`,
        });
        expect(errors).toEqual([]);
      });
    }
  }
}
