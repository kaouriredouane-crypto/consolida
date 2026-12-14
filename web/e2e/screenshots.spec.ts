import { expect, test } from '@playwright/test';
import { createProject, fixture, open, settle } from './helpers';

/**
 * Captures of the 6 mock-up screens (DESIGN §7), light and dark, attached
 * to the Release. After the owner's validation they become the Playwright
 * references (web/e2e/__screenshots__/reference/).
 */
const DIR = 'e2e/__screenshots__/current';

const desktopScreens = [
  { name: '1-synthese', path: '/' },
  { name: '1-synthese-remontee', path: '/', kpiDrill: true },
  { name: '3-compte-de-resultat', path: '/pnl', drill: true },
  { name: '3-compte-de-resultat-export', path: '/pnl', exportMenu: true },
  { name: '4-budget-pedagogique', path: '/pedagogy' },
  { name: '4-budget-pedagogique-nominatif', path: '/pedagogy', nominal: true },
  { name: '4-budget-pedagogique-pilotage', path: '/pedagogy', steering: true },
  { name: '4-budget-pedagogique-passerelle', path: '/pedagogy', gateway: true },
  { name: '4-budget-pedagogique-hypotheses', path: '/pedagogy', hypotheses: true },
  { name: '4-budget-pedagogique-descriptifs', path: '/pedagogy', curricula: true },
  { name: '6-budget-global', path: '/global-budget' },
  { name: '6-repartition-analytique', path: '/analytic' },
  { name: '5-structure', path: '/structure' },
  { name: '7-charte', path: '/styleguide' },
  { name: '10-referentiels-holding', path: '/settings' },
  { name: '10-referentiels-versions', path: '/settings/versions' },
  { name: '10-referentiels-plan-de-postes', path: '/settings/accounts' },
  { name: '10-referentiels-correspondances', path: '/settings/mapping' },
  { name: '10-referentiels-repartition', path: '/settings/allocation' },
  { name: '10-referentiels-axes', path: '/settings/axes' },
  { name: '10-referentiels-kpi', path: '/settings/kpi' },
  { name: '12-consolidation', path: '/consolidation' },
  { name: '12-balance-consolidee', path: '/balance' },
  { name: '13-etats-cgnc', path: '/statements' },
  { name: '13-consolidation-statutaire', path: '/statutory' },
  { name: '13-retraitements-ifrs', path: '/ifrs' },
  { name: '13-etats-ifrs', path: '/ifrs-statements' },
  { name: '13-tableau-de-bord-consolide', path: '/cgnc-dashboard' },
  { name: '13-tresorerie', path: '/treasury' },
  { name: '13-plan-de-tresorerie', path: '/treasury-plan' },
  { name: '13-immobilisations', path: '/assets' },
  { name: '13-investissements', path: '/investments' },
  { name: '13-comptes-clients', path: '/receivables' },
  { name: '13-comptes-clients-provisions', path: '/receivables', tab: 'Provisions' },
  { name: '13-comptes-clients-relances', path: '/receivables', tab: 'Relances' },
  { name: '13-analyse', path: '/analysis' },
  { name: '14-versions', path: '/versions' },
  { name: '15-cascade', path: '/bridge' },
  { name: '16-carte-de-chaleur', path: '/heatmap' },
  { name: '17-tendances', path: '/trends' },
  { name: '18-axes', path: '/axes' },
  { name: '19-controles', path: '/controls' },
  { name: '20-kpi-sectoriels', path: '/kpi' },
  { name: '21-reporting-par-poste', path: '/lines?l=F:EXTERNAL' },
  { name: '22-constructeur-de-vues', path: '/views' },
];

