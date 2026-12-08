import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import JSZip from 'jszip';
import { PDFDocument } from 'pdf-lib';
import * as XLSX from 'xlsx';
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
    // The gateway publishes to the budget: reserved to the editors. The
    // steering view (aggregates only) is open to every reader.
    await expect(page.getByTestId('pedagogy-view').getByRole('radio')).toHaveCount(2);
    await page.getByTestId('pedagogy-view').getByText('Pilotage').click();
    await expect(page.getByTestId('steering-programs')).toBeVisible();
    await page.getByTestId('pedagogy-view').getByText('Tableau de bord').click();
    await expect(page.getByTestId('pedagogy-export')).toHaveCount(0);
    await page.getByTestId('pedagogy-method').getByText('Méthode nominative').click();
    await expect(page.getByTestId('nom-restricted')).toBeVisible();
    await expect(page.getByTestId('nom-permanents')).toHaveCount(0);
    // The comparators show aggregates only: every reader sees them.
    await page.getByTestId('pedagogy-method').getByText('Méthode statistique').click();
    await expect(page.getByTestId('scenario-compare')).toBeVisible();
    await expect(page.getByTestId('curriculum-compare')).toBeVisible();
  });

  test('steering: alerts centre and margin by program (v1.1)', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/pedagogy');
    await page.getByTestId('pedagogy-view').getByText('Pilotage').click();
    // Demo fees: Médecine covers its cost, Pharmacie does not.
    await expect(page.getByTestId('steering-headline')).toContainText('1 filière(s) sur 2');
    const programs = page.getByTestId('steering-programs');
    await expect(programs.locator('tbody tr')).toHaveCount(3);
    await expect(programs.locator('tbody tr').nth(1)).toContainText('Pharmacie');
    await expect(programs.locator('tbody tr').nth(1)).toContainText(/−\d+ étud\./);
    await expect(page.getByTestId('steering-cohorts').locator('tbody tr')).toHaveCount(6);
    await expect(page.getByTestId('alert-NEGATIVE_MARGIN')).toContainText('Pharmacie');
    // Break-even with the groups recomputed by the engine (default), or at
    // the current groups: Médecine needs 298 students, 422 at its current groups.
    const medecine = programs.locator('tbody tr').first();
    await expect(medecine).toContainText('298');
    await page.getByTestId('steering-groups').getByText('Actuels').click();
    await expect(medecine).toContainText('422');
    await page.getByTestId('steering-groups').getByText('Recalculés').click();
    // Nominative method: the share of the permanents is below its target.
    await page.getByTestId('pedagogy-method').getByText('Méthode nominative').click();
    await expect(page.getByTestId('alert-PERM_SHARE_BELOW_TARGET')).toContainText(/44,0.%.*60,0.%/);
    await expect(page.getByTestId('steering-cohorts').locator('tbody tr')).toHaveCount(3);
    // An alert leads to the place where its cause is read.
    await page.getByTestId('alert-UNKNOWN_TEACHER').getByRole('button').click();
    await expect(page.getByTestId('warning-unknownTeacher')).toContainText('ENS-131');
    expect(errors).toEqual([]);
  });

  test('steering: committee mode and exports to PowerPoint, PDF and Excel (v1.1)', async ({
    page,
    isMobile,
  }) => {
    test.skip(isMobile, 'presenting and downloads are checked on the desktop');
    await open(page, '/pedagogy');
    await page.getByTestId('pedagogy-view').getByText('Pilotage').click();
    await page.getByTestId('steering-present').click();
    const presenter = page.getByTestId('presenter');
    await expect(presenter.getByTestId('presenter-cover')).toContainText('Budget pédagogique');
    await expect(presenter.getByTestId('presenter-counter')).toHaveText('1 / 5');
    await page.keyboard.press('ArrowRight');
    await page.keyboard.press('ArrowRight');
    await expect(presenter.getByTestId('steering-alerts')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(presenter).toBeHidden();

    const download = async (id: string) => {
      await page.getByTestId('export-menu').click();
      const file = page.waitForEvent('download');
      await page.getByTestId(id).click();
      return readFileSync(await (await file).path());
    };
    const zip = await JSZip.loadAsync(await download('export-pptx'));
    const slides = Object.keys(zip.files).filter((n) => /^ppt\/slides\/slide\d+\.xml$/.test(n));
    expect(slides.length).toBeGreaterThan(4);
    const xml = (await Promise.all(slides.map((n) => zip.file(n)?.async('string') ?? ''))).join(' ');
    expect(xml).toContain('Pharmacie');
    expect(xml).not.toMatch(/<a:t>pedagogy\./);
    const pdf = await PDFDocument.load(await download('export-pdf'));
    expect(pdf.getPageCount()).toBeGreaterThan(3);
    const wb = XLSX.read(await download('export-xlsx'));
    expect(wb.SheetNames).toEqual(
      expect.arrayContaining(['Pilotage', "Centre d'alertes", 'Filière', 'Promotion']),
    );
  });

  test('gateway: settings, publication to the budget, cancellation (EX-PE80)', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/pedagogy');
    await page.getByTestId('pedagogy-view').getByText('Passerelle vers le budget').click();
    // The withholding tax has no default account (owner's decision).
    await expect(page.getByTestId('gateway-blocking')).toContainText('sans compte');
    await expect(page.getByTestId('gateway-publish')).toBeDisabled();
    await page.getByTestId('gateway-account-WITHHOLDING').selectOption('6161');
    await expect(page.getByTestId('gateway-dirty')).toBeVisible();
    await page.getByTestId('gateway-save').click();
    await expect(page.getByTestId('gateway-dirty')).toHaveCount(0);
    await expect(page.getByTestId('gateway-blocking')).toHaveCount(0);
    await expect(page.getByTestId('gateway-totals').locator('[data-category="WITHHOLDING"]')).toContainText(
      '6161',
    );
    await page.getByTestId('gateway-publish').click();
    const list = page.getByTestId('gateway-publications');
    await expect(list.locator('li')).toHaveCount(1);
    await expect(list.locator('li').first()).toHaveAttribute('data-status', 'ACTIVE');
    // Publishing again on the same target asks before replacing.
    await page.getByTestId('gateway-publish').click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Publier' }).click();
    await expect(list.locator('li')).toHaveCount(2);
    // Cancelling the last one restores the previous publication.
    await list.locator('li').first().getByRole('button', { name: 'Annuler la publication' }).click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Annuler la publication' }).click();
    await expect(list.locator('li').first()).toHaveAttribute('data-status', 'CANCELLED');
    await expect(list.locator('li').nth(1)).toHaveAttribute('data-status', 'ACTIVE');

    // Nominative: cash or valued permanents, chosen at publication.
    await page.getByTestId('pedagogy-method').getByText('Méthode nominative').click();
    const perm = page.getByTestId('gateway-totals').locator('[data-category="PERMANENTS"]');
    const cash = digits(await perm.textContent());
    await page.getByTestId('gateway-basis').getByText('Valorisé').click();
    await expect.poll(async () => digits(await perm.textContent())).not.toBe(cash);
    await expect(page.getByTestId('gateway-publications-empty')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('Excel export: values only, every label translated (EX-PE72)', async ({ page }) => {
    await open(page, '/pedagogy');
    for (const method of ['Méthode statistique', 'Méthode nominative']) {
      await page.getByTestId('pedagogy-method').getByText(method).click();
      const download = page.waitForEvent('download');
      await page.getByTestId('pedagogy-export').click();
      const file = await download;
      expect(file.suggestedFilename()).toMatch(/_export\.xlsx$/);
      const wb = XLSX.read(readFileSync(await file.path()), { type: 'buffer' });
      expect(wb.SheetNames).toContain('Synthèse');
      for (const name of wb.SheetNames) {
        const ws = wb.Sheets[name];
        for (const [ref, cell] of Object.entries(ws ?? {})) {
          if (ref.startsWith('!')) continue;
          const c = cell as XLSX.CellObject;
          expect(c.f, `${name}!${ref}`).toBeUndefined();
          expect(String(c.v), `${name}!${ref}`).not.toContain('pedagogy.export');
        }
      }
    }
  });

  test('hypotheses edited in the application, then a program switched (EX-PE71, EX-PE02)', async ({
    page,
  }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/pedagogy');
    const kpis = digits(await page.getByTestId('pedagogy-kpis').textContent());
    await page.getByTestId('pedagogy-view').getByText('Hypothèses').click();
    await page.getByTestId('hyp-tabs').getByText('Effectifs').click();
    const cell = page.getByTestId('hyp-headcount-0');
    const before = Number(await cell.inputValue());
    await cell.fill(String(before + 40));
    await cell.blur();
    await page.getByTestId('hyp-save').click();
    await expect(page.getByText('Hypothèses enregistrées')).toBeVisible();
    await expect(page.getByTestId('pedagogy-source')).toContainText('modifié le');
    await page.getByTestId('pedagogy-view').getByText('Tableau de bord').click();
    await expect
      .poll(async () => digits(await page.getByTestId('pedagogy-kpis').textContent()))
      .not.toBe(kpis);
    // The check against Excel no longer applies once the hypotheses changed.
    await expect(page.getByTestId('pedagogy-concordance')).toHaveCount(0);

    // A value out of bounds is refused by the core.
    await page.getByTestId('pedagogy-view').getByText('Hypothèses').click();
    await page.getByTestId('hyp-tabs').getByText('Paramètres').click();
    await page.getByTestId('hyp-param-s1Key').fill('150');
    await page.getByTestId('hyp-param-s1Key').blur();
    await page.getByTestId('hyp-save').click();
    await expect(page.getByTestId('hyp-error')).toContainText('hors bornes');
    await page.getByRole('button', { name: 'Annuler' }).click();

    // Switch of the first program: lines to complete in the nominative method.
    await page.getByTestId('hyp-tabs').getByText('Bascule au nominatif').click();
    await page.getByTestId('hyp-switch').getByRole('button', { name: 'Passer au nominatif' }).first().click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Passer au nominatif' }).click();
    await expect(page.getByText(/lignes d'affectation générées/)).toBeVisible();
    await expect(page.getByTestId('pedagogy-method').getByRole('radio', { checked: true })).toHaveText(
      'Méthode nominative',
    );
    await page.getByTestId('hyp-tabs').getByText('Affectations').click();
    await page.getByTestId('hyp-only-empty').check();
    await expect(page.getByTestId('hyp-assignments').locator('tbody tr').first()).toContainText('À affecter');
    expect(errors).toEqual([]);
  });

  test('curricula and scenarios compared on the dashboard (EX-PE12, EX-D08)', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/pedagogy');
    const scenarios = page.getByTestId('scenario-compare');
    await expect(scenarios.locator('thead th')).toHaveCount(3);
    await expect(scenarios).toContainText('Haut');
    const compare = page.getByTestId('curriculum-compare');
    await page.getByTestId('compare-a').selectOption('Nouveau');
    await page.getByTestId('compare-b').selectOption('Nouveau 2027');
    await expect(page.getByTestId('compare-headline')).toContainText('Nouveau 2027');
    await expect(page.getByTestId('compare-gap')).toContainText('MAD');
    // The levels a curriculum does not describe are shown as such.
    await page.getByTestId('compare-b').selectOption('Ancien');
    await expect(compare).toContainText('non décrite');
    expect(errors).toEqual([]);
  });

  test('curricula, rates and scenarios edited in the statistical method (EX-PE10, EX-PE30)', async ({
    page,
  }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/pedagogy');
    await page.getByTestId('pedagogy-view').getByText('Hypothèses').click();

    // New version of a curriculum, with one line changed.
    await page.getByTestId('hyp-tabs').getByText('Descriptifs').click();
    await page.getByTestId('hyp-curricula-pick').selectOption('Nouveau');
    await page.getByTestId('hyp-curricula-copy').click();
    await page.getByTestId('hyp-curricula-copy-dialog-input').fill('Nouveau 2028');
    await page.getByTestId('hyp-curricula-copy-dialog').getByRole('button', { name: 'Valider' }).click();
    await expect(page.getByTestId('hyp-curricula-pick')).toHaveValue('Nouveau 2028');
    await expect(page.getByText('Brouillon : aucune promotion')).toBeVisible();
    const cm = page.getByTestId('hyp-curriculum-lines').locator('input[data-testid$="-cm"]').first();
    await cm.fill('99');
    await cm.blur();

    // Rate grid: a nature not allowed for a grade.
    await page.getByTestId('hyp-tabs').getByText('Taux horaires').click();
    await page.getByTestId('hyp-rate-0-cm-na').check();

    // A new scenario, copied from the active one.
    await page.getByTestId('hyp-tabs').getByText('Scénarios').click();
    await page.getByTestId('hyp-scenario-copy-0').click();
    await page.getByTestId('hyp-scenario-dialog-input').fill('Bas');
    await page.getByTestId('hyp-scenario-dialog').getByRole('button', { name: 'Valider' }).click();
    await expect(page.getByTestId('hyp-scenario-name-2')).toHaveText('Bas');
    const headcount = page.getByTestId('hyp-scenario-2-headcountVar');
    await headcount.fill('-10');
    await headcount.blur();

    await page.getByTestId('hyp-save').click();
    await expect(page.getByText('Hypothèses enregistrées')).toBeVisible();
    await page.getByTestId('pedagogy-view').getByText('Tableau de bord').click();
    await expect(page.getByTestId('scenario-compare').locator('thead th')).toHaveCount(4);
    await page.getByTestId('compare-b').selectOption('Nouveau 2028');
    await expect(page.getByTestId('compare-gap')).toContainText('MAD');

    // A cohort attached to the new version follows it.
    await page.getByTestId('pedagogy-view').getByText('Hypothèses').click();
    await page.getByTestId('hyp-tabs').getByText('Effectifs').click();
    await page.getByTestId('hyp-cohort-curriculum-0').selectOption('Nouveau 2028');
    await page.getByTestId('hyp-save').click();
    await expect(page.getByText('Hypothèses enregistrées').first()).toBeVisible();
    await page.getByTestId('hyp-tabs').getByText('Descriptifs').click();
    await page.getByTestId('hyp-curricula-pick').selectOption('Nouveau 2028');
    await expect(page.getByText('Suivi par 1 promotion')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('session natures and calendar edited in the nominative method', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/pedagogy');
    await page.getByTestId('pedagogy-method').getByText('Méthode nominative').click();
    await page.getByTestId('pedagogy-view').getByText('Hypothèses').click();
    await page.getByTestId('hyp-tabs').getByText('Natures de séance').click();
    const natures = page.getByTestId('hyp-natures').locator('tbody tr');
    const count = await natures.count();
    await page.getByTestId('hyp-natures-add').click();
    await natures.nth(count).locator('input').first().fill('Séminaire');

    await page.getByTestId('hyp-tabs').getByText('Calendrier').click();
    const months = page.getByTestId('hyp-calendar').locator('tbody tr');
    const before = await months.count();
    await page.getByTestId('hyp-calendar-add').click();
    await expect(months).toHaveCount(before + 1);
    await expect(months.nth(before).locator('input').first()).toHaveValue(/^\d{4}-\d{2}$/);
    await page.getByTestId('hyp-save').click();
    await expect(page.getByText('Hypothèses enregistrées')).toBeVisible();

    // Two natures with the same name are refused by the core.
    await page.getByTestId('hyp-tabs').getByText('Natures de séance').click();
    await page.getByTestId('hyp-natures-add').click();
    await natures.last().locator('input').first().fill('séminaire');
    await page.getByTestId('hyp-save').click();
    await expect(page.getByTestId('hyp-error')).toContainText('même nom');
    expect(errors).toEqual([]);
  });

  test('a budget created in the application, without workbook (v1.2)', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await open(page, '/pedagogy');
    // The demo holds a statistical budget: remove it first.
    await expect(page.getByTestId('pedagogy-create')).toHaveCount(0);
    await page.getByTestId('pedagogy-remove').click();
    await page.getByTestId('confirm-dialog').getByRole('button', { name: 'Retirer ce classeur' }).click();
    await page.getByTestId('pedagogy-create').click();
    await page.getByTestId('pedagogy-create-name').fill('Budget 2027 – Pôle Droit');
    await page.getByTestId('pedagogy-create-dialog').getByRole('button', { name: 'Créer' }).click();
    await expect(page.getByTestId('pedagogy-source')).toContainText('Budget 2027 – Pôle Droit');
    await expect(page.getByTestId('hyp-programs-empty')).toBeVisible();

    // Programme, curriculum line, cohort and grade entered by hand.
    await page.getByTestId('hyp-programs-add').click();
    await page.getByTestId('hyp-programs-add-dialog-input').fill('Droit');
    await page.getByTestId('hyp-programs-add-dialog').getByRole('button', { name: 'Valider' }).click();
    await expect(page.getByTestId('hyp-program-0')).toContainText('Droit');
    await page.getByTestId('hyp-tabs').getByText('Descriptifs').click();
    await page.getByTestId('hyp-curricula-new').click();
    await page.getByTestId('hyp-curricula-new-dialog-input').fill('Maquette 2027');
    await page.getByTestId('hyp-curricula-new-dialog').getByRole('button', { name: 'Valider' }).click();
    await page.getByLabel('Module — nouvelle ligne').fill('Droit civil');
    await page.getByTestId('hyp-line-0-cm').fill('30');
    await page.getByTestId('hyp-line-0-cm').blur();
    await page.getByTestId('hyp-tabs').getByText('Effectifs').click();
    await page.getByTestId('hyp-cohorts-add').click();
    await page.getByTestId('hyp-headcount-0').fill('120');
    await page.getByTestId('hyp-headcount-0').blur();
    await page.getByTestId('hyp-tabs').getByText('Taux horaires').click();
    await page.getByTestId('hyp-rates-add').click();
    await page.getByLabel('Grade — #1', { exact: true }).fill('Vacataire');
    await page.getByLabel('CM (MAD/h) — Vacataire').fill('500');
    await page.getByLabel('Poids Droit (%) — Vacataire').fill('100');
    await page.getByLabel('Poids Droit (%) — Vacataire').blur();
    await page.getByTestId('hyp-save').click();
    await expect(page.getByText('Hypothèses enregistrées')).toBeVisible();

    // The dashboard computes the budget of the new programme.
    await page.getByTestId('pedagogy-view').getByText('Tableau de bord').click();
    await expect(page.getByTestId('stat-programs').locator('tbody tr').first()).toContainText('Droit');
    await expect(page.getByTestId('stat-cohorts').locator('tbody tr')).toHaveCount(1);
    expect(errors).toEqual([]);
  });
});
