import { expect, test, type Page } from '@playwright/test';
import { createProject, fixture, open, settle } from './helpers';

/**
 * Captures of the French user guide (docs/GUIDE_UTILISATEUR.md, PLAN phase 9).
 * Run on demand only (GUIDE=1 pnpm guide:captures): the images are committed
 * under docs/guide/ and must not change on every test run.
 */
const DIR = '../docs/guide';

test.skip(!process.env.GUIDE, 'guide captures: GUIDE=1 only');
test.beforeEach(async ({ page }, info) => {
  test.skip(info.project.name !== 'desktop-1440', 'PC 1440 only');
  await page.emulateMedia({ reducedMotion: 'reduce' });
});

async function shot(page: Page, name: string, fullPage = false) {
  await settle(page);
  await page.screenshot({ path: `${DIR}/${name}.jpg`, type: 'jpeg', quality: 82, fullPage });
}

test('premiers pas : accueil, création, clé de récupération, assistant, connexion', async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto('/');
  await expect(page.getByTestId('welcome-demo')).toBeVisible();
  await shot(page, '01-accueil');
  await page.getByTestId('welcome-create').click();
  await page.getByTestId('create-holding').fill('Groupe Exemple');
  await shot(page, '02-nouveau-projet');
  await page.getByTestId('create-next').click();
  await page.getByTestId('create-name').fill('Administrateur');
  await page.getByTestId('create-password').fill('Budget-Atlas-2027!');
  await page.getByTestId('create-confirm').fill('Budget-Atlas-2027!');
  await page.getByTestId('create-submit').click();
  await expect(page.getByTestId('recovery-kept')).toBeVisible({ timeout: 60_000 });
  await shot(page, '03-cle-de-recuperation');
  await page.getByTestId('recovery-kept').check();
  await page.getByTestId('create-finish').click();
  await expect(page.getByTestId('setup-wizard')).toBeVisible();
  await page.getByTestId('setup-next').click();
  await page.getByTestId('setup-entity-code').fill('UNI');
  await page.getByTestId('setup-entity-name').fill('Université Exemple');
  await page.getByTestId('setup-entity-add').click();
  await expect(page.getByTestId('setup-existing')).toBeVisible();
  await shot(page, '04-assistant');

  await page.goto('/');
  await page.getByTestId('welcome-demo').click();
  await page.getByTestId('topbar-lock').click();
  await expect(page.getByTestId('login-user')).toBeVisible();
  await shot(page, '05-connexion');
});

test('import en 9 étapes', async ({ page }) => {
  test.setTimeout(90_000);
  await open(page, '/import');
  await shot(page, '06-import-fichier');
  await page.getByTestId('import-file-input').setInputFiles(fixture('budget_ua_med_mois_en_colonnes.xlsx'));
  await expect(page.getByTestId('import-next')).toBeEnabled();
  await page.getByTestId('import-next').click();
  await shot(page, '07-import-zone');
  for (let i = 0; i < 4; i += 1) await page.getByTestId('import-next').click();
  await expect(page.getByTestId('import-step-6')).toBeVisible();
  await shot(page, '08-import-correspondance');
  await page.getByTestId('import-next').click();
  await page.getByTestId('import-next').click();
  await expect(page.getByTestId('import-preview')).toBeVisible();
  await shot(page, '09-import-apercu');
});

for (const screen of [
  { name: '10-synthese', path: '/' },
  { name: '11-compte-de-resultat', path: '/pnl' },
  { name: '13-consolidation', path: '/consolidation' },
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
  { name: '14-analyse', path: '/analysis' },
  { name: '15-versions', path: '/versions' },
  { name: '16-cascade', path: '/bridge' },
  { name: '17-carte-de-chaleur', path: '/heatmap' },
  { name: '18-kpi', path: '/kpi' },
  { name: '19-pedagogie', path: '/pedagogy' },
  { name: '23-referentiels', path: '/settings/accounts' },
  { name: '24-utilisateurs', path: '/admin/users' },
  { name: '26-journal', path: '/admin/audit' },
]) {
  test(screen.name, async ({ page }) => {
    await open(page, screen.path);
    await shot(page, screen.name);
  });
}

