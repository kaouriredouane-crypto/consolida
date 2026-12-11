import { expect, test } from '@playwright/test';
import { ALL_SCREENS, open, settle } from './helpers';

/**
 * Visual regression (PLAN phases 1 and 4, DESIGN §9): every screen is
 * compared with its reference capture, validated by the owner on
 * 11/12/2026 (v2.0.1). An unwanted change beyond the threshold fails the
 * suite. References live in e2e/__screenshots__/reference/ and are only
 * replaced with the owner's agreement (`--update-snapshots`, then review).
 *
 * The clock is fixed so that dates shown (imports, journal, backups) do
 * not change from one day to the next.
 */
// The references are rendered on the CI runner (Ubuntu 22.04, ci.yml job
// `references`): font rasterisation differs on other Linux versions, so the
// comparison only means something there.
test.skip(!process.env.CI, 'visual references: CI runner only');

const FIXED_NOW = new Date('2027-04-15T09:30:00Z');

/** File-name slug of a route: `/settings/kpi` → `settings-kpi`. */
function slug(path: string): string {
  return path === '/' ? 'synthese' : path.slice(1).replaceAll('/', '-');
}

for (const theme of ['light', 'dark'] as const) {
  test.describe(`références visuelles — ${theme}`, () => {
    test.beforeEach(async ({ page }, info) => {
      // Dark theme: PC 1440 only, to keep the references small.
      test.skip(theme === 'dark' && info.project.name !== 'desktop-1440', 'dark: PC 1440');
      await page.emulateMedia({ reducedMotion: 'reduce' });
      await page.clock.install({ time: FIXED_NOW });
    });

    for (const path of ALL_SCREENS) {
      test(path, async ({ page }, info) => {
        await open(page, path, theme);
        await settle(page);
        await expect(page).toHaveScreenshot(`${slug(path)}-${info.project.name}-${theme}.png`, {
          animations: 'disabled',
          caret: 'hide',
          scale: 'css',
          maxDiffPixelRatio: 0.01,
        });
      });
    }
  });
}
