import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { beforeAll, describe, expect, it } from 'vitest';
import type { DemoSnapshot } from '@/backend';
import { demoSnapshot, initSync } from '@/wasm/pkg/consolida_core';
import en from './en.json';
import fr from './fr.json';

type Tree = { [k: string]: string | Tree };
const has = (tree: Tree, key: string) =>
  typeof key
    .split('.')
    .reduce<Tree | string | undefined>((n, p) => (typeof n === 'object' ? n[p] : undefined), tree) ===
  'string';

let snapshot: DemoSnapshot;
beforeAll(() => {
  initSync({
    module: readFileSync(fileURLToPath(new URL('../wasm/pkg/consolida_core_bg.wasm', import.meta.url))),
  });
  snapshot = JSON.parse(demoSnapshot()) as DemoSnapshot;
});

/** Every code returned by the core has a label in both languages. */
describe('labels of the codes returned by the core', () => {
  it('covers accounts, families, subtotals, KPIs, steps and messages', () => {
    const keys = new Set<string>();
    const rows = [...snapshot.pnl.aggregated, ...snapshot.pnl.consolidated];
    for (const r of rows) {
      if (r.kind === 'ACCOUNT') keys.add(`accounts.${r.code}`);
      if (r.kind === 'FAMILY') keys.add(`families.${r.code}`);
      if (r.kind === 'SUBTOTAL') keys.add(`subtotals.${r.code}`);
      if (r.kind === 'SYSTEM') keys.add(`system.${r.code}`);
    }
    snapshot.summary.kpis.forEach((k) => keys.add(`kpis.${k.code}`));
    snapshot.summary.keyMessages.forEach((m) => keys.add(m.message.key));
    keys.add(snapshot.summary.headline.key);
    for (const s of [...snapshot.summary.waterfallByFamily, ...snapshot.summary.waterfallByEntity]) {
      if (['BUDGET', 'ACTUAL', 'OTHERS', 'IC_DIFF'].includes(s.code)) keys.add(`steps.${s.code}`);
    }
    // Codes of the pedagogical engines (RULES.md §3.5) and natures of table 2.
    for (const c of [
      'unknownTeacher',
      'inconsistentStatus',
      'coverageGap',
      'noRate',
      'vacShareAboveCap',
      'unknownProgram',
      'emptyCohort',
    ])
      keys.add(`pedagogy.warnings.codes.${c}`);
    for (const n of [
      'CM',
      'APP',
      'TD',
      'TP',
      'PROGRAMME',
      'INITIATION',
      'CONVERTED',
      'SURVEILLANCE',
      'RAS',
      'OTHER',
    ])
      keys.add(`pedagogy.stat.natures.${n}`);
    for (const c of ['noSheet', 'noTable', 'filtered']) keys.add(`pedagogy.concordance.skipped.${c}`);
    for (const c of [
      'VACATIONS',
      'WITHHOLDING',
      'INTERNSHIPS',
      'SURVEILLANCE',
      'OTHER_CHARGES',
      'PERMANENTS',
      'REVENUE',
    ])
      keys.add(`pedagogy.bridge.categories.${c}`);
    for (const b of ['unmapped', 'unspread', 'outsideYear', 'empty'])
      keys.add(`pedagogy.bridge.blocking.${b}`);
    for (const e of ['version', 'entity', 'bu', 'calendar', 'account', 'fee', 'notSaved', 'blocking'])
      keys.add(`pedagogy.bridge.errors.${e}`);
    keys.add('pedagogy.bridge.noWorkbook');
    for (const e of [
      'text',
      'negative',
      'ratio',
      'tooMany',
      'program',
      'params',
      'calendar',
      'nature',
      'year',
      'groups',
      'kind',
      'emptyProgram',
    ])
      keys.add(`pedagogy.edit.errors.${e}`);
    for (const k of ['params', 'headcounts', 'assignments', 'teachers', 'switch'])
      keys.add(`pedagogy.edit.tabs.${k}`);
    for (const k of ['PERMANENT', 'VACATAIRE', 'NON_IMPUTE']) keys.add(`pedagogy.edit.status.${k}`);
    for (const k of ['STATISTICAL', 'NOMINATIVE']) {
      keys.add(`pedagogy.bridge.intro.${k}`);
      keys.add(`pedagogy.bridge.calendarSubtitle.${k}`);
    }
    for (const b of ['CASH', 'VALUED']) {
      keys.add(`pedagogy.bridge.bases.${b}`);
      keys.add(`pedagogy.bridge.basisHelp.${b}`);
    }
    for (const c of ['s1', 's2', 'annual']) keys.add(`pedagogy.bridge.columns.${c}`);
    snapshot.import.accounts.forEach((a) =>
      a.suggestions.forEach((s) => keys.add(`accounts.${s.accountCode}`)),
    );
    snapshot.structure.activities.forEach((a) => keys.add(`structure.activities.${a}`));
    snapshot.structure.entities.forEach((e) => {
      keys.add(`structure.sectors.${e.sector}`);
      keys.add(`structure.months.${e.fyStartMonth}`);
      e.bus.forEach((b) => {
        keys.add(`structure.budgetTypes.${b.budgetType}`);
        keys.add(`structure.roles.${b.role}`);
      });
    });
    for (const key of keys) {
      expect(has(fr as Tree, key), `fr: ${key}`).toBe(true);
      expect(has(en as Tree, key), `en: ${key}`).toBe(true);
    }
  });
});
