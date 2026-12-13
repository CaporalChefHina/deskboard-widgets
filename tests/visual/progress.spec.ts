import { expect, test } from '@playwright/test';
import type { Widget } from '../../src/lib/bindings/Widget';
import { config, modules, widget } from './fixtures/configs';
import {
  WIDGET_SIZES,
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  EDITOR_WIDTH,
  followExpansion,
  openWithFixture,
} from './helpers';

const linearProgress = (display: 'global' | 'milestones'): Widget['progress'] => ({
  source: 'linear',
  display,
  linearProjectId: 'p1',
  includeNoMilestone: true,
  segmentWidth: 'byIssueCount',
  milestoneColors: {},
  manualSegments: [],
});

const linear = {
  entries: {
    p1: {
      fetchedAt: Date.now() - 4 * 60_000,
      progress: {
        milestones: [
          { id: 'm1', name: 'V1 — fondations', done: 12, total: 20 },
          { id: 'm2', name: 'V2', done: 3, total: 10 },
          { id: 'm3', name: 'Lancement public', done: 0, total: 6 },
          { id: null, name: '', done: 2, total: 4 },
        ],
        done: 17,
        total: 40,
      },
    },
  },
  errors: {},
};

for (const size of WIDGET_SIZES) {
  test(`progress at ${size.name} size`, async ({ page }) => {
    await page.setViewportSize({ width: size.width, height: size.height });
    const w = widget({
      size: size.size,
      progress: linearProgress('milestones'),
      modules: modules('overall', 'milestones', 'todos', 'actions'),
    });
    const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      config: config([w]),
      linear,
    });
    await expect(page.getByText('42 %')).toBeVisible();
    await expect(page.locator('.milestones li')).toHaveCount(4);
    await expect(page.locator('.milestones li').first()).toHaveAttribute(
      'title',
      'V1 — fondations — 12/20 (60 %)',
    );
    await expect(page.getByRole('button', { name: 'Rafraîchir' })).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectTruncatedTextHasTitle(page);
    await page.screenshot({ path: `test-results/visual/progress-${size.name}.png` });
    expect(errors).toEqual([]);
  });
}

test('a Linear error is shown discreetly next to the refresh button', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 336 });
  const w = widget({ size: { cols: 4, rows: 4 }, progress: linearProgress('global') });
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
    linear: {
      entries: linear.entries,
      errors: { p1: { code: 'linearUnreachable', detail: 'timeout' } },
    },
  });
  await expect(page.getByText('Linear est injoignable (hors ligne ?).')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Rafraîchir' })).toBeVisible();
  await expect(page.locator('.overall').getByRole('progressbar')).toBeVisible();
});

test('hiding the issues without milestone drops their segment', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 336 });
  const w = widget({
    size: { cols: 4, rows: 4 },
    progress: { ...linearProgress('milestones'), includeNoMilestone: false },
  });
  await openWithFixture(page, `/widget.html?id=${w.id}`, {
    window: `widget-${w.id}`,
    config: config([w]),
    linear,
  });
  await expect(page.locator('.milestones li')).toHaveCount(3);
  await expect(page.getByText('Sans palier')).toHaveCount(0);
});

for (const source of ['linear', 'manual'] as const) {
  test(`progress tab of the configuration, ${source}`, async ({ page }) => {
    await page.setViewportSize({ width: 384, height: 168 });
    const w = widget({
      progress: {
        ...linearProgress('milestones'),
        source,
        manualSegments: [
          { id: 's1', name: 'Prototype', done: 4, total: 10, color: '#4cb782' },
          { id: 's2', name: 'Version publique', done: 0, total: 8, color: '#f2c94c' },
        ],
      },
    });
    const errors = await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      editor: 'progress',
      config: config([w]),
      linear,
    });
    await followExpansion(page, EDITOR_WIDTH);
    await expect(
      page.getByRole('radio', { name: source === 'linear' ? 'Projet Linear' : 'Saisie manuelle' }),
    ).toHaveAttribute('aria-checked', 'true');
    await expectNoHorizontalOverflow(page);
    await page.screenshot({
      path: `test-results/visual/config-progress-${source}.png`,
      fullPage: true,
    });
    expect(errors).toEqual([]);
  });
}

test('the overall progress turns green as the project nears the end', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 168 });
  const colourAt = async (done: number) => {
    const w = widget({
      accent: '#4ea7fc',
      progress: {
        ...widget().progress,
        source: 'manual',
        manualSegments: [{ id: 's', name: 'V1', done, total: 100, color: '#4ea7fc' }],
      },
    });
    await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      config: config([w]),
    });
    const percent = page.locator('.overall .percent');
    await expect(percent).toHaveText(`${done} %`);
    return percent.evaluate((e) => getComputedStyle(e).color);
  };
  // color-mix() gives oklch(lightness chroma hue): compare the hues.
  const hue = (colour: string) => Number(/oklch\([\d.]+ [\d.]+ ([\d.]+)/.exec(colour)?.[1]);
  const start = hue(await colourAt(5));
  const end = hue(await colourAt(100));
  expect(start).toBeGreaterThan(220); // still the blue accent
  expect(end).toBeGreaterThan(140); // the success green
  expect(end).toBeLessThan(170);
  await page.screenshot({ path: 'test-results/visual/progress-overall-done.png' });
});

test('the milestones module is as tall as its bars', async ({ page }) => {
  await page.setViewportSize({ width: 384, height: 336 });
  const heightWith = async (count: number) => {
    const w = widget({
      size: { cols: 4, rows: 4 },
      modules: modules('milestones', 'actions'),
      progress: {
        ...widget().progress,
        source: 'manual',
        manualSegments: Array.from({ length: count }, (_, i) => ({
          id: `s${i}`,
          name: `Palier ${i + 1}`,
          done: i,
          total: 10,
          color: '#4cb782',
        })),
      },
    });
    await openWithFixture(page, `/widget.html?id=${w.id}`, {
      window: `widget-${w.id}`,
      config: config([w]),
    });
    const panel = page.locator('[data-module="milestones"]');
    await expect(panel.getByText(`Palier ${count}`)).toBeVisible();
    // Everything fits: no fade at the bottom of the module.
    await expect(panel.locator('.content.more')).toHaveCount(0);
    await page.screenshot({ path: `test-results/visual/milestones-${count}.png` });
    return (await panel.boundingBox())!.height;
  };
  const two = await heightWith(2);
  const five = await heightWith(5);
  expect(five).toBeGreaterThan(two + 40);
});
