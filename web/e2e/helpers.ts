import { expect, type Page } from '@playwright/test';

export const THIN = ' ';

/** Opens a route with a given theme, waiting for the demo data. */
export async function open(page: Page, path: string, theme: 'light' | 'dark' = 'light') {
  await page.addInitScript((t) => {
    if (!localStorage.getItem('consolida.theme')) localStorage.setItem('consolida.theme', t);
  }, theme);
  await page.goto(`/#${path}`);
  // The browser keeps the project in memory: start from the demo project.
  // A hash-only navigation keeps the open project; otherwise open the demo.
  const welcome = page.getByTestId('welcome-demo');
  await expect(welcome.or(page.locator('main h1')).first()).toBeVisible();
  if (await welcome.isVisible()) await welcome.click();
  await expect(page.getByTestId('page-skeleton')).toHaveCount(0);
  await expect(page.locator('main h1')).toBeVisible();
}

export async function settle(page: Page) {
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(400); // ECharts first paint
}

export const DEMO_PASSWORD = 'Atlas-Demo-2026!';

/** Locks the project and signs in as another demo account. */
export async function signInAs(page: Page, login: string) {
  await page.getByTestId('topbar-lock').click();
  await page.getByTestId('login-user').fill(login);
  await page.getByTestId('login-password').fill(DEMO_PASSWORD);
  await page.getByTestId('login-submit').click();
  await expect(page.locator('main h1')).toBeVisible();
}

/** Creates a new in-memory project and leaves the setup assistant open. */
export async function createProject(page: Page, holding = 'Holding Test') {
  await page.goto('/');
  await page.getByTestId('welcome-create').click();
  await page.getByTestId('create-holding').fill(holding);
  await page.getByTestId('create-next').click();
  await page.getByTestId('create-name').fill('Admin Test');
  await page.getByTestId('create-password').fill('Budget-Atlas-2027!');
  await page.getByTestId('create-confirm').fill('Budget-Atlas-2027!');
  await page.getByTestId('create-submit').click();
  await page.getByTestId('recovery-kept').check({ timeout: 60_000 });
  await page.getByTestId('create-finish').click();
  await expect(page.getByTestId('setup-wizard')).toBeVisible();
}

/** Path of a fictitious import test file (fixtures/import/). */
export function fixture(name: string): string {
  return new URL(`../../fixtures/import/${name}`, import.meta.url).pathname;
}

/** Every route of the application (accessibility and language audits). */
export const ALL_SCREENS = [
  '/',
  '/pnl',
  '/bridge',
  '/heatmap',
  '/trends',
  '/axes',
  '/controls',
  '/kpi',
  '/lines',
  '/views',
  '/consolidation',
  '/balance',
  '/statements',
  '/statutory',
  '/ifrs',
  '/ifrs-statements',
  '/cgnc-dashboard',
  '/treasury',
  '/treasury-plan',
  '/assets',
  '/receivables',
  '/billing',
  '/analysis',
  '/versions',
  '/import',
  '/pedagogy',
  '/global-budget',
  '/investments',
  '/analytic',
  '/structure',
  '/shares',
  '/settings',
  '/settings/versions',
  '/settings/accounts',
  '/settings/mapping',
  '/settings/rates',
  '/settings/drivers',
  '/settings/thresholds',
  '/settings/allocation',
  '/settings/intercompany',
  '/settings/axes',
  '/settings/kpi',
  '/settings/sharing',
  '/admin/users',
  '/admin/audit',
  '/admin/backups',
];
