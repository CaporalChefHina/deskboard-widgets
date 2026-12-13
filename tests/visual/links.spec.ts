import { expect, test } from '@playwright/test';
import { config, widget } from './fixtures/configs';
import {
  expectControlsInsideViewport,
  expectNoHorizontalOverflow,
  openWithFixture,
} from './helpers';

const links = [
  'https://github.com/CaporalChefHina/deskboard',
  'https://linear.app/acme',
  'https://www.notion.so/page',
  'https://discord.gg/abc',
  'https://www.figma.com/file/x',
  'https://store.steampowered.com/app/1',
  'https://example.com/docs',
].map((url, i) => ({ id: `l${i}`, url, label: null, iconOverride: null }));

test('a large widget shows one icon button per link', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 336 });
  const w = widget({ size: { cols: 4, rows: 4 }, links });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  const buttons = page
    .getByRole('list')
    .filter({ has: page.getByRole('button', { name: 'github.com' }) })
    .getByRole('button');
  await expect(buttons).toHaveCount(links.length);
  await expect(page.getByRole('button', { name: 'example.com' })).toBeVisible();
  await expectNoHorizontalOverflow(page);
  await expectControlsInsideViewport(page, { vertical: false });
  await page.screenshot({ path: 'test-results/visual/links-large.png' });
  expect(errors).toEqual([]);
});

test('the add-link button is a small circle with its plus in the middle', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget({ name: 'Card Bot' });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
    editing: true,
  });
  const add = page.getByRole('button', { name: 'Ajouter un lien' });
  const button = (await add.boundingBox())!;
  const plus = (await add.locator('svg').boundingBox())!;
  expect(Math.abs(button.width - button.height)).toBeLessThan(1);
  const centre = (box: { x: number; y: number; width: number; height: number }) => ({
    x: box.x + box.width / 2,
    y: box.y + box.height / 2,
  });
  const b = centre(button);
  const p = centre(plus);
  expect(Math.abs(b.x - p.x)).toBeLessThan(1);
  expect(Math.abs(b.y - p.y)).toBeLessThan(1);
  await page.screenshot({
    path: 'test-results/visual/add-link-button.png',
    clip: {
      x: button.x - 70,
      y: button.y - 6,
      width: button.width + 80,
      height: button.height + 12,
    },
  });
  expect(errors).toEqual([]);
});
