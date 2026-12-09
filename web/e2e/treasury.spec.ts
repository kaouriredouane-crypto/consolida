import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Digits only, so that thin spaces and separators do not matter. */
const digits = (s: string | null) => (s ?? '').replace(/\D/g, '');

test.describe('Trésorerie (v1.6.0)', () => {
  test('delays in days, trend, amounts with sources and VAT by entity', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/treasury');
    await expect(page.locator('main h1')).toHaveText('Trésorerie');
    await expect(page.getByTestId('tr-version')).toHaveValue('R2027');
    await expect(page.getByTestId('tr-period')).toHaveValue('2027-03');
    await expect(page.getByTestId('tr-summary')).toContainText('212 jours réels');

    for (const key of ['dso', 'dpo', 'cycle', 'wcrDays']) {
      const cell = page.getByTestId(`tr-kpi-${key}`);
      await expect(cell).toContainText(' j');
      await expect(cell.locator('p').first()).not.toHaveText('n.d.');
    }
    await expect(page.getByTestId('tr-kpi-netCash')).toContainText('Mois précédent');
    await expect(page.getByTestId('tr-delays').locator('canvas').first()).toBeVisible();
    await expect(page.getByTestId('tr-cash').locator('canvas').first()).toBeVisible();

    // The net cash of the band is the amount of the table.
    expect(digits(await page.getByTestId('tr-kpi-netCash').locator('p').first().textContent())).toBe(
      digits(await page.getByTestId('tr-amount-netCash').locator('td').textContent()),
    );

    // An amount leads to its source lines.
    await page.getByTestId('tr-amount-receivables').getByRole('button').click();
    await expect(page.getByTestId('tr-drill')).toBeVisible();
    await expect(page.getByRole('dialog')).toContainText('avant éliminations');
    await page.keyboard.press('Escape');

    // Without VAT, revenue TTC equals revenue and the DSO lengthens.
    const before = digits(await page.getByTestId('tr-kpi-dso').locator('p').first().textContent());
    const rows = page.getByTestId('tr-entities').locator('tbody tr');
    const count = await rows.count();
    expect(count).toBeGreaterThan(1);
    for (let i = 0; i < count; i++) {
      const input = rows.nth(i).getByRole('textbox');
      await input.fill('0');
      await input.press('Enter');
      await expect(input).toHaveValue('0');
    }
    await expect(page.getByTestId('tr-amount-revenueTtc').locator('td')).toHaveText(
      (await page.getByTestId('tr-amount-revenue').locator('td').textContent()) ?? '',
    );
    const after = digits(await page.getByTestId('tr-kpi-dso').locator('p').first().textContent());
    expect(Number(after)).toBeGreaterThan(Number(before));
    expect(errors).toEqual([]);
  });

  test('an entity controller sees its entity, without editing the VAT', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/treasury');
    await expect(page.getByTestId('tr-entities')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/treasury');
    await expect(page.getByTestId('treasury')).toBeVisible();
    await expect(page.getByTestId('tr-entities').locator('tbody tr')).toHaveCount(1);
    await expect(page.getByTestId('tr-entities').getByRole('textbox')).toHaveCount(0);
  });
});
