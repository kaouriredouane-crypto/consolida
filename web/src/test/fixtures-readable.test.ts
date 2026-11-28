import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import * as XLSX from 'xlsx';

// Phase 0: the reference workbooks open with SheetJS and contain the tabs the
// pedagogy engine will reverse-engineer in phase 5 (fixtures/README.md).
const fixture = (name: string) =>
  readFileSync(fileURLToPath(new URL(`../../../fixtures/pedagogique/${name}`, import.meta.url)));

describe('pedagogy fixtures are readable with SheetJS', () => {
  it('opens the statistical model (Santé)', () => {
    const wb = XLSX.read(fixture('Budget_Pedagogique_PoleSante_ANONYMISE.xlsx'), { type: 'buffer' });
    for (const sheet of [
      '01_Paramètres',
      '02_Hypothèses',
      '03_Maquettes',
      '04_Effectifs',
      '05_Moteur',
      '06_Synthèse',
    ]) {
      expect(wb.SheetNames.map((s) => s.normalize('NFC'))).toContain(sheet.normalize('NFC'));
    }
  });

  it('opens the nominative model (Architecture)', () => {
    const wb = XLSX.read(fixture('Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx'), { type: 'buffer' });
    for (const sheet of [
      'PARAMETRES',
      'MAQUETTE',
      'GROUPES',
      'VOLUME',
      'VALEUR',
      'PERMANENTS',
      'DASHBOARD',
    ]) {
      expect(wb.SheetNames).toContain(sheet);
    }
  });

  it('never evaluates formulas: cached values only', () => {
    const wb = XLSX.read(fixture('Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx'), {
      type: 'buffer',
      cellFormula: false,
    });
    const sheet = wb.Sheets['DASHBOARD'];
    expect(sheet).toBeDefined();
  });

  it('has expected results with the documented tolerances', () => {
    const expected = JSON.parse(
      readFileSync(
        fileURLToPath(new URL('../../../fixtures/pedagogique/expected_results.json', import.meta.url)),
        'utf8',
      ),
    ) as Record<string, unknown>;
    expect(Object.keys(expected)).toEqual(
      expect.arrayContaining(['pole_sante', 'pole_architecture', 'tolerances']),
    );
  });
});
