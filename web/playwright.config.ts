import { defineConfig, devices } from '@playwright/test';

/**
 * End-to-end tests against the browser demo mode (consolida-core in WASM).
 * Screenshots: 1440×900 and 1280×720 (desktop), 390×844 (mobile), light and
 * dark themes (CLAUDE.md §9). They are published as a CI artifact and
 * attached to each Release.
 */
const desktop = (width: number, height: number) => ({
  ...devices['Desktop Chrome'],
  viewport: { width, height },
  deviceScaleFactor: 1,
});

export default defineConfig({
  testDir: './e2e',
  outputDir: './test-results',
  // Visual references validated by the owner (e2e/visual.spec.ts).
  snapshotPathTemplate: '{testDir}/__screenshots__/reference/{arg}{ext}',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [['github'], ['list']] : 'list',
  use: {
    baseURL: 'http://localhost:4173',
    locale: 'fr-FR',
    trace: 'off',
  },
  projects: [
    { name: 'desktop-1440', use: desktop(1440, 900) },
    { name: 'desktop-1280', use: desktop(1280, 720) },
    {
      name: 'mobile-390',
      use: { ...devices['Pixel 7'], viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 },
    },
  ],
  webServer: {
    command: 'pnpm exec vite build && pnpm exec vite preview --port 4173 --strictPort',
    url: 'http://localhost:4173',
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  },
});
