import { expect, test } from '@playwright/test';
import { open } from './helpers';

test.describe('Touches signature de la synthèse (DESIGN §5)', () => {
  test('the flows of the result are drawn from the engine', async ({ page }) => {
    await open(page, '/');
    await expect(page.getByTestId('flows-chart').locator('canvas')).toBeVisible();
  });

  test('the ink band appears once the message title has scrolled away', async ({ page }) => {
    await open(page, '/');
    const band = page.getByTestId('sticky-band');
    await expect(band).not.toHaveAttribute('data-shown');
    await page.getByTestId('flows-chart').scrollIntoViewIfNeeded();
    await expect(band).toHaveAttribute('data-shown', 'true');
    await expect(band).toContainText('47,1');
    await page.evaluate(() => window.scrollTo(0, 0));
    await expect(band).not.toHaveAttribute('data-shown');
  });
});

test.describe('Le mode comité (DESIGN §5)', () => {
  test('presents the summary page by page, with the keyboard, and leaves with Escape', async ({ page }) => {
    await open(page, '/');
    await page.getByTestId('present').click();
    const presenter = page.getByTestId('presenter');
    await expect(presenter.getByTestId('presenter-cover')).toBeVisible();
    await expect(presenter.getByTestId('presenter-counter')).toHaveText('1 / 5');
    await page.keyboard.press('ArrowRight');
    await expect(presenter.getByTestId('presenter-counter')).toHaveText('2 / 5');
    await expect(presenter.locator('[data-testid="kpi-details"]:visible').first()).toBeVisible();
    await page.keyboard.press('ArrowRight');
    await page.keyboard.press('ArrowRight');
    await expect(presenter.getByTestId('flows-chart')).toBeVisible();
    await page.keyboard.press('ArrowLeft');
    await expect(presenter.getByTestId('presenter-counter')).toHaveText('3 / 5');
    await page.keyboard.press('Escape');
    await expect(presenter).toBeHidden();
  });

  test('a figure stays clickable during the presentation', async ({ page, isMobile }) => {
    test.skip(isMobile, 'presenting is meant for a large screen');
    await open(page, '/');
    await page.getByTestId('present').click();
    await page.getByTestId('presenter-next').click();
    await page.getByTestId('presenter').locator('[data-testid="kpi-details"]:visible').first().click();
    await expect(page.getByTestId('drill-value')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('presenter')).toBeVisible();
  });
});
