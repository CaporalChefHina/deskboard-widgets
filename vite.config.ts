import { resolve } from 'node:path';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';

const host = process.env.TAURI_DEV_HOST;
const root = import.meta.dirname;

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  resolve: {
    alias: { $lib: resolve(root, 'src/lib') },
  },
  // Tauri expects a fixed port and its own error output.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: 'ws', host, port: 1421 } : undefined,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    // Tauri 2 on Windows runs on WebView2 (Chromium).
    target: 'chrome120',
    rollupOptions: {
      input: {
        widget: resolve(root, 'widget.html'),
        settings: resolve(root, 'settings.html'),
      },
    },
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['src/lib/testing/setup.ts'],
    include: ['src/**/*.test.ts', 'scripts/**/*.test.ts'],
    exclude: ['tests/visual/**', 'node_modules/**'],
  },
});
