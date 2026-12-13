import { expect, test } from '@playwright/test';
import { category, config, task, widget } from './fixtures/configs';
import {
  WIDGET_SIZES,
  expectControlsInsideViewport,
  expectNoHorizontalOverflow,
  openWithFixture,
} from './helpers';

for (const size of WIDGET_SIZES) {
  for (const theme of ['dark', 'light'] as const) {
    test(`empty widget at ${size.name} size, ${theme}`, async ({ page }) => {
      await page.setViewportSize({ width: size.width, height: size.height });
      const w = widget({ size: size.size });
      const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
        window: `widget-${w.id}`,
        config: config([w], { theme }),
      });
      // The first module is always on screen, whatever the size.
      await expect(page.getByText('Aucune action.')).toBeVisible();
      await expect(page.getByRole('button', { name: 'Configurer' }).first()).toBeVisible();
      await expectNoHorizontalOverflow(page);
      await expectControlsInsideViewport(page, {
        vertical: size.size.rows <= 2,
      });
      await page.screenshot({ path: `test-results/visual/empty-${size.name}-${theme}.png` });
      expect(errors).toEqual([]);
    });
  }
}

test('a category whose tasks are all done shows the last one and offers to add', async ({
  page,
}) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget({
    size: { cols: 4, rows: 2 },
    modules: [
      category('Tâches', [task('a', { done: true }), task('b', { done: true, doneAt: 9 })]),
    ],
  });
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await expect(page.getByRole('checkbox', { name: 'Rouvrir b' })).toBeChecked();
  await expect(page.getByRole('button', { name: 'Ajouter une tâche' })).toBeVisible();
});

test('a deleted widget explains itself instead of staying blank', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  await openWithFixture(page, '/widget.html?id=gone', {
    window: 'widget-gone',
    config: config([]),
  });
  await expect(page.getByRole('alert')).toHaveText('Ce widget n’existe plus.');
});
