import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

test.describe('États IFRS (v1.9.2)', () => {
  test('validated restatements by default, the bridge cites each standard', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/ifrs-statements');
    await expect(page.locator('main h1')).toHaveText('États IFRS');
    for (const id of ['equity', 'result', 'oci', 'included'])
      await expect(page.getByTestId(`is-kpi-${id}`)).toBeVisible();
    // Nothing validated yet: only the end of goodwill amortization applies.
    await expect(page.getByTestId('is-warnings')).toContainText(
      'propositions en attente ne sont pas intégrées',
    );
    await expect(page.getByTestId('is-table-ASSETS')).toBeVisible();
    await expect(page.getByTestId('is-row-ASSETS-totalAssets')).toBeVisible();
    const rightOfUse = await page.getByTestId('is-row-ASSETS-rightOfUse').innerText();

    await page.getByTestId('is-tabs').getByText('Passage CGNC → IFRS', { exact: true }).click();
    await expect(page.getByTestId('is-bridge-cgnc')).toBeVisible();
    await expect(page.getByTestId('is-bridge-IFRS3_GOODWILL')).toContainText('IFRS 3 §B63');
    await expect(page.getByTestId('is-bridge-IFRS16')).toHaveCount(0);
    await expect(page.getByTestId('is-bridge-ifrs')).toBeVisible();
    // The simulation brings the leases (IFRS 16) onto the balance sheet.
    await page.getByTestId('is-tabs').getByText('Situation financière', { exact: true }).click();
    await page.getByTestId('is-mode').getByText('Simulation', { exact: true }).click();
    await expect(page.getByTestId('is-row-ASSETS-rightOfUse')).not.toHaveText(rightOfUse);
    expect(errors).toEqual([]);
  });

  test('the simulation includes the pending proposals', async ({ page }) => {
    await open(page, '/ifrs-statements');
    await page.getByTestId('is-mode').getByText('Simulation', { exact: true }).click();
    await expect(page.getByTestId('is-warnings')).toContainText('Simulation');
    await page.getByTestId('is-tabs').getByText('Résultat global', { exact: true }).click();
    await expect(page.getByTestId('is-table-OCI')).toBeVisible();
    await page.getByTestId('is-tabs').getByText('Passage CGNC → IFRS', { exact: true }).click();
    await expect(page.getByTestId('is-bridge-IFRS16')).toContainText('IFRS 16');
    await expect(page.getByTestId('is-bridge-IAS19')).toContainText('IAS 19');
  });

  test('an entity controller cannot see the IFRS statements', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/ifrs-statements');
    await expect(page.getByTestId('is-table-ASSETS')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/ifrs-statements');
    await expect(page.getByTestId('is-forbidden')).toBeVisible();
  });

  test('changes in equity and cash flows reconcile, dividends take their line (v1.9.3)', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/ifrs-statements');
    await page.getByTestId('is-tabs').getByText('Capitaux propres', { exact: true }).click();
    await expect(page.getByTestId('is-table-EQUITY')).toBeVisible();
    await expect(page.getByTestId('is-row-EQUITY-opening')).toBeVisible();
    await expect(page.getByTestId('is-row-EQUITY-dividendsAndOther')).toBeVisible();
    await expect(page.getByTestId('is-row-EQUITY-closing')).toBeVisible();
    // The demo has no closing of 2025: the comparative year says why it is missing (IAS 1 §38).
    await expect(page.getByTestId('is-equity-previous-none')).toBeVisible();
    // The parent's dividend leaves the group: it takes its own line.
    await page.getByTestId('is-dividend-input-HO').fill('10 000');
    await page.getByTestId('is-dividend-save-HO').click();
    await expect(page.getByTestId('is-row-EQUITY-dividends')).toContainText('10');
    await expect(page.getByTestId('is-row-EQUITY-dividendsAndOther')).toHaveCount(0);
    await expect(page.getByTestId('is-dividend-remove-HO')).toBeVisible();

    await page.getByTestId('is-tabs').getByText('Flux de trésorerie', { exact: true }).click();
    await expect(page.getByTestId('is-table-FLOWS')).toBeVisible();
    for (const key of [
      'cfOperating',
      'cfInvesting',
      'cfFinancing',
      'cfDividends',
      'cfNetChange',
      'cfClosingCash',
    ])
      await expect(page.getByTestId(`is-row-FLOWS-${key}`)).toBeVisible();
    // Every movement of cash is explained.
    await expect(page.getByTestId('is-row-FLOWS-cfUnexplained')).toHaveCount(0);
    await expect(page.getByTestId('is-flows-previous-none')).toBeVisible();

    await page.getByTestId('is-tabs').getByText('Capitaux propres', { exact: true }).click();
    await page.getByTestId('is-dividend-remove-HO').click();
    await expect(page.getByTestId('is-row-EQUITY-dividendsAndOther')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('an auditor reads the dividends without entering them', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/ifrs-statements');
    await expect(page.getByTestId('is-table-ASSETS')).toBeVisible();
    await signInAs(page, 'auditeur');
    await page.goto('/#/ifrs-statements');
    await page.getByTestId('is-tabs').getByText('Capitaux propres', { exact: true }).click();
    await expect(page.getByTestId('is-dividends-readonly')).toBeVisible();
    await expect(page.getByTestId('is-dividend-HO')).toBeVisible();
    await expect(page.getByTestId('is-dividend-input-HO')).toHaveCount(0);
  });
});
