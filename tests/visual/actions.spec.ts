import { expect, test } from '@playwright/test';
import type { Action } from '../../src/lib/bindings/Action';
import { config, modules, widget } from './fixtures/configs';
import {
  expectControlsInsideViewport,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  EDITOR_WIDTH,
  followExpansion,
  openWithFixture,
} from './helpers';

const actions: Action[] = [
  {
    id: 'a1',
    label: 'Dossier du projet',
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
  {
    id: 'a3',
    label: 'Tableau Linear',
    icon: 'globe',
    type: 'openUrl',
    path: null,
    url: 'https://linear.app',
    command: null,
    args: [],
  },
  {
    id: 'a4',
    label: 'Lancer Godot avec un libellé long',
    icon: 'gamepad-2',
    type: 'command',
    path: null,
    url: null,
    command: 'godot.exe',
    args: ['--editor'],
  },
];

for (const size of [
  { name: 'large', size: { cols: 4, rows: 4 }, width: 384, height: 336 },
  { name: 'extraLarge', size: { cols: 8, rows: 4 }, width: 768, height: 336 },
] as const) {
  test(`actions grid in a ${size.name} widget`, async ({ page }) => {
    await page.setViewportSize({ width: size.width, height: size.height });
    const w = widget({ size: size.size, actions });
    const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      config: config([w]),
    });
    await expect(page.getByRole('button', { name: 'Claude' })).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectTruncatedTextHasTitle(page);
    await expectControlsInsideViewport(page, { vertical: false });
    await page.screenshot({ path: `test-results/visual/actions-${size.name}.png` });
    expect(errors).toEqual([]);
  });
}

test('a narrow actions module shows its icons only', async ({ page }) => {
  // About one icon cell of room: the module grid (#96) gives modules this width.
  await page.setViewportSize({ width: 128, height: 168 });
  const w = widget({
    size: { cols: 2, rows: 2 },
    actions,
    modules: [{ ...modules('actions')[0]!, w: 1, h: 2 }],
  });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  const claude = page.getByRole('button', { name: 'Claude' });
  await expect(claude).toBeVisible();
  await expect(claude.locator('.label')).toBeHidden();
  await expect(claude).toHaveAttribute('title', 'Claude');
  await expectNoHorizontalOverflow(page);
  await page.screenshot({ path: 'test-results/visual/actions-narrow.png' });
  expect(errors).toEqual([]);
});

test('actions settings', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget({ actions });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    editor: 'actions',
    editing: true,
    config: config([w]),
  });
  await followExpansion(page, EDITOR_WIDTH);
  await expect(page.getByRole('group', { name: 'Ajouter une action' })).toBeVisible();
  await expect(page.getByLabel('Libellé')).toHaveCount(4);
  await expectNoHorizontalOverflow(page);
  await page.screenshot({ path: 'test-results/visual/config-actions.png', fullPage: true });
  expect(errors).toEqual([]);
});
