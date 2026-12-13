import { expect, test } from '@playwright/test';
import type {} from '../../src/lib/ipc/visual-mocks';
import { category, config, modules, task, widget } from './fixtures/configs';
import {
  EDITOR_WIDTH,
  expectControlsInsideViewport,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  followExpansion,
  openWithFixture,
} from './helpers';

const toGithub = { service: 'github', linearProjectId: '', githubRepo: 'o/r' } as const;
const backend = category(
  'Backend',
  [
    task('Migration du cache', {
      ticket: { key: 'ENG-128', url: 'https://linear.app/x/issue/ENG-128' },
    }),
    task('Une tâche au titre beaucoup trop long pour tenir sur une seule ligne', {
      ticket: { key: '#1204', url: 'https://github.com/o/r/issues/1204' },
    }),
    task('Sans ticket'),
  ],
  { icon: 'sparkles', color: '#ff6b6b', tickets: toGithub },
);

for (const theme of ['dark', 'light'] as const) {
  for (const { name, size, width, height } of [
    { name: 'small', size: { cols: 2, rows: 2 }, width: 192, height: 168 },
    { name: 'medium', size: { cols: 4, rows: 2 }, width: 384, height: 168 },
  ] as const) {
    test(`ticket keys on tasks in a ${name} widget, ${theme}`, async ({ page }) => {
      await page.setViewportSize({ width, height });
      const w = widget({ size, modules: [backend] });
      const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
        window: `widget-${w.id}`,
        config: config([w], { theme }),
      });
      await expect(page.getByRole('button', { name: 'ENG-128' })).toBeVisible();
      await expectNoHorizontalOverflow(page);
      await expectTruncatedTextHasTitle(page);
      await expectControlsInsideViewport(page, { vertical: false });
      await page.screenshot({ path: `test-results/visual/tickets-${name}-${theme}.png` });
      expect(errors).toEqual([]);
    });
  }
}

test('a new task in a category sent to GitHub gets its ticket key', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 336 });
  const w = widget({
    size: { cols: 4, rows: 4 },
    modules: [category('Bugs', [], { tickets: toGithub })],
  });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await page.getByRole('button', { name: 'Ajouter une tâche' }).click();
  await page.getByRole('textbox', { name: 'Titre de la tâche' }).fill('Le widget clignote');
  // The card says where the ticket goes, on by default.
  await expect(page.getByRole('switch', { name: 'Créer un ticket GitHub' })).toHaveAttribute(
    'aria-checked',
    'true',
  );
  await page.screenshot({ path: 'test-results/visual/tickets-composer.png' });
  await page.getByRole('button', { name: 'Ajouter', exact: true }).click();
  await expect(page.getByRole('button', { name: '#12' })).toBeVisible();
  await page.screenshot({ path: 'test-results/visual/tickets-created.png' });
  expect(errors).toEqual([]);
});

for (const theme of ['dark', 'light'] as const) {
  test(`the gear of a category chooses where its tickets go, ${theme}`, async ({ page }) => {
    await page.setViewportSize({ width: 384, height: 168 });
    const w = widget({ modules: [...modules('overall'), category('Bugs', [])] });
    const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      config: config([w], { theme }),
      editing: true,
    });
    await followExpansion(page, 384);
    await page
      .getByRole('button', { name: /^Réglages du module/ })
      .last()
      .click();
    const settings = page.getByRole('region', { name: 'Réglages de Bugs' });
    await expect(settings).toBeVisible();
    await followExpansion(page, EDITOR_WIDTH);
    const toggle = settings.getByRole('switch', {
      name: 'Créer un ticket pour chaque nouvelle tâche',
    });
    await expect(toggle).toHaveAttribute('aria-checked', 'false');
    await expect(settings.getByRole('radio', { name: 'GitHub' })).toHaveCount(0);
    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-checked', 'true');
    await settings.getByRole('radio', { name: 'GitHub' }).click();
    const repo = settings.getByRole('textbox', { name: 'Dépôt' });
    await repo.fill('CaporalChefHina/deskboard');
    await repo.press('Tab');
    await expect
      .poll(() => page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.modules[1]?.tickets))
      .toEqual({ service: 'github', linearProjectId: '', githubRepo: 'CaporalChefHina/deskboard' });
    await expect(settings.getByText(/jeton GitHub dans les Paramètres/)).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectControlsInsideViewport(page);
    await page.screenshot({ path: `test-results/visual/tickets-settings-${theme}.png` });

    // Off: no ticket, the repository is kept. Back on: GitHub and its repository again.
    const saved = () =>
      page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.modules[1]?.tickets);
    await toggle.click();
    await expect
      .poll(saved)
      .toMatchObject({ service: 'none', githubRepo: 'CaporalChefHina/deskboard' });
    await expect(settings.getByRole('radio', { name: 'GitHub' })).toHaveCount(0);
    await toggle.click();
    await expect.poll(saved).toMatchObject({ service: 'github' });
    expect(errors).toEqual([]);
  });
}
