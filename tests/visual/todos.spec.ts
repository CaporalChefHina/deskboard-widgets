import { expect, test, type Page } from '@playwright/test';
import type {} from '../../src/lib/ipc/visual-mocks';
import { category, config, modules, task, widget } from './fixtures/configs';
import {
  expectControlsInsideViewport,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  openWithFixture,
} from './helpers';

const backend = category(
  'Backend',
  [
    task('Schéma v2', { done: true, doneAt: 5 }),
    task('Ancienne tâche finie', { done: true, doneAt: 1 }),
    task('Migration du cache', {
      description:
        '**Important** : voir https://linear.app\n\n<img src=x onerror="document.title=1">',
    }),
    task('Une tâche au titre beaucoup trop long pour tenir sur une seule ligne du module'),
  ],
  { icon: 'sparkles', color: '#ff6b6b' },
);
const bugs = category('Bugs', [task('Le widget clignote au démarrage')], { icon: 'alert-circle' });

const savedTasks = (page: Page, index = 1) =>
  page.evaluate((i) => window.__DESKBOARD_SAVED__?.widgets[0]?.modules[i]?.tasks, index);

for (const size of [
  { name: 'medium', size: { cols: 4, rows: 2 }, width: 384, height: 168 },
  { name: 'large', size: { cols: 4, rows: 4 }, width: 384, height: 336 },
  { name: 'extraLarge', size: { cols: 8, rows: 4 }, width: 768, height: 336 },
] as const) {
  for (const theme of ['dark', 'light'] as const) {
    test(`task categories in a ${size.name} widget, ${theme}`, async ({ page }) => {
      await page.setViewportSize({ width: size.width, height: size.height });
      const w = widget({ size: size.size, modules: [...modules('overall'), backend, bugs] });
      const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
        window: `widget-${w.id}`,
        config: config([w], { theme }),
      });
      await expect(page.getByRole('heading', { name: 'Backend' })).toBeVisible();
      // The latest checked task is on top; older checked ones are not shown.
      await expect(page.getByRole('checkbox', { name: 'Rouvrir Schéma v2' })).toBeChecked();
      await expect(page.getByText('Ancienne tâche finie')).toHaveCount(0);
      await expectNoHorizontalOverflow(page);
      await expectTruncatedTextHasTitle(page);
      await expectControlsInsideViewport(page, { vertical: false });
      await page.screenshot({ path: `test-results/visual/tasks-${size.name}-${theme}.png` });
      expect(errors).toEqual([]);
    });
  }
}

test('checking a task saves it as done, with when', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 336 });
  const w = widget({ size: { cols: 4, rows: 4 }, modules: [...modules('overall'), backend] });
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await page.getByRole('checkbox', { name: 'Terminer Migration du cache' }).click();
  await expect
    .poll(async () => (await savedTasks(page))?.find((t) => t.title === 'Migration du cache'))
    .toMatchObject({ done: true, doneAt: expect.any(Number) });
});

test('a task opens as a card: description rendered safely, edit and delete', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 336 });
  const w = widget({ size: { cols: 4, rows: 4 }, modules: [...modules('overall'), backend] });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await page.getByRole('button', { name: 'Migration du cache' }).click();
  const card = page.locator('.task-card');
  await expect(card.getByRole('heading', { name: 'Migration du cache' })).toBeVisible();
  await expect(card.locator('strong')).toHaveText('Important');
  await expect(card.getByRole('link', { name: 'https://linear.app' })).toBeVisible();
  await expect(card.locator('img')).toHaveCount(0); // raw HTML is not rendered
  expect(await page.title()).not.toBe('1');
  await page.screenshot({ path: 'test-results/visual/task-card.png' });

  await card.getByRole('button', { name: 'Modifier' }).click();
  await card.getByRole('textbox', { name: 'Titre de la tâche' }).fill('Migration faite');
  await card.getByRole('button', { name: 'Enregistrer' }).click();
  await expect
    .poll(async () => (await savedTasks(page))?.map((t) => t.title))
    .toContain('Migration faite');

  // Saved, the card stays open on the task, as on Trello.
  await expect(card.getByRole('heading', { name: 'Migration faite' })).toBeVisible();
  await card.getByRole('button', { name: 'Supprimer' }).click();
  await expect(card).toHaveCount(0);
  await expect
    .poll(async () => (await savedTasks(page))?.map((t) => t.title))
    .not.toContain('Migration faite');
  expect(errors).toEqual([]);
});

