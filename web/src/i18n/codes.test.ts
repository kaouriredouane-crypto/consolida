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
