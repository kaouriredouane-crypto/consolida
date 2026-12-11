import { expect, test } from '@playwright/test';
import { ALL_SCREENS, createProject } from './helpers';

/**
 * DESIGN §9 and CLAUDE.md §9: every screen works on an empty project file
 * (no import yet). It must show its page, no endless loading and no error;
 * the captures go to the audit (docs/DESIGN_AUDIT.md).
 */
const DIR = 'e2e/__screenshots__/current';
/** Screens whose page-level empty state offers a link to the screen that fills it (DESIGN §9). */
const EMPTY_ACTIONS: Record<string, string> = {
  '/analytic': 'structure',
  '/statutory': 'versions',
  '/ifrs-statements': 'import',
  '/assets': 'import',
  '/treasury-plan': 'import',
  '/balance': 'versions',
  '/receivables': 'import',
  '/cgnc-dashboard': 'versions',
  '/ifrs': 'versions',
  '/consolidation': 'versions',
  '/treasury': 'versions',
  '/global-budget': 'versions',
  '/investments': 'versions',
  '/statements': 'versions',
  '/versions': 'versions',
};

test('every screen of an empty project shows a page, not an error', async ({ page }, info) => {
  test.skip(info.project.name !== 'desktop-1440', 'PC 1440 only (one project for all screens)');
  test.setTimeout(240_000);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await createProject(page, 'Groupe Vide');
  await page.getByRole('button', { name: "Ignorer l'assistant" }).click();
  await expect(page.getByTestId('setup-wizard')).toHaveCount(0);
  for (const path of ALL_SCREENS) {
    await test.step(path, async () => {
      await page.goto(`/#${path}`);
      await expect(page.locator('main h1')).toBeVisible();
      // No endless skeleton, no « engine did not answer » error.
      await expect(page.locator('main .animate-pulse')).toHaveCount(0, { timeout: 10_000 });
      await expect(
        page.getByRole('alert').filter({ hasText: "Le moteur de calcul n'a pas répondu" }),
      ).toHaveCount(0);
      const action = EMPTY_ACTIONS[path];
      if (action) await expect(page.getByTestId(`empty-action-${action}`)).toBeVisible();
      const name = path === '/' ? 'synthese' : path.slice(1).replaceAll('/', '-');
      await page.screenshot({ path: `${DIR}/vide-${name}.png` });
    });
  }
});