test('a task is added with a title and a description, images pasted in', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget({ modules: [...modules('overall'), category('Idées', [])] });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await page.getByRole('button', { name: 'Ajouter une tâche' }).click();
  const title = page.getByRole('textbox', { name: 'Titre de la tâche' });
  await expect(title).toBeFocused();
  await title.fill('Maquette');
  const description = page.getByRole('textbox', { name: 'Description de la tâche' });
  await description.fill('Voir la capture :');
  // Paste a 1 px PNG: it is saved (mocked) and inserted as an image.
  await description.evaluate((field) => {
    const png = Uint8Array.from(
      atob(
        'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=',
      ),
      (c) => c.charCodeAt(0),
    );
    const data = new DataTransfer();
    data.items.add(new File([png], 'capture.png', { type: 'image/png' }));
    field.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true }));
  });
  await expect(description).toHaveValue(/!\[\]\(deskboard-image:0b7e4c1a-[^)]+\.png\)/);
  await page.screenshot({ path: 'test-results/visual/task-composer.png' });
  // Switching to another window (to copy something) keeps the task being written.
  await page.evaluate(() => window.dispatchEvent(new Event('blur')));
  await expect(title).toHaveValue('Maquette');
  await page.getByRole('button', { name: 'Ajouter', exact: true }).click();
  await expect
    .poll(async () => (await savedTasks(page))?.[0])
    .toMatchObject({ title: 'Maquette', done: false });
  expect(errors).toEqual([]);
});

test('a category is renamed and given an icon in edit mode', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget({ modules: [...modules('overall'), category('Idées', [])] });
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
    editing: true,
  });
  await page.getByRole('button', { name: 'Renommer la catégorie Idées' }).click();
  const field = page.getByRole('textbox', { name: 'Nom de la catégorie' });
  await field.fill('Design');
  await field.press('Enter');
  const saved = () => page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.modules[1]);
  await expect.poll(saved).toMatchObject({ title: 'Design' });
  await page.getByRole('button', { name: 'Icône et couleur de Design' }).click();
  await page.getByRole('option', { name: 'palette' }).click();
  await expect.poll(saved).toMatchObject({ icon: 'palette' });
});

test('a checked task moves to the top and the one checked before leaves', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 336 });
  const w = widget({ size: { cols: 4, rows: 4 }, modules: [...modules('overall'), backend] });
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  const titles = page.locator('[data-module="cat-Backend"] .task .text');
  await expect(titles.first()).toHaveText('Schéma v2');
  await page.getByRole('checkbox', { name: 'Terminer Migration du cache' }).click();
  await expect(titles.first()).toHaveText('Migration du cache');
  await expect(page.getByText('Schéma v2')).toHaveCount(0);
});

test('with motion on, the title is struck through before the task is saved', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.setViewportSize({ width: 384, height: 336 });
  const w = widget({ size: { cols: 4, rows: 4 }, modules: [...modules('overall'), backend] });
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await page.getByRole('checkbox', { name: 'Terminer Migration du cache' }).click();
  const row = page.locator('.task.striking');
  await expect(row).toHaveText(/Migration du cache/);
  await page.screenshot({ path: 'test-results/visual/task-striking.png' });
  // Saved once the strike is drawn, then on top.
  await expect(row).toHaveCount(0);
  await expect(page.locator('[data-module="cat-Backend"] .task .text').first()).toHaveText(
    'Migration du cache',
  );
});
