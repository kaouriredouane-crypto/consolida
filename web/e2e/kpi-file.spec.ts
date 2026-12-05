import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { open, signInAs } from './helpers';

/** v0.8.2 acceptance: assisted search in the system browser, KPI file in JSON (EX-K04). */

/** Records the URLs given to window.open instead of opening tabs. */
async function captureOpened(page: Page) {
  await page.addInitScript(() => {
    const w = window as unknown as { opened: string[] };
    w.opened = [];
    window.open = (url?: string | URL) => {
      w.opened.push(String(url));
      return null;
    };
  });
}

function kpiFile(label: string) {
  return {
    format: 'consolida-kpi',
    version: 1,
    groups: [{ code: 'TEACHERS', labelFr: 'Enseignants', labelEn: 'Teachers', members: ['6171'] }],
    kpis: [
      {
        code: 'TEACHERS_STUDENT',
        labelFr: label,
        labelEn: 'Teachers per student',
        sector: 'HIGHER_EDUCATION',
        unit: 'MONEY_PER_UNIT',
        per: 'STUDENT',
        direction: 'DOWN',
        formula: 'SAFE_DIV(GRP("TEACHERS"), AVG(DRV("STUDENTS")))',
        readingFr: '',
        readingEn: '',
      },
      {
        code: 'BROKEN',
        labelFr: 'Formule fausse',
        labelEn: 'Broken formula',
        sector: 'ALL',
        unit: 'PERCENT',
        per: null,
        direction: 'UP',
        formula: 'FAM("NOPE")',
      },
    ],
  };
}

async function importFile(page: Page, content: unknown) {
  await page.getByTestId('kpi-import-input').setInputFiles({
    name: 'kpi.json',
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(content)),
  });
  return page.getByTestId('kpi-import-panel');
}

test.describe('Recherche assistée et fichier de KPI', () => {
  test('the consent window opens prepared Google searches and the app sends nothing itself', async ({
    page,
  }) => {
    const external: string[] = [];
    page.on('request', (r) => {
      const host = new URL(r.url()).hostname;
      if (!['localhost', '127.0.0.1'].includes(host) && !r.url().startsWith('data:')) external.push(r.url());
    });
    await captureOpened(page);
    await open(page, '/kpi');
    await page.getByTestId('kpi-research').click();
    const panel = page.getByTestId('kpi-research-panel');
    await expect(panel.getByTestId('kpi-research-consent')).toContainText(
      "Aucune donnée de Consolida n'est transmise",
    );
    await expect(panel.getByTestId('kpi-research-list')).toContainText(
      'KPI reporting Big Four enseignement supérieur',
    );
    await panel.getByTestId('kpi-research-open').first().click();
    await panel.getByTestId('kpi-research-sector').selectOption('HEALTH');
    await expect(panel.getByTestId('kpi-research-list')).toContainText(
      'healthcare clinic KPI reporting Big Four',
    );
    await panel.getByTestId('kpi-research-open').nth(1).click();
    const opened = () => page.evaluate(() => (window as unknown as { opened: string[] }).opened);
    await expect
      .poll(opened)
      .toEqual([
        'https://www.google.com/search?q=KPI+reporting+Big+Four+enseignement+sup%C3%A9rieur',
        'https://www.google.com/search?q=healthcare+clinic+KPI+reporting+Big+Four',
      ]);
    // The blank model downloads from the same window.
    const download = page.waitForEvent('download');
    await panel.getByTestId('kpi-template').click();
    const file = await download;
    expect(file.suggestedFilename()).toBe('consolida-kpi-modele.json');
    const model = JSON.parse(readFileSync((await file.path()) ?? '', 'utf8')) as { format: string };
    expect(model.format).toBe('consolida-kpi');
    expect(external).toEqual([]);
  });

  test('imports a KPI file after the preview, then replaces a different KPI only when ticked', async ({
    page,
    isMobile,
  }) => {
    test.skip(isMobile, 'parcours de saisie testé sur PC');
    await open(page, '/settings/kpi');
    let panel = await importFile(page, kpiFile('Coût enseignant par étudiant'));
    const statuses = panel.getByTestId('kpi-import-status');
    await expect(statuses).toHaveText(['Nouveau', 'Nouveau', 'Invalide']);
    await expect(panel).toContainText('Famille inconnue : NOPE');
    await panel.getByTestId('kpi-import-apply').click();
    await expect(page.getByTestId('kpi-import-panel')).toHaveCount(0);
    await expect(page.getByTestId('customKpis-table')).toContainText('Coût enseignant par étudiant');
    await expect(page.getByTestId('kpiGroups-table')).toContainText('TEACHERS');

    // The same KPI with another name: kept unless ticked.
    panel = await importFile(page, kpiFile('Coût des enseignants par étudiant'));
    await expect(panel.getByTestId('kpi-import-status')).toHaveText(['Identique', 'Différent', 'Invalide']);
    await expect(panel.getByTestId('kpi-import-apply')).toBeDisabled();
    await panel.getByTestId('kpi-import-replace').check();
    await panel.getByTestId('kpi-import-apply').click();
    await expect(page.getByTestId('customKpis-table')).toContainText('Coût des enseignants par étudiant');

    // The export gives the KPI and the group it reads.
    const download = page.waitForEvent('download');
    await page.getByTestId('kpi-export').click();
    const exported = JSON.parse(readFileSync((await (await download).path()) ?? '', 'utf8')) as {
      kpis: { code: string }[];
      groups: { code: string }[];
    };
    expect(exported.kpis.map((k) => k.code)).toEqual(['TEACHERS_STUDENT']);
    expect(exported.groups.map((g) => g.code)).toEqual(['TEACHERS']);

    // A file that is not a KPI file is refused before anything is written.
    panel = await importFile(page, { format: 'autre', version: 1 });
    await expect(panel.getByTestId('kpi-import-error')).toContainText("n'est pas un fichier de KPI");
  });

  test('an entity controller can search and download the model but not import', async ({
    page,
    isMobile,
  }) => {
    test.skip(isMobile, 'the lock button is on wider screens');
    await captureOpened(page);
    await open(page, '/kpi');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/kpi');
    await page.getByTestId('kpi-research').click();
    await expect(page.getByTestId('kpi-research-panel').getByTestId('kpi-template')).toBeVisible();
    await expect(page.getByTestId('kpi-research-panel')).not.toContainText('Importer dans Paramètres');
    await page.goto('/#/settings/kpi');
    await expect(page.getByTestId('settings-readonly')).toBeVisible();
    await expect(page.getByTestId('kpi-import')).toHaveCount(0);
  });
});
