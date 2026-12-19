import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

test.describe('Facturation clients (v2.4.0)', () => {
  test('the screen opens on the demo with its band and its three sections', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/billing');
    await expect(page.locator('main h1')).toHaveText('Facturation clients');
    await expect(page.getByTestId('billing')).toBeVisible();
    await expect(page.getByTestId('bl-kpi-open')).toBeVisible();
    await expect(page.getByTestId('bl-document-new')).toBeVisible();
    await page.getByTestId('bl-tabs').getByRole('radio', { name: 'Clients' }).click();
    await expect(page.getByTestId('bl-customer-new')).toBeVisible();
    await page.getByTestId('bl-tabs').getByRole('radio', { name: 'Encaissements' }).click();
    await expect(page.getByTestId('bl-payment-new')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('the direction reads without entering anything', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/billing');
    await signInAs(page, 'direction');
    await page.goto('/#/billing');
    await expect(page.getByTestId('billing')).toBeVisible();
    await expect(page.getByText('Lecture seule', { exact: false })).toBeVisible();
    await expect(page.getByTestId('bl-document-new')).toHaveCount(0);
  });
});
