import { expect, test, type Page } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Anonymised reference workbooks (fixtures/pedagogique, CLAUDE.md C3). */
function workbook(name: string): string {
  return new URL(`../../fixtures/pedagogique/${name}`, import.meta.url).pathname;
}

/** Digits only, so that thin spaces and separators do not matter. */
const digits = (s: string | null) => (s ?? '').replace(/\D/g, '');

async function importWorkbook(page: Page, name: string) {
  await page.getByTestId('pedagogy-file').setInputFiles(workbook(name));
  await expect(page.getByTestId('pedagogy-source')).toContainText(name, { timeout: 30_000 });
}

test.describe('Budget pédagogique (D08) sur les moteurs', () => {
  test('demo workbooks: both methods, warnings, filters', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/pedagogy');
    await expect(page.getByTestId('pedagogy-headline')).toContainText('par étudiant');
    await expect(page.getByTestId('stat-programs').locator('tbody tr')).toHaveCount(3);
    await expect(page.getByTestId('stat-cohorts').locator('tbody tr')).toHaveCount(6);

    await page.getByTestId('pedagogy-method').getByText('Méthode nominative').click();
    await expect(page.getByTestId('scenarios').locator('li')).toHaveCount(4);
    await expect(page.getByTestId('nom-permanents').locator('tbody tr')).toHaveCount(4);
    await expect(page.getByTestId('warning-unknownTeacher')).toContainText('ENS-131');
    const all = digits(await page.getByTestId('nom-compare').locator('tbody tr').first().textContent());
    await page.getByTestId('nom-filter-cohort').selectOption({ label: '1ère année' });
    await expect
      .poll(async () =>
        digits(await page.getByTestId('nom-compare').locator('tbody tr').first().textContent()),
      )
      .not.toBe(all);
    expect(errors).toEqual([]);
  });

  test('reference workbooks reproduce the Excel figures', async ({ page }) => {
    await open(page, '/pedagogy');
    await importWorkbook(page, 'Budget_Pedagogique_PoleSante_ANONYMISE.xlsx');
    // 06_Synthèse: 3 000 students, 10 225,79 MAD per student (shown to the MAD).
    const kpis = page.getByTestId('pedagogy-kpis');
    await expect(kpis).toContainText('3 000'.replace(' ', ' '));
    await expect(page.getByTestId('pedagogy-headline')).toContainText(/10.226.MAD/);
    await expect(page.getByTestId('stat-cohorts').locator('tbody tr')).toHaveCount(15);
    // EX-PE70: the 92 totals of 06_Synthèse are found by the engine.
    const check = page.getByTestId('pedagogy-concordance');
    await expect(check).toHaveAttribute('data-gaps', '0');
    await expect(check).toContainText(/92 totaux comparés, aucun écart/);

    await importWorkbook(page, 'Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx');
    // DASHBOARD: full cash cost 1 371 428,57 MAD, valued 274 285,71 MAD.
    const cost = page.getByTestId('nom-compare').locator('tbody tr').nth(6);
    await expect(cost).toContainText(/1.371.429/);
    await expect(cost).toContainText(/274.286/);
    // COÛT PÉDAGOGIQUE: the 300 MAD/h scenario saves 810 857 MAD.
    await expect(page.getByTestId('scenarios')).toContainText(/561.k.MAD.*811.k/);
    // Prorata of the permanent hours: 786 107,78 + 585 320,79 MAD.
    await expect(page.getByTestId('nom-cohort-costs')).toContainText(/786.108/);
    await expect(page.getByTestId('nom-cohort-costs')).toContainText(/585.321/);
    await expect(page.getByTestId('warning-unknownTeacher')).toBeVisible();
    await expect(check).toHaveAttribute('data-gaps', '0');
    await expect(check).toContainText(/39 totaux comparés/);
    await check.getByRole('button', { name: 'Voir le détail' }).click();
    await expect(page.getByTestId('concordance-lines').locator('tbody tr')).toHaveCount(39);
    await expect(page.getByTestId('concordance-lines')).toContainText('DASHBOARD!G19');
  });

  test('the direction sees aggregates but no detail by teacher', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/pedagogy');
    await signInAs(page, 'direction');
    await page.goto('/#/pedagogy');
    await expect(page.getByTestId('pedagogy-headline')).toBeVisible();
    await expect(page.getByTestId('pedagogy-import')).toHaveCount(0);
    await page.getByTestId('pedagogy-method').getByText('Méthode nominative').click();
    await expect(page.getByTestId('nom-restricted')).toBeVisible();
    await expect(page.getByTestId('nom-permanents')).toHaveCount(0);
  });
});
