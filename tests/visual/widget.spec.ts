import { expect, test } from '@playwright/test';
import type { Widget } from '../../src/lib/bindings/Widget';
import { category, config, modules as mods, task, widget } from './fixtures/configs';
import {
  WIDGET_SIZES,
  expectControlsInsideViewport,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  followExpansion,
  openWithFixture,
} from './helpers';

const cases = [
  { name: 'short-name', widget: widget() },
  {
    name: 'long-name',
    widget: widget({ name: 'Un nom de projet beaucoup trop long pour tenir dans l’en-tête' }),
  },
];

for (const size of WIDGET_SIZES) {
  for (const c of cases) {
    test(`widget ${c.name} at ${size.name} size`, async ({ page }) => {
      await page.setViewportSize({ width: size.width, height: size.height });
      const w = { ...c.widget, size: size.size };
      const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
        window: `widget-${w.id}`,
        config: config([w]),
      });
      await expect(page.getByRole('heading', { level: 1 })).toHaveText(c.widget.name);
      await expectNoHorizontalOverflow(page);
      await expectTruncatedTextHasTitle(page);
      await page.screenshot({ path: `test-results/visual/widget-${c.name}-${size.name}.png` });
      expect(errors).toEqual([]);
    });
  }
}

test('a locked widget shows its padlock and no edit toolbar', async ({ page }) => {
  const w = widget();
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await expect(page.getByRole('button', { name: `Déverrouiller ${w.name}` })).toBeVisible();
  await expect(page.locator('[data-handle]')).toHaveCount(0);
});

test('hovering the padlock reveals the pen', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  const pen = page.getByRole('button', { name: `Modifier ${w.name}` });
  await expect(pen).toHaveCSS('opacity', '0');
  await page.getByRole('button', { name: `Déverrouiller ${w.name}` }).hover();
  await expect(pen).toHaveCSS('opacity', '1');
  await page.screenshot({ path: 'test-results/visual/widget-padlock-hover.png' });
});

for (const size of WIDGET_SIZES) {
  test(`edit mode at ${size.name} size`, async ({ page }) => {
    await page.setViewportSize({ width: size.width, height: size.height });
    const w = widget({ size: size.size });
    const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      config: config([w]),
      editing: true,
    });
    await expect(page.getByRole('button', { name: `Verrouiller ${w.name}` })).toBeVisible();
    // Unlocked widgets are expanded: the window grows to show everything, if needed.
    const height = await followExpansion(page, size.width);
    expect(height).toBeGreaterThanOrEqual(size.height);
    // Resized by its edges and corners: no size switch anymore.
    await expect(page.locator('[data-handle]')).toHaveCount(8);
    await expect(page.getByRole('radio')).toHaveCount(0);
    await expectNoHorizontalOverflow(page);
    await expectControlsInsideViewport(page);
    await page.screenshot({ path: `test-results/visual/widget-edit-${size.name}.png` });
    expect(errors).toEqual([]);
  });
}

test('pressing a corner of an unlocked widget starts resizing by its two edges', async ({
  page,
}) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
    editing: true,
  });
  const corner = page.locator('[data-handle="bottom-right"]');
  await expect(corner).toHaveCSS('cursor', 'nwse-resize');
  const box = (await corner.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_RESIZE__ ?? null))
    .toEqual({ left: false, right: true, top: false, bottom: true });
  await page.mouse.up();
});

test('removing a widget asks for confirmation', async ({ page }) => {
  const w = widget();
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
    editing: true,
  });
  await page.getByRole('button', { name: `Retirer ${w.name}` }).click();
  await expect(page.getByRole('group', { name: 'Retirer ce widget ?' })).toBeVisible();
});

test('a widget in the light theme', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w], { theme: 'light' }),
  });
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await page.screenshot({ path: 'test-results/visual/widget-light-default.png' });
  expect(errors).toEqual([]);
});

