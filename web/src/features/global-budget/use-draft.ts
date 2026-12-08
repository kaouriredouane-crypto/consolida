import { useState } from 'react';
import type { Account } from '@/backend/generated/Account';
import type { BudgetLine } from '@/backend/generated/BudgetLine';
import type { GlobalBudgetRow } from '@/backend/generated/GlobalBudgetRow';
import type { GlobalBudgetView } from '@/backend/generated/GlobalBudgetView';
import type { Phasing } from '@/backend/generated/Phasing';
import { previewLines } from './use-global-budget';

const zeros = (): number[] => Array.from({ length: 12 }, () => 0);
const without = <T>(o: Record<string, T>, key: string): Record<string, T> =>
  Object.fromEntries(Object.entries(o).filter(([k]) => k !== key));

/** A new line of an account: nothing entered yet, in equal parts. */
export function emptyLine(account: string): BudgetLine {
  return { account, phasing: 'EVEN', annual: 0, months: zeros() };
}

export function rowOf(account: Account): GlobalBudgetRow {
  return {
    account: account.code,
    labelFr: account.labelFr,
    labelEn: account.labelEn,
    nature: account.nature,
    reference: zeros(),
    pedagogy: zeros(),
    imported: zeros(),
    line: null,
  };
}

/**
 * Lines being entered on top of the saved view. Every change goes through
 * the core (`globalBudgetPreview`), which computes the months.
 */
export function useDraft(view: GlobalBudgetView | undefined) {
  const [lines, setLines] = useState<Record<string, BudgetLine> | null>(null);
  const [added, setAdded] = useState<GlobalBudgetRow[]>([]);
  const [errors, setErrors] = useState<Record<string, string>>({});

  const saved: Record<string, BudgetLine> = {};
  for (const r of view?.rows ?? []) if (r.line) saved[r.account] = r.line;
  const current = lines ?? saved;
  const rows = [
    ...(view?.rows ?? []),
    ...added.filter((a) => !view?.rows.some((r) => r.account === a.account)),
  ];
  const dirty = lines !== null || added.length > 0;

  const apply = async (changes: { line: BudgetLine; upliftBps: number | null }[]) => {
    const reference = (account: string) => rows.find((r) => r.account === account)?.reference ?? zeros();
    const results = await previewLines(
      changes.map((c) => ({ line: c.line, reference: reference(c.line.account), upliftBps: c.upliftBps })),
    );
    const next = { ...current };
    let nextErrors = { ...errors };
    changes.forEach((c, i) => {
      const r = results[i];
      const account = c.line.account;
      if (r?.line) {
        next[account] = r.line;
        nextErrors = without(nextErrors, account);
      } else {
        next[account] = c.line;
        nextErrors[account] = r?.error ?? 'globalBudget.errors.overflow';
      }
    });
    setLines(next);
    setErrors(nextErrors);
  };

  return {
    rows,
    lines: current,
    errors,
    dirty,
    hasErrors: Object.keys(errors).length > 0,
    setAnnual: (account: string, annual: number) =>
      apply([{ line: { ...(current[account] ?? emptyLine(account)), annual }, upliftBps: null }]),
    setPhasing: (account: string, phasing: Phasing) => {
      const base = current[account] ?? emptyLine(account);
      return apply([{ line: { ...base, phasing }, upliftBps: null }]);
    },
    /** A month typed by hand: the line becomes « 12 mois saisis ». */
    setMonth: (account: string, index: number, cents: number) => {
      const base = current[account] ?? emptyLine(account);
      const months = base.months.length === 12 ? [...base.months] : zeros();
      months[index] = cents;
      return apply([{ line: { ...base, phasing: 'MONTHLY', months }, upliftBps: null }]);
    },
    uplift: (accounts: string[], bps: number) =>
      apply(accounts.map((a) => ({ line: current[a] ?? emptyLine(a), upliftBps: bps }))),
    /** The reference changed: the lines on its profile are spread again. */
    reprofile: () => {
      if (lines === null) return Promise.resolve();
      const profiled = Object.values(current).filter((l) => l.phasing === 'PROFILE');
      return profiled.length ? apply(profiled.map((line) => ({ line, upliftBps: null }))) : Promise.resolve();
    },
    remove: (account: string) => {
      setLines(without(current, account));
      setErrors(without(errors, account));
    },
    add: (row: GlobalBudgetRow) => {
      setAdded((a) => [...a, row]);
      setLines({ ...current, [row.account]: emptyLine(row.account) });
    },
    reset: () => {
      setLines(null);
      setAdded([]);
      setErrors({});
    },
  };
}

export type Draft = ReturnType<typeof useDraft>;