for (const theme of ['light', 'dark'] as const) {
  test.describe(`captures — ${theme}`, () => {
    test.beforeEach(async ({ page }) => {
      await page.emulateMedia({ reducedMotion: 'reduce' });
    });

    for (const screen of desktopScreens) {
      test(screen.name, async ({ page, isMobile }, info) => {
        test.skip(isMobile, 'desktop screens');
        await open(page, screen.path, theme);
        if (screen.tab) await page.getByTestId('rc-tabs').getByRole('radio', { name: screen.tab }).click();
        if (screen.drill) await page.locator('tr[data-row="A:6172"] td').nth(1).click();
        if (screen.nominal) {
          await page.getByTestId('pedagogy-method').getByRole('radio').nth(1).click();
          await expect(page.getByTestId('nom-compare')).toBeVisible();
        }
        if (screen.hypotheses) {
          await page.getByTestId('pedagogy-method').getByRole('radio').nth(1).click();
          await page.getByTestId('pedagogy-view').getByRole('radio').nth(2).click();
          await page.getByTestId('hyp-tabs').getByRole('radio', { name: 'Affectations' }).click();
          await expect(page.getByTestId('hyp-assignments')).toBeVisible();
        }
        if (screen.curricula) {
          await page.getByTestId('pedagogy-view').getByRole('radio').nth(2).click();
          await page.getByTestId('hyp-tabs').getByRole('radio', { name: 'Descriptifs' }).click();
          await expect(page.getByTestId('hyp-curriculum-lines')).toBeVisible();
        }
        if (screen.steering) {
          await page.getByTestId('pedagogy-view').getByRole('radio').nth(1).click();
          await expect(page.getByTestId('steering-programs')).toBeVisible();
        }
        if (screen.gateway) {
          await page.getByTestId('pedagogy-view').getByRole('radio').nth(3).click();
          await expect(page.getByTestId('gateway-preview')).toBeVisible();
        }
        if (screen.exportMenu) {
          await page.getByTestId('export-menu').click();
          await expect(page.getByTestId('export-xlsx')).toBeVisible();
        }
        if (screen.kpiDrill) {
          await page.getByTestId('kpi-grid').getByTestId('kpi-details').first().click();
          await page.getByTestId('drill-child').first().click();
          await expect(page.getByTestId('drill-line').first()).toBeVisible();
        }
        await settle(page);
        await page.screenshot({
          path: `${DIR}/${screen.name}-${info.project.name}-${theme}.png`,
          fullPage: !screen.drill && !screen.kpiDrill && !screen.exportMenu,
        });
      });
    }

    test('8-acces', async ({ page, isMobile }, info) => {
      test.skip(isMobile, 'desktop screens');
      await page.addInitScript((t) => localStorage.setItem('consolida.theme', t), theme);
      await page.goto('/');
      await settle(page);
      await page.screenshot({ path: `${DIR}/8-accueil-${info.project.name}-${theme}.png` });
      await page.getByTestId('welcome-demo').click();
      await page.getByTestId('topbar-lock').click();
      await settle(page);
      await page.screenshot({ path: `${DIR}/8-connexion-${info.project.name}-${theme}.png` });
    });

    for (const admin of [
      { name: '9-utilisateurs', path: '/admin/users' },
      { name: '9-journal', path: '/admin/audit' },
    ]) {
      test(admin.name, async ({ page, isMobile }, info) => {
        test.skip(isMobile, 'desktop screens');
        await open(page, '/', theme);
        await page.goto(`/#${admin.path}`);
        await expect(page.locator('main h1')).toBeVisible();
        await settle(page);
        await page.screenshot({
          path: `${DIR}/${admin.name}-${info.project.name}-${theme}.png`,
          fullPage: true,
        });
      });
    }

    test('2-import', async ({ page, isMobile }, info) => {
      test.skip(isMobile, 'desktop screens');
      test.setTimeout(150_000);
      await open(page, '/import', theme);
      await page
        .getByTestId('import-file-input')
        .setInputFiles(fixture('budget_ua_med_mois_en_colonnes.xlsx'));
      await expect(page.getByTestId('import-file-card')).toBeVisible();
      await expect(page.getByTestId('import-next')).toBeEnabled();
      await page.getByTestId('import-next').click();
      await settle(page);
      await page.screenshot({
        path: `${DIR}/2-import-etape2-${info.project.name}-${theme}.png`,
        fullPage: true,
      });
      for (let i = 0; i < 4; i += 1) await page.getByTestId('import-next').click();
      await expect(page.getByTestId('import-step-6')).toBeVisible();
      await settle(page);
      await page.screenshot({
        path: `${DIR}/2-import-etape6-${info.project.name}-${theme}.png`,
        fullPage: true,
      });
      await page.getByTestId('import-next').click();
      await page.getByTestId('import-next').click();
      await expect(page.getByTestId('import-preview')).toBeVisible();
      await settle(page);
      await page.screenshot({
        path: `${DIR}/2-import-etape8-${info.project.name}-${theme}.png`,
        fullPage: true,
      });
    });

    test('2-import-taux', async ({ page }, info) => {
      test.setTimeout(60_000);
      await open(page, '/import', theme);
      const radio = page.getByTestId('import-kind-RATES');
      await radio.click({ force: true });
      await expect(radio).toBeChecked();
      await page.getByTestId('import-file-input').setInputFiles(fixture('taux_de_change_2026_2027.csv'));
      await expect(page.getByTestId('table-counters')).toBeVisible();
      await settle(page);
      await page.screenshot({
        path: `${DIR}/2-import-taux-${info.project.name}-${theme}.png`,
        fullPage: true,
      });
    });

    test('11-assistant', async ({ page, isMobile }, info) => {
      test.skip(isMobile, 'desktop screens');
      test.setTimeout(120_000);
      await page.addInitScript((t) => localStorage.setItem('consolida.theme', t), theme);
      await createProject(page, 'Groupe Exemple');
      await page.getByTestId('setup-next').click();
      await page.getByTestId('setup-entity-code').fill('UNI');
      await page.getByTestId('setup-entity-name').fill('Université Exemple');
      await page.getByTestId('setup-entity-add').click();
      await expect(page.getByTestId('setup-existing')).toBeVisible();
      await settle(page);
      await page.screenshot({ path: `${DIR}/11-assistant-${info.project.name}-${theme}.png` });
    });

    test('12-mobile-consolidation', async ({ page, isMobile }, info) => {
      test.skip(!isMobile, 'mobile screen');
      await open(page, '/consolidation', theme);
      await settle(page);
      await page.screenshot({
        path: `${DIR}/12-mobile-consolidation-${info.project.name}-${theme}.png`,
        fullPage: true,
      });
    });

    for (const screen of [
      { name: '4-mobile-budget-pedagogique', path: '/pedagogy' },
      { name: '6-mobile-budget-global', path: '/global-budget' },
      { name: '6-mobile-repartition', path: '/analytic' },
      { name: '12-mobile-balance', path: '/balance' },
      { name: '13-mobile-etats-cgnc', path: '/statements' },
      { name: '13-mobile-consolidation-statutaire', path: '/statutory' },
      { name: '13-mobile-retraitements-ifrs', path: '/ifrs' },
      { name: '13-mobile-etats-ifrs', path: '/ifrs-statements' },
      { name: '13-mobile-tableau-de-bord-consolide', path: '/cgnc-dashboard' },
      { name: '13-mobile-tresorerie', path: '/treasury' },
      { name: '13-mobile-plan-de-tresorerie', path: '/treasury-plan' },
      { name: '13-mobile-immobilisations', path: '/assets' },
      { name: '13-mobile-investissements', path: '/investments' },
      { name: '13-mobile-comptes-clients', path: '/receivables' },
      { name: '13-mobile-analyse', path: '/analysis' },
      { name: '14-mobile-versions', path: '/versions' },
      { name: '15-mobile-cascade', path: '/bridge' },
      { name: '16-mobile-carte-de-chaleur', path: '/heatmap' },
      { name: '17-mobile-tendances', path: '/trends' },
      { name: '18-mobile-axes', path: '/axes' },
      { name: '19-mobile-controles', path: '/controls' },
      { name: '20-mobile-kpi-sectoriels', path: '/kpi' },
      { name: '21-mobile-reporting-par-poste', path: '/lines?l=F:EXTERNAL' },
      { name: '22-mobile-constructeur-de-vues', path: '/views' },
    ]) {
      test(screen.name, async ({ page, isMobile }, info) => {
        test.skip(!isMobile, 'mobile screen');
        await open(page, screen.path, theme);
        await settle(page);
        await page.screenshot({
          path: `${DIR}/${screen.name}-${info.project.name}-${theme}.png`,
          fullPage: true,
        });
      });
    }

    test('4-mobile-pilotage', async ({ page, isMobile }, info) => {
      test.skip(!isMobile, 'mobile screen');
      await open(page, '/pedagogy', theme);
      await page.getByTestId('pedagogy-view').getByRole('radio').nth(1).click();
      await expect(page.getByTestId('steering-programs')).toBeVisible();
      await settle(page);
      await page.screenshot({
        path: `${DIR}/4-mobile-pilotage-${info.project.name}-${theme}.png`,
        fullPage: true,
      });
    });

    test('4-mobile-passerelle', async ({ page, isMobile }, info) => {
      test.skip(!isMobile, 'mobile screen');
      await open(page, '/pedagogy', theme);
      await page.getByTestId('pedagogy-view').getByRole('radio').nth(3).click();
      await expect(page.getByTestId('gateway-preview')).toBeVisible();
      await settle(page);
      await page.screenshot({
        path: `${DIR}/4-mobile-passerelle-${info.project.name}-${theme}.png`,
        fullPage: true,
      });
    });

    test('10-mobile-referentiels', async ({ page, isMobile }, info) => {
      test.skip(!isMobile, 'mobile screen');
      await open(page, '/settings/accounts', theme);
      await settle(page);
      await page.screenshot({ path: `${DIR}/10-mobile-referentiels-${info.project.name}-${theme}.png` });
    });

    test('6-mobile', async ({ page, isMobile }, info) => {
      test.skip(!isMobile, 'mobile screen');
      await open(page, '/', theme);
      await settle(page);
      await page.screenshot({ path: `${DIR}/6-mobile-synthese-${info.project.name}-${theme}.png` });
      await page.locator('#waterfall').scrollIntoViewIfNeeded();
      await settle(page);
      await page.screenshot({ path: `${DIR}/6-mobile-cascade-${info.project.name}-${theme}.png` });
    });
  });
}

/**
 * Examples of the exports of the demo project (phase 6 acceptance): the PDF
 * report, the PowerPoint deck and the Excel workbook of the summary, of the
 * bridge and of the income statement, attached
 * to the Release; the workflow renders previews of the PDF pages.
 */
test('23-exemples-exports', async ({ page }, info) => {
  test.skip(info.project.name !== 'desktop-1440', 'one set of files');
  test.setTimeout(150_000);
  for (const [path, name] of [
    ['/', 'synthese'],
    ['/bridge', 'cascade'],
    ['/pnl', 'compte-de-resultat'],
  ] as const) {
    await open(page, path);
    for (const format of ['pdf', 'pptx', 'xlsx'] as const) {
      await page.getByTestId('export-menu').click();
      const download = page.waitForEvent('download');
      await page.getByTestId(`export-${format}`).click();
      await (await download).saveAs(`${DIR}/exemple-${name}.${format}`);
    }
  }
});
