import { expect, test } from '@playwright/test';
import { config, widget } from './fixtures/configs';
import {
  expectNoHorizontalOverflow,
  expectTruncatedTextHasTitle,
  openWithFixture,
} from './helpers';

const SIZES = [
  { name: 'default', width: 800, height: 560 },
  { name: 'minimum', width: 600, height: 420 },
];

const widgets = [
  widget({ id: 'a', name: 'Deskboard', accent: '#4cb782' }),
  widget({
    id: 'b',
    name: 'Un projet au nom vraiment très long qui ne tient pas',
    accent: '#eb5757',
  }),
];

const TABS = ['Général', 'Widgets', 'Linear', 'Tickets', 'Claude'];

for (const size of SIZES) {
  for (const theme of ['dark', 'light'] as const) {
    test(`every settings section at ${size.name} size, ${theme} theme`, async ({ page }) => {
      await page.setViewportSize({ width: size.width, height: size.height });
      const errors = await openWithFixture(page, '/settings.html', {
        window: 'settings',
        config: config(widgets, { theme }),
      });
      await expect(page.getByRole('heading', { level: 1 })).toHaveText('Paramètres');
      for (const [index, name] of TABS.entries()) {
        await page.getByRole('tab', { name }).click();
        await expect(page.getByRole('heading', { level: 2 })).toHaveText(name);
        await expectNoHorizontalOverflow(page);
        await expectTruncatedTextHasTitle(page);
        // At the default size, a section fits without scrolling.
        if (size.name === 'default') {
          const scrolls = await page
            .locator('.panel')
            .evaluate((el) => el.scrollHeight > el.clientHeight + 1);
          expect(scrolls, `${name} scrolls`).toBe(false);
        }
        await page.screenshot({
          path: `test-results/visual/settings-${size.name}-${theme}-${index + 1}.png`,
        });
      }
      expect(errors).toEqual([]);
    });
  }
}

test('settings in English', async ({ page }) => {
  await openWithFixture(page, '/settings.html', {
    window: 'settings',
    config: config([], { language: 'en' }),
  });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Settings');
  await expect(page.getByText(/No widgets yet/)).toBeVisible();
});

for (const size of SIZES) {
  test(`Claude (MCP) section at ${size.name} size`, async ({ page }) => {
    await page.setViewportSize({ width: size.width, height: size.height });
    const errors = await openWithFixture(page, '/settings.html', {
      window: 'settings',
      config: config(widgets),
    });
    await page.getByRole('tab', { name: 'Claude' }).click();
    const section = page.getByRole('region', { name: 'Claude (MCP)' });
    await section.scrollIntoViewIfNeeded();
    await expect(section.getByRole('textbox', { name: 'Commande pour Claude Code' })).toHaveValue(
      /^claude mcp add --scope user deskboard -- ".+deskboard\.exe" --mcp$/,
    );
    await expectNoHorizontalOverflow(page);
    await section.screenshot({ path: `test-results/visual/settings-mcp-${size.name}.png` });
    expect(errors).toEqual([]);
  });
}
