import { expect, type Page } from '@playwright/test';
import type { VisualFixture } from '../../src/lib/ipc/visual-mocks';

/** Widget sizes with the user's desktop cell (96 × 84 px, small icons at 100 %). */
export const WIDGET_SIZES = [
  { name: 'small', size: { cols: 2, rows: 2 }, width: 192, height: 168 },
  { name: 'medium', size: { cols: 4, rows: 2 }, width: 384, height: 168 },
  { name: 'large', size: { cols: 4, rows: 4 }, width: 384, height: 336 },
  { name: 'extraLarge', size: { cols: 8, rows: 4 }, width: 768, height: 336 },
] as const;

/** Opens a page with mocked IPC and collects JS errors. */
export async function openWithFixture(page: Page, path: string, fixture: VisualFixture) {
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text());
  });
  await page.addInitScript((f) => {
    window.__DESKBOARD_VISUAL__ = f;
  }, fixture);
  await page.goto(path);
  return errors;
}

/** Fails if any element overflows horizontally, except elements marked data-scroll or truncated with an ellipsis. */
export async function expectNoHorizontalOverflow(page: Page) {
  const offenders = await page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>('body, body *')]
      .filter((el) => !el.closest('[data-scroll]'))
      // Intended truncation is checked by expectTruncatedTextHasTitle.
      .filter((el) => getComputedStyle(el).textOverflow !== 'ellipsis')
      // Fields scroll their own text, and screen-reader-only text is 1 px wide on purpose.
      .filter((el) => !['INPUT', 'TEXTAREA', 'SELECT'].includes(el.tagName) && el.clientWidth > 1)
      .filter(
        (el) => el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el).overflowX !== 'visible',
      )
      .map((el) => `${el.tagName.toLowerCase()}.${el.className}`),
  );
  expect(offenders, 'elements overflowing horizontally').toEqual([]);
  const pageOverflow = await page.evaluate(
    () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
  );
  expect(pageOverflow, 'page scrolls horizontally').toBe(false);
}

/** Every truncated text must expose its full value in a title attribute. */
export async function expectTruncatedTextHasTitle(page: Page) {
  const offenders = await page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>('body *')]
      .filter((el) => getComputedStyle(el).textOverflow === 'ellipsis')
      // A tooltip on the element or on an ancestor (e.g. the button) is shown on hover.
      .filter((el) => el.scrollWidth > el.clientWidth && !el.closest('[title]'))
      .map((el) => el.textContent ?? ''),
  );
  expect(offenders, 'truncated text without a title').toEqual([]);
}

/**
 * Every button, link and field is fully inside the window (nothing clipped at the edges).
 * Pages that scroll vertically pass `{ vertical: false }`: controls below the fold are fine.
 */
export async function expectControlsInsideViewport(page: Page, { vertical = true } = {}) {
  const offenders = await page.evaluate((checkVertical) => {
    const { innerWidth: w, innerHeight: h } = window;
    return (
      [...document.querySelectorAll<HTMLElement>('button, a, input, select, textarea')]
        .filter((el) => el.offsetParent !== null)
        // Scrolling areas (module contents) may hide controls: they scroll into view.
        .filter((el) => !el.parentElement?.closest('[data-scroll]'))
        .filter((el) => {
          const r = el.getBoundingClientRect();
          const outX = r.left < 0 || r.right > w + 0.5;
          const outY = r.top < 0 || r.bottom > h + 0.5;
          return outX || (checkVertical && outY);
        })
        .map((el) => el.textContent?.trim() || el.getAttribute('aria-label') || el.tagName)
    );
  }, vertical);
  expect(offenders, 'controls clipped by the window edges').toEqual([]);
}

/**
 * Does what the Rust side does when a widget expands: resizes the window (here the
 * viewport) to the height it asked for. Returns that height.
 */
/** Width of a widget while its editor is open (`EDITOR_WIDTH` in `WidgetApp.svelte`). */
export const EDITOR_WIDTH = 440;

export async function followExpansion(page: Page, width: number): Promise<number> {
  let height = 0;
  await expect
    .poll(async () => {
      height = (await page.evaluate(() => window.__DESKBOARD_EXPANDED__)) ?? 0;
      return height;
    })
    .toBeGreaterThan(0);
  await page.setViewportSize({ width, height: Math.ceil(height) });
  return height;
}

/**
 * Every button, link and field of a module is fully inside that module's cell: a module
 * clips its content, so a control that sticks out is cut without overflowing the page.
 * Controls in a scrolling area (`data-scroll`) only have to fit horizontally.
 */
export async function expectControlsInsideModules(page: Page) {
  const offenders = await page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>('.cell')].flatMap((cell) => {
      const box = cell.getBoundingClientRect();
      return [...cell.querySelectorAll<HTMLElement>('button, a, input, select, textarea')]
        .filter((el) => el.offsetParent !== null)
        .filter((el) => {
          const r = el.getBoundingClientRect();
          if (r.width === 0 || r.height === 0) return false;
          const scrolls = el.parentElement?.closest('[data-scroll]') !== null;
          const outX = r.left < box.left - 0.5 || r.right > box.right + 0.5;
          const outY = r.top < box.top - 0.5 || r.bottom > box.bottom + 0.5;
          return outX || (!scrolls && outY);
        })
        .map((el) => el.textContent?.trim() || el.getAttribute('aria-label') || el.tagName);
    }),
  );
  expect(offenders, 'controls clipped by their module').toEqual([]);
}
