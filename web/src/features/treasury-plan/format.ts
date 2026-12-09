import type { PlanColumn } from '@/backend/generated/PlanColumn';

/** `2027-04`, or `01/04–07/04` for a week. */
export function columnLabel(column: PlanColumn | undefined): string {
  if (!column) return '—';
  if (!column.start || !column.end) return column.key;
  const short = (d: string) => `${d.slice(8, 10)}/${d.slice(5, 7)}`;
  return `${short(column.start)}–${short(column.end)}`;
}

/** Lines received, paid, and the totals, in the order of the table. */
export const RECEIPTS = [
  'customers',
  'otherReceipts',
  'disposals',
  'loansIn',
  'dividendsIn',
  'equityIn',
  'partnerAccounts',
] as const;
export const PAYMENTS = [
  'suppliers',
  'staff',
  'taxes',
  'otherPayments',
  'financial',
  'vat',
  'corporateTax',
  'investments',
  'budgetedInvestments',
  'loansOut',
  'dividendsOut',
] as const;

/** Categories entered by hand; the signed ones accept a negative amount. */
export const CATEGORIES = [
  'disposals',
  'loansIn',
  'dividendsIn',
  'equityIn',
  'partnerAccounts',
  'investments',
  'loansOut',
  'dividendsOut',
  'corporateTax',
  'vatAdjustment',
] as const;
export const SIGNED = new Set<string>(['partnerAccounts', 'vatAdjustment']);
