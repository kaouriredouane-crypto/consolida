import { expect, test, type Page } from '@playwright/test';
import { open, signInAs } from './helpers';

/** `(1 234 567,89)` → -123456789 cents; whole amounts → cents too. */
function toCents(text: string): number {
  const negative = text.includes('(');
  const clean = text.replace(/[()\sMAD\u00a0\u202f]/g, '');
  const [whole = '0', decimals = '00'] = clean.split(',');
  const cents = Number(whole.replace(/\./g, '')) * 100 + Number(decimals.padEnd(2, '0').slice(0, 2));
  return negative ? -cents : cents;
}

async function kpiDetails(page: Page, isMobile: boolean, index: number) {
  const grid = page.getByTestId(isMobile ? 'kpi-carousel' : 'kpi-grid');
  await grid.getByTestId('kpi-details').nth(index).click();
}

test.describe('Synthèse (D01) sur le moteur', () => {
  test('generated title, 6 cards, bridge, top variances and source line', async ({ page, isMobile }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    page.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
    await open(page, '/');
    await expect(page.getByTestId('headline')).toContainText(
      'Le résultat net dépasse la version Budget initial 2027',
    );
    await expect(page.getByTestId('headline-origin')).toHaveText('Titre généré à partir des chiffres');
    await expect(page.getByTestId(isMobile ? 'kpi-carousel' : 'kpi-grid').locator('article')).toHaveCount(6);
    await expect(page.getByTestId('top-unfavorable').locator('tbody tr')).toHaveCount(5);
    await expect(page.getByTestId('top-favorable').locator('tbody tr')).toHaveCount(5);
    await expect(page.getByTestId('summary-source')).toHaveText(
      /^Source : Consolida, versions Budget initial 2027 et Réalisé 2027, lots n° 1 à 2, extraction du \d{2}\/\d{2}\/\d{4}$/,
    );
    await page.getByTestId('waterfall-switch').getByRole('radio', { name: 'Par entité' }).click();
    await expect(
      page.getByTestId('waterfall-switch').getByRole('radio', { name: 'Par entité' }),
    ).toHaveAttribute('aria-checked', 'true');
    expect(errors).toEqual([]);
  });

  test('a card drills down to the imported line, with a breadcrumb', async ({ page, isMobile }) => {
    await open(page, '/');
    await kpiDetails(page, isMobile, 0); // Chiffre d'affaires
    const panel = page.getByTestId('drill-navigator');
    await expect(page.getByTestId('drill-breadcrumb')).toHaveText("Chiffre d'affaires");
    await panel.getByTestId('drill-child').filter({ hasText: '7111' }).click();
    await expect(page.getByTestId('drill-breadcrumb').locator('li')).toHaveCount(2);
    await panel.getByTestId('drill-child').first().click(); // an entity
    await panel.getByTestId('drill-child').first().click(); // a BU
    await expect(page.getByTestId('drill-breadcrumb').locator('li')).toHaveCount(4);
    const line = panel.getByTestId('drill-line').first();
    await expect(line).toContainText(/Lot n° \d+, ligne \d+/);
    await expect(panel.getByTestId('drill-batch').first()).toContainText('importé par');
    // The source lines add up to the figure (CLAUDE.md §6.8).
    await expect(page.getByTestId('drill-total')).toHaveText(
      await page.getByTestId('drill-value').innerText(),
    );
    await page.getByTestId('drill-back').click();
    await expect(page.getByTestId('drill-breadcrumb').locator('li')).toHaveCount(3);
    await page.keyboard.press('Escape');
    await expect(panel).toHaveCount(0);
  });

  test('a top variance opens its account × entity lines', async ({ page }) => {
    await open(page, '/');
    await page.getByTestId('top-unfavorable-row').first().click();
    // Family › account › entity.
    await expect(page.getByTestId('drill-breadcrumb').locator('li')).toHaveCount(3);
    await expect(page.getByTestId('drill-total')).toHaveText(
      await page.getByTestId('drill-value').innerText(),
    );
  });
});

test.describe('Compte de résultat (D02) sur le moteur', () => {
  test.skip(({ isMobile }) => isMobile, 'desktop table');

  test('the net result of the card equals the one of the statement', async ({ page }) => {
    await open(page, '/');
    const card = page.getByTestId('kpi-grid').locator('article').nth(3); // Résultat net
    const exact = toCents((await card.locator('p').first().getAttribute('title')) ?? '');
    await open(page, '/pnl?unit=MAD');
    const net = page.locator('tr[data-row="S:NET_RESULT"] td').nth(1);
    await expect(net).not.toHaveText('');
    expect(Math.abs(toCents(await net.innerText()) - exact)).toBeLessThanOrEqual(50);
  });

  test('isolates the reciprocity gap in consolidation only', async ({ page }) => {
    await open(page, '/pnl');
    const gap = page.locator('tr[data-row="SYS:IC_DIFF"]');
    await expect(gap).toBeVisible();
    const net = page.locator('tr[data-row="S:NET_RESULT"] td').nth(1);
    const consolidatedNet = await net.innerText();
    await page.getByTestId('filters-open').click();
    await page.getByTestId('filters-panel').getByRole('radio', { name: 'Agrégation' }).click();
    await expect(page).toHaveURL(/mode=agg/);
    await expect(gap).toHaveCount(0);
    // Eliminations never change the result (invariant 3).
    await expect(net).toHaveText(consolidatedNet);
    await expect(page.getByTestId('coverage')).toContainText('7 BU sur 9');
  });

  test('shows N-1 and landing, and drills from a cell', async ({ page }) => {
    await open(page, '/pnl');
    const header = page.getByTestId('financial-table').locator('thead');
    await expect(header).toContainText('N-1 (R2026)');
    await expect(header).toContainText('Atterrissage');
    await page.locator('tr[data-row="F:PERSONNEL"] td').nth(0).click();
    await expect(page.getByTestId('drill-source').getByRole('radio', { checked: true })).toHaveText('B2027');
    await expect(page.getByTestId('drill-children').locator('li')).toHaveCount(4);
    await expect(page.getByTestId('drill-total')).toHaveText(
      await page.getByTestId('drill-value').locator('..').locator('..').locator('dd').nth(1).innerText(),
    );
  });

  test('expands rows down to the BU level with the keyboard', async ({ page }) => {
    await open(page, '/pnl');
    await page.getByRole('button', { name: /Déplier 6172/ }).press('Enter');
    await expect(page.locator('tr[data-row="A:6172:E:CC"]')).toBeVisible();
  });
});