test.describe('modules in edit mode', () => {
  const open = async (
    page: import('@playwright/test').Page,
    modules: Widget['modules'] = mods('actions', 'todos', 'milestones'),
  ) => {
    await page.setViewportSize({ width: 768, height: 336 });
    const w = widget({ size: { cols: 8, rows: 4 }, modules });
    await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      config: config([w]),
      editing: true,
    });
    return w;
  };
  const savedModules = (page: import('@playwright/test').Page) =>
    page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.modules.map((m) => m.kind));

  test('a module can be removed', async ({ page }) => {
    await open(page);
    await page.getByRole('button', { name: 'Retirer le module Actions' }).click();
    await expect.poll(() => savedModules(page)).toEqual(['todos', 'milestones']);
  });

  test('a missing module can be added', async ({ page }) => {
    await open(page, mods('todos', 'milestones'));
    await page.getByRole('button', { name: '+ Module' }).click();
    await page.getByRole('menuitem', { name: 'Actions' }).click();
    await expect.poll(() => savedModules(page)).toEqual(['todos', 'milestones', 'actions']);
  });

  test('a module is resized in steps by its corner, within its limits', async ({ page }) => {
    await open(page);
    const actions = page.locator('[data-module="actions"]');
    const before = (await actions.boundingBox())!;
    const corner = actions.locator('.resize');
    const box = (await corner.boundingBox())!;
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    // About one column wider and one half cell higher.
    await page.mouse.move(box.x + 100, box.y + 46, { steps: 6 });
    await page.mouse.up();
    const sizes = () =>
      page.evaluate(() =>
        window.__DESKBOARD_SAVED__?.widgets[0]?.modules.map((m) => [m.kind, m.w, m.h]),
      );
    await expect.poll(sizes).toContainEqual(['actions', 3, 3]);
    await expect
      .poll(async () => (await actions.boundingBox())!.width)
      .toBeGreaterThan(before.width);
    await page.screenshot({ path: 'test-results/visual/widget-module-resized.png' });

    // Milestones never go below two cells wide.
    const milestones = page.locator('[data-module="milestones"] .resize');
    const m = (await milestones.boundingBox())!;
    await page.mouse.move(m.x + m.width / 2, m.y + m.height / 2);
    await page.mouse.down();
    await page.mouse.move(m.x - 300, m.y, { steps: 6 });
    await page.mouse.up();
    await expect.poll(sizes).toContainEqual(['milestones', 2, 2]);
  });

  test('a widget with every module only offers another tasks category', async ({ page }) => {
    await open(page, mods('overall', 'actions', 'todos', 'milestones'));
    await page.getByRole('button', { name: '+ Module' }).click();
    const menu = page.getByRole('menu', { name: 'Ajouter un module' });
    await expect(menu.getByRole('menuitem')).toHaveText(['Tâches']);
  });

  test('a module can be moved by its grip', async ({ page }) => {
    await open(page);
    await page.screenshot({ path: 'test-results/visual/widget-modules-edit.png' });
    const grip = page.getByRole('button', { name: 'Déplacer le module Actions' });
    const target = page.locator('[data-module="todos"]');
    const from = (await grip.boundingBox())!;
    const to = (await target.boundingBox())!;
    await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
    await page.mouse.down();
    await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 5 });
    await page.mouse.up();
    await expect.poll(() => savedModules(page)).toEqual(['todos', 'actions', 'milestones']);
  });
});

/** A medium widget with more modules than its folded slot shows. */
function tallWidget() {
  return widget({
    size: { cols: 4, rows: 2 },
    modules: [
      ...mods('overall', 'actions'),
      category('Projet', [task('Grille'), task('Mode édition'), task('Galerie')]),
      ...mods('milestones'),
    ],
    progress: {
      ...widget().progress,
      source: 'manual',
      manualSegments: [
        { id: 's1', name: 'V1', done: 12, total: 20, color: '#4cb782' },
        { id: 's2', name: 'V2', done: 3, total: 10, color: '#f2c94c' },
      ],
    },
  });
}

