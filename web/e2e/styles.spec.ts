import { expect, test } from '@playwright/test';
import { open } from './helpers';

const bg = (page: import('@playwright/test').Page) =>
  page.evaluate(() => getComputedStyle(document.body).backgroundColor);

test.describe('Styles au choix (DESIGN §2.6)', () => {
  test('the user menu switches the style, which is kept after a reload', async ({ page }) => {
    await open(page, '/');
    await expect(page.locator('html')).toHaveAttribute('data-style', 'editorial');
    await page.getByTestId('user-menu').click();
    await page.getByTestId('style-instrument').click();
    await expect(page.locator('html')).toHaveAttribute('data-style', 'instrument');
    await expect.poll(() => bg(page)).toBe('rgb(233, 233, 229)');
    await expect(page.getByTestId('style-instrument')).toHaveAttribute('aria-checked', 'true');
    await page.getByTestId('style-swiss').click();
    await expect.poll(() => bg(page)).toBe('rgb(250, 250, 247)');
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('data-style', 'swiss');
  });

  test('each style has its dark version', async ({ page }) => {
    await open(page, '/', 'dark');
    await page.getByTestId('user-menu').click();
    await page.getByTestId('style-instrument').click();
    await expect.poll(() => bg(page)).toBe('rgb(11, 12, 11)');
    await page.getByTestId('style-swiss').click();
    await expect.poll(() => bg(page)).toBe('rgb(11, 19, 16)');
  });
});