test.describe('Filtres communs (EX-D00)', () => {
  test('the address carries the filters, and the filters survive a reload', async ({ page, isMobile }) => {
    await open(page, '/');
    if (isMobile) {
      await page.getByTestId('filters-open').click();
    } else {
      await page.getByTestId('chip-period').click();
    }
    await page.getByTestId('filter-period-kind').getByRole('radio', { name: 'Mois' }).click();
    await expect(page).toHaveURL(/per=MONTH/);
    await page.getByTestId('filter-month').fill('2026-12');
    await expect(page).toHaveURL(/m=2026-12/);
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('headline')).toBeVisible();
    // The browser demo keeps the project in memory: a reload reopens it,
    // with the filters of the address.
    const url = new URL(page.url());
    await open(page, url.hash.slice(1));
    await expect(page).toHaveURL(/per=MONTH/);
    await expect(page.getByTestId('headline')).toBeVisible();
    await expect(page.locator('main')).toContainText('Mois · déc. 26');
  });

  test('an address opens the statement on the chosen filters', async ({ page, isMobile }) => {
    test.skip(isMobile, 'chips hidden on phones');
    await open(page, '/pnl?per=YEAR&cmp=R2027&ref=B2027&n1=-');
    await expect(page.getByTestId('chip-period')).toContainText('Exercice');
    await expect(page.getByTestId('financial-table').locator('thead')).not.toContainText('N-1');
    await page.getByTestId('filters-open').click();
    await page.getByTestId('filters-reset').click();
    await expect(page).not.toHaveURL(/per=YEAR/);
  });
});

test.describe('Comparaison de deux exercices', () => {
  test('a reference of another year is read on its own fiscal year, or on the same months', async ({
    page,
  }) => {
    await open(page, '/pnl?cmp=R2027&ref=R2026&n1=-');
    const revenue = page.locator('tr[data-row="F:REVENUE"] td').nth(0);
    await expect(revenue).not.toHaveText(/^[—0\s]*$/);
    const aligned = toCents(await revenue.innerText());
    expect(aligned).not.toBe(0);
    // The filters offer the choice, with the months of the reference.
    await page.getByTestId('filters-open').click();
    await expect(page.getByTestId('filter-align-help')).toContainText('R2026 est lu sur');
    await page.getByTestId('filter-align').getByRole('radio', { name: 'Mêmes mois' }).click();
    await expect(page).toHaveURL(/al=cal/);
    await page.keyboard.press('Escape');
    // R2026 has nothing on the months of 2027.
    await expect(revenue).toHaveText(/^[—0\s]*$/);
  });
});

test.describe('Titres-messages et rôles', () => {
  test.skip(({ isMobile }) => isMobile, 'the lock button is on wider screens');

  test('a group controller edits the title, it is kept, then restored', async ({ page }) => {
    await open(page, '/');
    const generated = await page.getByTestId('headline').innerText();
    await page.getByTestId('headline-edit').click();
    await page.getByTestId('headline-input').fill('Un trimestre solide, porté par la santé');
    await page.getByTestId('headline-save').click();
    await expect(page.getByTestId('headline')).toHaveText('Un trimestre solide, porté par la santé');
    await expect(page.getByTestId('headline-origin')).toContainText('Titre modifié par');
    // Another period: the generated title of that period.
    await page.goto('/#/?per=YEAR');
    await expect(page.getByTestId('headline')).not.toHaveText('Un trimestre solide, porté par la santé');
    await page.goto('/#/');
    await expect(page.getByTestId('headline')).toHaveText('Un trimestre solide, porté par la santé');
    await page.getByTestId('headline-restore').click();
    await expect(page.getByTestId('headline')).toHaveText(generated);
  });

  test('the management reads the dashboards without editing titles', async ({ page }) => {
    await open(page, '/');
    await signInAs(page, 'direction');
    await page.goto('/#/');
    await expect(page.getByTestId('headline')).toBeVisible();
    await expect(page.getByTestId('headline-edit')).toHaveCount(0);
  });

  test('an entity controller sees the dashboards of their scope only', async ({ page }) => {
    await open(page, '/');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/');
    await expect(page.getByTestId('headline')).toBeVisible();
    await expect(page.getByTestId('headline-edit')).toHaveCount(0);
    await expect(page.getByTestId('headline')).not.toContainText('Clinique');
  });
});