test('hovering a medium widget unfolds its other modules, leaving folds it', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = tallWidget();
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  // Below the fold: drawn faded, out of reach.
  await expect(
    page.locator('.cell[inert]', { has: page.getByRole('heading', { name: 'Progressions' }) }),
  ).toHaveCount(1);
  await page.mouse.move(120, 80);
  await page.mouse.move(140, 90);
  const height = await followExpansion(page, 384);
  expect(height).toBeGreaterThan(168);
  await expect(page.getByRole('heading', { name: 'Progressions' })).toBeVisible();
  await expectControlsInsideViewport(page);
  await page.screenshot({ path: 'test-results/visual/widget-expanded-medium.png' });
  await page.evaluate(() =>
    document.documentElement.dispatchEvent(new PointerEvent('pointerleave')),
  );
  await expect.poll(() => page.evaluate(() => window.__DESKBOARD_EXPANDED__)).toBeNull();
});

test('the widget unfolds as soon as the pointer enters it', async ({ page }) => {
  await page.clock.install();
  await page.setViewportSize({ width: 384, height: 168 });
  const w = tallWidget();
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  // Page timers frozen: an enter delay (setTimeout) would never run out.
  await page.clock.pauseAt(new Date(Date.now() + 60_000));
  await page.mouse.move(120, 80);
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_EXPANDED__ ?? null))
    .not.toBeNull();
});

test('the project dot opens an icon and colour menu that fits in the widget', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w], { palette: ['#4ea7fc', '#4cb782', '#f2c94c', '#eb5757'] }),
  });
  await page.getByRole('button', { name: `Icône et couleur de ${w.name}` }).click();
  const menu = page.getByRole('listbox', { name: 'Icône' });
  await expect(menu).toBeVisible();
  // The folded widget is too short for the menu: it unfolds until the menu fits.
  const box = (await page.locator('.project-picker').boundingBox())!;
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_EXPANDED__ ?? 0))
    .toBeGreaterThanOrEqual(box.y + box.height);
  const height = await followExpansion(page, 384);
  expect(height).toBeGreaterThan(168);
  await page.screenshot({ path: 'test-results/visual/widget-icon-picker.png' });

  await page.getByRole('radio', { name: '#eb5757' }).click();
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.accent))
    .toBe('#eb5757');
  await page.getByRole('searchbox', { name: 'Rechercher une icône' }).fill('star');
  await page.getByRole('option', { name: 'star' }).click();
  await expect(menu).toBeHidden();
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.icon))
    .toBe('star');
  expect(errors).toEqual([]);
});

test('the opacity slider shows its value while it moves', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget({ window: { ...widget().window, opacity: 0.2 } });
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await page.getByRole('button', { name: `Icône et couleur de ${w.name}` }).click();
  await followExpansion(page, 384);
  const slider = page.getByRole('slider', { name: 'Opacité au repos' });
  const value = page.locator('.opacity output');
  await expect(value).toHaveText('20 %');
  // Dragging fires `input` without `change`: the value follows before anything is saved.
  await slider.evaluate((el: HTMLInputElement) => {
    el.value = '57';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await expect(value).toHaveText('57 %');
  expect(
    await page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.window.opacity),
  ).not.toBe(0.57);
  await slider.evaluate((el: HTMLInputElement) =>
    el.dispatchEvent(new Event('change', { bubbles: true })),
  );
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.window.opacity))
    .toBe(0.57);
  await expect(value).toHaveText('57 %');
  await page
    .locator('.project-picker')
    .screenshot({ path: 'test-results/visual/widget-opacity-slider.png' });
  expect(errors).toEqual([]);
});