test('provisions et relances', async ({ page }) => {
  await open(page, '/receivables');
  await page.getByTestId('rc-tabs').getByRole('radio', { name: 'Provisions' }).click();
  await expect(page.getByTestId('rc-grid')).toBeVisible();
  await shot(page, '13-comptes-clients-provisions');
  await page.getByTestId('rc-tabs').getByRole('radio', { name: 'Relances' }).click();
  await expect(page.getByTestId('rc-dunning')).toBeVisible();
  await shot(page, '13-comptes-clients-relances');
});

test('capitaux propres et flux IFRS', async ({ page }) => {
  await open(page, '/ifrs-statements');
  await page.getByTestId('is-tabs').getByRole('radio', { name: 'Capitaux propres' }).click();
  await expect(page.getByTestId('is-table-EQUITY')).toBeVisible();
  await shot(page, '13-etats-ifrs-capitaux-propres');
  await page.getByTestId('is-tabs').getByRole('radio', { name: 'Flux de trésorerie' }).click();
  await expect(page.getByTestId('is-table-FLOWS')).toBeVisible();
  await shot(page, '13-etats-ifrs-flux');
});

test('dépréciation IAS 36', async ({ page }) => {
  await open(page, '/ifrs');
  await page.getByTestId('ifrs-tabs').getByRole('radio', { name: 'Dépréciation' }).click();
  await expect(page.getByTestId('ifrs-imp-CC')).toBeVisible();
  await shot(page, '13-retraitements-ifrs-depreciation');
});

test('export des écrans de pilotage', async ({ page }) => {
  await open(page, '/treasury');
  await page.getByTestId('export-menu').click();
  await expect(page.getByTestId('export-xlsx')).toBeVisible();
  await shot(page, '65-export-tresorerie');
});

test('remontée jusqu’à la source', async ({ page }) => {
  await open(page, '/pnl');
  await page.locator('tr[data-row="A:6172"] td').nth(1).click();
  await shot(page, '12-remontee');
});

test('menu Exporter et partage', async ({ page }) => {
  await open(page, '/pnl');
  await page.getByTestId('export-menu').click();
  await expect(page.getByTestId('export-xlsx')).toBeVisible();
  await shot(page, '20-exporter');
  await page.keyboard.press('Escape');
  await page.getByTestId('share-menu').click();
  await page.getByTestId('share-add').click();
  await page.keyboard.press('Escape');
  await page.getByTestId('share-menu').click();
  await page.getByTestId('share-create').click();
  await page.getByTestId('share-title').fill('Revue mensuelle');
  await shot(page, '21-partage');
  await page.keyboard.press('Escape');
  await page.goto('/#/shares');
  await expect(page.locator('main h1')).toBeVisible();
  await shot(page, '22-partages-actifs');
});

test('indicateur de sauvegarde', async ({ page }) => {
  // The browser demo has no backups: a stand-in plays the desktop side.
  await page.addInitScript(() => {
    const status = { lastAt: Math.floor(Date.now() / 1000) - 150, pending: false, folderAvailable: true };
    (window as unknown as Record<string, unknown>).__CONSOLIDA_E2E__ = {
      backupStatus: () => status,
      rpc: () => undefined,
    };
  });
  await page.setViewportSize({ width: 1800, height: 900 });
  await open(page, '/');
  const indicator = page.getByTestId('save-indicator');
  await indicator.focus();
  await expect(page.getByText('Chaque modification est enregistrée aussitôt').first()).toBeVisible();
  await settle(page);
  await page.screenshot({
    path: `${DIR}/27-indicateur-sauvegarde.jpg`,
    type: 'jpeg',
    quality: 82,
    clip: { x: 900, y: 0, width: 900, height: 200 },
  });
});

test('écran vide d’un projet neuf', async ({ page }) => {
  test.setTimeout(120_000);
  await createProject(page, 'Groupe Exemple');
  await page.getByRole('button', { name: "Ignorer l'assistant" }).click();
  await page.goto('/#/consolidation');
  await expect(page.getByTestId('empty-action-versions')).toBeVisible();
  await settle(page);
  await page.screenshot({
    path: `${DIR}/28-ecran-vide.jpg`,
    type: 'jpeg',
    quality: 82,
    clip: { x: 0, y: 0, width: 1440, height: 640 },
  });
});
