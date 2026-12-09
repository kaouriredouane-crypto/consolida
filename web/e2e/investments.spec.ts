import { expect, test, type Page } from '@playwright/test';
import { fixture, open, signInAs } from './helpers';

async function scope(page: Page, entity: string) {
  await page.getByTestId('iv-version').selectOption('B2027');
  await page.getByTestId('iv-entity').selectOption(entity);
  await expect(page.getByTestId('iv-band')).toContainText(`B2027 · ${entity}`);
}

test.describe("Budget d'investissements (v1.7.1)", () => {
  test('projects, schedule, publication to the budget and payments in the cash plan', async ({ page }) => {
    test.setTimeout(90_000);
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/investments');
    await expect(page.locator('main h1')).toHaveText("Budget d'investissements");
    await scope(page, 'UA');
    await expect(page.getByTestId('iv-project-UA-INV-01')).toContainText('Extension des salles de cours');
    await expect(page.getByTestId('iv-payments-UA-INV-01').locator('li')).toHaveCount(3);
    await expect(page.getByTestId('iv-payments-UA-INV-02').locator('li')).toHaveCount(1);
    // The demo budget already holds depreciation: the double count is flagged.
    await expect(page.getByTestId('iv-other')).toBeVisible();
    await expect(page.getByTestId('iv-status')).toContainText('pas encore publiées');
    await expect(page.getByTestId('iv-dot-6193-planned')).toBeVisible();

    // A project paid in two instalments, at a VAT rate of its own.
    await page.getByTestId('iv-add').click();
    await page.getByTestId('iv-f-code').fill('UA-VEH-01');
    await page.getByTestId('iv-f-label').fill('Minibus de navette');
    await page.getByTestId('iv-f-account').fill('2340');
    await page.getByTestId('iv-f-inService').fill('2027-07-01');
    await page.getByTestId('iv-f-cost').fill('400 000');
    await page.getByTestId('iv-f-life').fill('5');
    await page.getByTestId('iv-f-vat').fill('10');
    await page.getByTestId('iv-pay-add').click();
    await page.getByTestId('iv-pay-month-0').fill('2027-06');
    await page.getByTestId('iv-pay-share-0').fill('40');
    await expect(page.getByTestId('iv-editor-ok')).toBeDisabled();
    await expect(page.getByTestId('iv-pay-total')).toContainText('40');
    await page.getByTestId('iv-pay-add').click();
    await page.getByTestId('iv-pay-month-1').fill('2027-07');
    await expect(page.getByTestId('iv-pay-share-1')).toHaveValue('60');
    await page.getByTestId('iv-editor-ok').click();
    const row = page.getByTestId('iv-project-UA-VEH-01');
    await expect(row).toContainText('Minibus de navette');
    await expect(row).toContainText('10 %');
    await expect(page.getByTestId('iv-payments-UA-VEH-01').locator('li')).toHaveCount(2);

    // Publication: the version holds the planned depreciation.
    await page.getByTestId('iv-publish').click();
    await expect(page.getByTestId('confirm-dialog')).toContainText('comptées deux fois');
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Publier' }).click();
    await expect(page.getByTestId('iv-status')).toContainText('publiées le');
    await expect(page.getByTestId('iv-stale')).toHaveCount(0);
    await expect(page.getByTestId('iv-dot-6193-published-total')).toHaveText(
      (await page.getByTestId('iv-dot-6193-planned-total').textContent()) ?? '',
    );

    // Deleted: the publication is stale again.
    await page.getByTestId('iv-delete-UA-VEH-01').click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Supprimer' }).click();
    await expect(page.getByTestId('iv-project-UA-VEH-01')).toHaveCount(0);
    await expect(page.getByTestId('iv-stale')).toBeVisible();

    // The cash plan pays the projects including VAT.
    await page.goto('/#/treasury-plan');
    await page.getByTestId('tp-scope').selectOption('UA');
    await expect(page.getByTestId('tp-line-budgetedInvestments')).toBeVisible();
    await expect(page.getByTestId('tp-line-budgetedInvestments')).toContainText('Investissements budgétés');
    expect(errors).toEqual([]);
  });

  test('imports projects from Excel', async ({ page }) => {
    test.setTimeout(60_000);
    await open(page, '/import');
    const radio = page.getByTestId('import-kind-INVESTMENTS');
    await radio.click({ force: true });
    await expect(radio).toBeChecked();
    await page.getByTestId('import-file-input').setInputFiles(fixture('projets_investissement.csv'));
    await expect(page.getByTestId('table-step-2')).toBeVisible();
    await expect(page.getByTestId('table-rows')).toContainText('UA-LAB-01');
    await expect(page.getByTestId('table-blocking')).toHaveCount(0);
    await page.getByTestId('table-commit').click();
    await expect(page.getByTestId('table-done')).toBeVisible();
    await page.goto('/#/investments');
    await scope(page, 'CC');
    await expect(page.getByTestId('iv-project-CC-IRM-01')).toContainText('Dégressif');
    await expect(page.getByTestId('iv-payments-CC-IRM-01').locator('li')).toHaveCount(1);
  });

  test('an entity controller edits its projects; the direction only reads', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/investments');
    await expect(page.getByTestId('iv-band')).toBeVisible();
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/investments');
    await scope(page, 'UA');
    await expect(page.getByTestId('iv-add')).toBeVisible();
    await expect(page.getByTestId('iv-publish')).toBeVisible();

    await signInAs(page, 'direction');
    await page.goto('/#/investments');
    await scope(page, 'UA');
    await expect(page.getByTestId('iv-project-UA-INV-01')).toBeVisible();
    await expect(page.getByTestId('iv-add')).toHaveCount(0);
    await expect(page.getByTestId('iv-publish')).toHaveCount(0);
    await expect(page.locator('[data-testid^="iv-edit-"]')).toHaveCount(0);
  });
});
