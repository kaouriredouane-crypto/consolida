import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Digits only, so that thin spaces and separators do not matter. */
const digits = (s: string | null) => (s ?? '').replace(/\D/g, '');

test.describe('Plan de trésorerie (v1.6.1)', () => {
  test('horizons, opening cash, entered flows and delays of an entity', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/treasury-plan');
    await expect(page.locator('main h1')).toHaveText('Plan de trésorerie');
    await expect(page.getByTestId('tp-version')).toHaveValue('R2027');
    await expect(page.getByTestId('tp-period')).toHaveValue('2027-03');
    // The demo landing is empty: the initial budget is read.
    await expect(page.getByTestId('tp-summary')).toContainText('B2027');
    const header = page.getByTestId('tp-table').locator('thead th');
    await expect(header).toHaveCount(14);
    await expect(header.nth(1)).toHaveText('2027-04');
    await expect(page.getByTestId('tp-warnings')).toContainText("l'exercice 2028");
    await expect(page.getByTestId('tp-chart').locator('canvas').first()).toBeVisible();

    // The opening cash of the band is the one of the table.
    expect(digits(await page.getByTestId('tp-kpi-opening').locator('p').first().textContent())).toBe(
      digits(await page.getByTestId('tp-line-openingCash').locator('td').first().textContent()),
    );

    await page.getByTestId('tp-horizon').getByRole('radio', { name: '13 semaines' }).click();
    await expect(header).toHaveCount(15);
    await expect(header.nth(1)).toHaveText('01/04–07/04');
    await page.getByTestId('tp-horizon').getByRole('radio', { name: "Jusqu'à la fin de l'exercice" }).click();
    await expect(header).toHaveCount(7);

    // An entity: its flows entered by hand.
    await expect(page.getByTestId('tp-flows-hint')).toBeVisible();
    await page.getByTestId('tp-scope').selectOption('UA');
    await expect(page.getByTestId('tp-flows')).toBeVisible();
    await expect(page.getByTestId('tp-line-investments')).toHaveCount(0);
    const closing = page.getByTestId('tp-kpi-closing').locator('p').first();
    const before = digits(await closing.textContent());
    await page.getByTestId('tp-flow-investments-2027-05').fill('-5');
    await expect(page.getByTestId('tp-flows-save')).toBeDisabled();
    await page.getByTestId('tp-flow-investments-2027-05').fill('2 500 000');
    await page.getByTestId('tp-flows-save').click();
    await expect(page.getByTestId('tp-line-investments')).toBeVisible();
    await expect(page.getByTestId('tp-line-investments')).toContainText('−');
    await expect(closing).not.toHaveText(before);

    // Delays entered instead of the actual ones.
    const customers = page.getByTestId('tp-line-customers').locator('td').first();
    const first = await customers.textContent();
    await page.getByTestId('tp-mode-UA').selectOption('MANUAL');
    await page.getByTestId('tp-dso-UA').fill('0');
    await page.getByTestId('tp-delay-save-UA').click();
    await expect(page.getByTestId('tp-mode-UA')).toHaveValue('MANUAL');
    await expect(customers).not.toHaveText(first ?? '');
    expect(errors).toEqual([]);
  });

  test('an entity controller plans its entity; the direction only reads', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/treasury-plan');
    await expect(page.getByTestId('tp-table')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/treasury-plan');
    await expect(page.getByTestId('treasury-plan')).toBeVisible();
    await expect(page.getByTestId('tp-delays').locator('tbody tr')).toHaveCount(1);
    await expect(page.getByTestId('tp-mode-UA')).toBeVisible();

    await signInAs(page, 'direction');
    await page.goto('/#/treasury-plan');
    await expect(page.getByTestId('tp-table')).toBeVisible();
    await expect(page.getByTestId('tp-delays').getByRole('combobox')).toHaveCount(0);
    await page.getByTestId('tp-scope').selectOption('UA');
    await expect(page.getByTestId('tp-flows')).toBeVisible();
    await expect(page.getByTestId('tp-flows-save')).toHaveCount(0);
  });
});
