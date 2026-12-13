import { defineConfig, devices } from '@playwright/test';

/** Visual checks of the Svelte front with a mocked Tauri IPC. See the deskboard-visual-check skill. */
export default defineConfig({
  testDir: 'tests/visual',
  outputDir: 'test-results/visual/artifacts',
  fullyParallel: true,
  reporter: 'list',
  use: {
    ...devices['Desktop Chrome'],
    baseURL: 'http://localhost:1420',
    colorScheme: 'dark',
    // Edit mode wobbles forever; reduced motion stops it so elements are stable to click.
    reducedMotion: 'reduce',
  },
  webServer: {
    command: 'npm run dev',
    url: 'http://localhost:1420/widget.html',
    reuseExistingServer: true,
    timeout: 60_000,
  },
});
