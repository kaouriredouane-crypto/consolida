import { expect, test, type Page } from '@playwright/test';
import { open } from './helpers';

/** Ghost elements of « Le chiffre qui remonte » currently flying. */
const ghosts = (page: Page) =>
  page.evaluate(
    () =>
      Array.from(document.querySelectorAll('body > span[aria-hidden="true"]')).filter(
        (el) => (el as HTMLElement).style.position === 'fixed',
      ).length,
  );

test.describe('« Le chiffre qui remonte » (signature, DESIGN §5)', () => {
  test('the KPI figure flies to the drill panel, then the ghost is gone', async ({ page }) => {
    await open(page, '/');
    const card = page.locator('article[data-flight-scope]').locator('visible=true').first();
    const figure = (await card.locator('[data-flight-origin]').textContent())?.trim() ?? '';
    await card.getByTestId('kpi-details').click();
    await expect(page.getByTestId('drill-value')).toHaveAttribute('data-flown-from', figure);
    await expect.poll(() => ghosts(page)).toBe(0);
  });

  test('a variance of the statement lands on the variance of the panel', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the statement table is reduced on phones');
    await open(page, '/pnl');
    const cell = page.locator('td[data-flight-origin="variance"]').first();
    const text = (await cell.textContent())?.trim();
    await cell.click();
    await expect(page.getByTestId('drill-variance')).toHaveAttribute('data-flown-from', text ?? '');
    await expect.poll(() => ghosts(page)).toBe(0);
  });

  test('nothing moves when the user asked for reduced motion', async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await open(page, '/');
    await page.getByTestId('kpi-details').locator('visible=true').first().click();
    await expect(page.getByTestId('drill-value')).toBeVisible();
    await expect(page.getByTestId('drill-value')).not.toHaveAttribute('data-flown-from');
    expect(await ghosts(page)).toBe(0);
  });
});
