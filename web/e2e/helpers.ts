import { expect, type Page } from '@playwright/test';

export const THIN = ' ';

/** Opens a route with a given theme, waiting for the demo data. */
export async function open(page: Page, path: string, theme: 'light' | 'dark' = 'light') {
  await page.addInitScript((t) => {
    if (!localStorage.getItem('consolida.theme')) localStorage.setItem('consolida.theme', t);
  }, theme);
  await page.goto(`/#${path}`);
  await expect(page.getByTestId('page-skeleton')).toHaveCount(0);
  await expect(page.locator('main h1')).toBeVisible();
}

export async function settle(page: Page) {
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(400); // ECharts first paint
}