test('a click outside the window closes the open menu and lets the widget fold', async ({
  page,
}) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  const trigger = page.getByRole('button', { name: `Icône et couleur de ${w.name}` });
  await trigger.click();
  const menu = page.getByRole('listbox', { name: 'Icône' });
  await expect(menu).toBeVisible();
  // A click on the desktop or another window only takes the focus away from this one.
  await page.evaluate(() => window.dispatchEvent(new Event('blur')));
  await expect(menu).toBeHidden();
  await expect(trigger).not.toBeFocused();
  // The pointer has left for the desktop: the widget folds back.
  await page.evaluate(() =>
    document.documentElement.dispatchEvent(new PointerEvent('pointerleave')),
  );
  await expect.poll(() => page.evaluate(() => window.__DESKBOARD_EXPANDED__ ?? null)).toBeNull();
  expect(errors).toEqual([]);
});

test('clicking the title renames the widget, with inline markdown', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await page.getByRole('button', { name: `Renommer ${w.name}` }).click();
  const field = page.getByRole('textbox', { name: 'Nom du widget' });
  await expect(field).toBeFocused();
  await field.fill('**Deck** *v2*');
  await field.press('Enter');
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.name))
    .toBe('**Deck** *v2*');
  const title = page.getByRole('heading', { level: 1 });
  await expect(title.locator('strong')).toHaveText('Deck');
  await expect(title.locator('em')).toHaveText('v2');
  await page.screenshot({ path: 'test-results/visual/widget-markdown-title.png' });

  // Escape cancels.
  await page.getByRole('button', { name: 'Renommer Deck v2' }).click();
  await page.getByRole('textbox', { name: 'Nom du widget' }).fill('Autre');
  await page.keyboard.press('Escape');
  await expect(title.locator('strong')).toHaveText('Deck');
  expect(errors).toEqual([]);
});

test('a custom colour is picked in the menu, not in a Windows dialog', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
  });
  await page.getByRole('button', { name: `Icône et couleur de ${w.name}` }).click();
  await page.getByRole('button', { name: 'Autre couleur' }).click();
  await expect(page.getByRole('slider', { name: 'Saturation et luminosité' })).toBeVisible();
  await expect(page.locator('input[type="color"]')).toHaveCount(0);
  const hex = page.getByRole('textbox', { name: 'Code de la couleur' });
  await hex.fill('7C5CFF');
  await hex.press('Enter');
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.accent))
    .toBe('#7c5cff');
  await page.screenshot({ path: 'test-results/visual/colour-picker.png' });
  // The keyboard moves the square's handle and saves at each step.
  await page.getByRole('slider', { name: 'Saturation et luminosité' }).press('ArrowDown');
  await expect
    .poll(() => page.evaluate(() => window.__DESKBOARD_SAVED__?.widgets[0]?.accent))
    .not.toBe('#7c5cff');
  expect(errors).toEqual([]);
});

test('liquid glass: the wallpaper behind the widget is bent near its edges', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w], { vibrancy: true, glass: 'wallpaper' }),
  });
  const backdrop = page.locator('.glass-backdrop');
  await expect(backdrop).toBeVisible();
  await expect(page.locator('main.window.liquid')).toHaveCount(1);
  // The wallpaper sits where the window is on its screen (window at 200, 120).
  await expect(backdrop.locator('.wallpaper')).toHaveCSS('left', '-200px');
  await expect(backdrop.locator('.wallpaper')).toHaveCSS('top', '-120px');
  await expect(page.locator('feDisplacementMap')).toHaveCount(1);
  await page.waitForTimeout(200); // the lens map is drawn once the size settles
  await page.screenshot({ path: 'test-results/visual/liquid-glass.png' });
  expect(errors).toEqual([]);
});

test('the blurred and clear glasses let Windows show what is behind', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const w = widget();
  for (const glass of ['blur', 'clear'] as const) {
    await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      config: config([w], { vibrancy: true, glass }),
    });
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    // No wallpaper copy: the window stays see-through, Windows composes what is behind.
    await expect(page.locator('.glass-backdrop')).toHaveCount(0);
    await page.screenshot({ path: `test-results/visual/glass-${glass}.png` });
  }
});
