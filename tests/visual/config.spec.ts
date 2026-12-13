import { expect, test } from '@playwright/test';
import { config, widget } from './fixtures/configs';
import {
  EDITOR_WIDTH,
  expectControlsInsideViewport,
  followExpansion,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  openWithFixture,
} from './helpers';

const SIZES = [
  { size: { cols: 2, rows: 2 }, width: 192, height: 168 },
  { size: { cols: 4, rows: 2 }, width: 384, height: 168 },
  { size: { cols: 4, rows: 4 }, width: 384, height: 336 },
] as const;

const SETTINGS = [
  { kind: 'progress', name: 'Réglages de la progression' },
  { kind: 'actions', name: 'Réglages des actions' },
] as const;

for (const { size, width, height } of SIZES) {
  for (const theme of ['dark', 'light'] as const) {
    for (const settings of SETTINGS) {
      test(`${settings.kind} settings inside a ${size.cols}×${size.rows} widget, ${theme} theme`, async ({
        page,
      }) => {
        await page.setViewportSize({ width, height });
        const w = widget({ size, name: 'Un projet au nom assez long pour être tronqué ici' });
        const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
          window: `widget-${w.id}`,
          config: config([w], { theme }),
          editor: settings.kind,
          editing: true,
        });
        await followExpansion(page, Math.max(width, EDITOR_WIDTH));
        await expect(page.getByRole('region', { name: settings.name })).toBeVisible();
        await expectNoHorizontalOverflow(page);
        await expectTruncatedTextHasTitle(page);
        await expectControlsInsideViewport(page);
        await page.screenshot({
          path: `test-results/visual/settings-${settings.kind}-${size.cols}x${size.rows}-${theme}.png`,
        });
        expect(errors).toEqual([]);
      });
    }
  }
}

test('the pen enters edit mode, like the padlock', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  // The pen slides out of the padlock under the pointer.
  await page.getByRole('button', { name: `Déverrouiller ${w.name}` }).hover();
  await page.getByRole('button', { name: `Modifier ${w.name}` }).click();
  await expect(page.getByRole('button', { name: `Verrouiller ${w.name}` })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Ajouter un lien' })).toBeVisible();
});

test('a module gear opens its settings in the widget, Terminé closes them', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
    editing: true,
  });
  await followExpansion(page, 384);
  await page.getByRole('button', { name: 'Réglages du module Actions' }).click();
  const settings = page.getByRole('region', { name: 'Réglages des actions' });
  await expect(settings).toBeVisible();
  await page.getByRole('button', { name: 'Terminé' }).click();
  await expect(settings).toHaveCount(0);
});

test('links are added with + and removed by clicking them in edit mode', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget({
    links: [{ id: 'l1', url: 'https://github.com/x/y', label: null, iconOverride: null }],
  });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
    editing: true,
  });
  await page.getByRole('button', { name: 'Ajouter un lien' }).click();
  const url = page.getByRole('textbox', { name: 'Adresse du lien' });
  await expect(url).toBeFocused();
  await url.fill('javascript:alert(1)');
  await expect(page.getByRole('button', { name: 'Ajouter le lien' })).toBeDisabled();
  await url.fill('linear.app/team');
  await page.getByRole('textbox', { name: 'Nom du lien' }).fill('Linear');
  await page.screenshot({ path: 'test-results/visual/links-add.png' });
  await url.press('Enter');
  const saved = () =>
    page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.links.map((l) => l.url));
  await expect.poll(saved).toEqual(['https://github.com/x/y', 'https://linear.app/team']);

  const github = page.getByRole('button', { name: /^Retirer le lien/ }).first();
  await github.hover();
  await expect(github).toHaveCSS('background-color', /rgb/);
  await page.screenshot({ path: 'test-results/visual/links-remove-hover.png' });
  await github.click();
  await expect.poll(saved).toEqual(['https://linear.app/team']);
  expect(errors).toEqual([]);
});
