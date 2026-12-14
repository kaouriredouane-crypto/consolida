import { create } from 'zustand';
import type { Unit } from '@/lib/format';

export type ConsolidationMode = 'consolidated' | 'aggregated';

/** Month, year to date, fiscal year or free range (EX-D00). */
import type { Alignment } from '@/backend/generated/Alignment';

export type PeriodKind = 'MONTH' | 'YTD' | 'YEAR' | 'CUSTOM';
export const PERIOD_KINDS: PeriodKind[] = ['MONTH', 'YTD', 'YEAR', 'CUSTOM'];

/**
 * Dashboard choices. An empty string means « the default » (latest fiscal
 * year, actual against its budget, up to the last month with actuals).
 */
export interface DashboardFilters {
  /** `HOLDING`, `E:<entity>` or `G:<group>`. */
  perimeter: string;
  period: PeriodKind;
  /** Last month of the period, `AAAA-MM`. */
  month: string;
  /** First month of a free range. */
  from: string;
  reference: string;
  compare: string;
  /** N-1 version; `-` for none. */
  prior: string;
  /** Months of the reference: its own fiscal year (default) or the same months. */
  align: Alignment;
}

export const EMPTY_DASHBOARD: DashboardFilters = {
  perimeter: '',
  period: 'YTD',
  month: '',
  from: '',
  reference: '',
  compare: '',
  prior: '',
  align: 'FISCAL_YEAR',
};

/** Common filter bar state (EX-D00), mirrored in the address (see `useFilterUrl`). */
interface FiltersState {
  mode: ConsolidationMode;
  unit: Unit;
  allocation: boolean;
  dashboard: DashboardFilters;
  setMode: (mode: ConsolidationMode) => void;
  setUnit: (unit: Unit) => void;
  setAllocation: (allocation: boolean) => void;
  setDashboard: (patch: Partial<DashboardFilters>) => void;
  resetDashboard: () => void;
}

export const useFilters = create<FiltersState>((set) => ({
  mode: 'consolidated',
  unit: 'kMAD',
  allocation: false,
  dashboard: EMPTY_DASHBOARD,
  setMode: (mode) => set({ mode }),
  setUnit: (unit) => set({ unit }),
  setAllocation: (allocation) => set({ allocation }),
  setDashboard: (patch) => set((s) => ({ dashboard: { ...s.dashboard, ...patch } })),
  resetDashboard: () => set({ dashboard: EMPTY_DASHBOARD }),
}));

const UNITS: Unit[] = ['MAD', 'kMAD', 'MMAD'];
const MONTH = /^\d{4}-(0[1-9]|1[0-2])$/;
const CODE = /^[A-Za-z0-9_:-]{1,40}$/;

/** Address parameters of the filters (short names, only non-default values). */
export function toSearch(s: Pick<FiltersState, 'mode' | 'unit' | 'allocation' | 'dashboard'>) {
  const d = s.dashboard;
  const out: Record<string, string> = {};
  if (d.perimeter) out.p = d.perimeter;
  if (d.period !== 'YTD') out.per = d.period;
  if (d.month) out.m = d.month;
  if (d.period === 'CUSTOM' && d.from) out.from = d.from;
  if (d.reference) out.ref = d.reference;
  if (d.compare) out.cmp = d.compare;
  if (d.prior) out.n1 = d.prior;
  if (d.align === 'CALENDAR') out.al = 'cal';
  if (s.mode !== 'consolidated') out.mode = 'agg';
  if (s.allocation) out.alloc = 'on';
  if (s.unit !== 'kMAD') out.unit = s.unit;
  return out;
}

/** Reads the address parameters, ignoring anything malformed. */
export function fromSearch(search: Record<string, unknown>): Partial<FiltersState> {
  // The router may turn a numeric-looking value into a number.
  const str = (k: string) => {
    const v = search[k];
    return typeof v === 'string' ? v : typeof v === 'number' ? String(v) : '';
  };
  const code = (k: string) => (CODE.test(str(k)) ? str(k) : '');
  const month = (k: string) => (MONTH.test(str(k)) ? str(k) : '');
  const period = PERIOD_KINDS.find((p) => p === str('per')) ?? 'YTD';
  const unit = UNITS.find((u) => u === str('unit'));
  return {
    mode: str('mode') === 'agg' ? 'aggregated' : 'consolidated',
    allocation: str('alloc') === 'on',
    ...(unit ? { unit } : {}),
    dashboard: {
      perimeter: code('p'),
      period,
      month: month('m'),
      from: month('from'),
      reference: code('ref'),
      compare: code('cmp'),
      prior: str('n1') === '-' ? '-' : code('n1'),
      align: str('al') === 'cal' ? 'CALENDAR' : 'FISCAL_YEAR',
    },
  };
}
