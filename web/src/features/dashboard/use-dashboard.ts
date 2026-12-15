import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useMemo } from 'react';
import type { DashboardRequest } from '@/backend/generated/DashboardRequest';
import type { DashboardTitle } from '@/backend/generated/DashboardTitle';
import type { PnlStatement } from '@/backend/generated/PnlStatement';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import type { SummaryReport } from '@/backend/generated/SummaryReport';
import type { Version } from '@/backend/generated/Version';
import { fiscalRange } from '@/features/consolidation/controls';
import { useConsolidation } from '@/features/consolidation/use-consolidation';
import { perimeterOf } from '@/features/analysis/use-analysis';
import { rpc } from '@/project/use-project';
import { useFilters, type DashboardFilters } from '@/stores/filters';

/** The filters once every default is filled in (EX-D00). */
export interface ResolvedFilters extends DashboardFilters {
  /** Months analysed, inclusive. */
  rangeFrom: string;
  rangeTo: string;
  fiscalFrom: string;
  fiscalTo: string;
  /** N-1 version, or null when there is none. */
  priorVersion: string | null;
  /** Whether the reference belongs to another fiscal year than the compared version. */
  otherYear: boolean;
  /** Months of the reference as read (its own fiscal year, or the same months). */
  referenceFrom: string;
  referenceTo: string;
}

const byKind = (versions: Version[], kind: string, year: number) =>
  versions.find((v) => v.kind === kind && v.fiscalYear === year);

/** Default compared version: the latest actual, else the latest version. */
export function defaultCompare(versions: Version[]): Version | undefined {
  const actuals = versions.filter((v) => v.kind === 'REALISE');
  const pool = actuals.length > 0 ? actuals : versions;
  return [...pool].sort((a, b) => b.fiscalYear - a.fiscalYear)[0];
}

/** Its reference: the one set on the version, else the initial budget of the year. */
export function defaultReference(versions: Version[], compare: Version | undefined): Version | undefined {
  if (!compare) return undefined;
  const set = versions.find((v) => v.code === compare.reference && v.code !== compare.code);
  return (
    set ??
    byKind(versions, 'BUDGET_INITIAL', compare.fiscalYear) ??
    byKind(versions, 'BUDGET_REVISE', compare.fiscalYear) ??
    versions.find((v) => v.code !== compare.code && v.fiscalYear === compare.fiscalYear) ??
    versions.find((v) => v.code !== compare.code)
  );
}

const pad = (n: number) => String(n).padStart(2, '0');
const monthIndex = (p: string) => Number(p.slice(0, 4)) * 12 + Number(p.slice(5, 7)) - 1;
const monthOf = (n: number) => `${Math.floor(n / 12)}-${pad((n % 12) + 1)}`;
export const clampMonth = (p: string, from: string, to: string) => (p < from ? from : p > to ? to : p);
export const shiftMonth = (p: string, by: number) => monthOf(monthIndex(p) + by);

/**
 * Resolves the common filters against the project: defaults, fiscal year
 * of the compared version, months of the period. `null` while the last
 * month with actuals is being read.
 */
const NO_VERSIONS: Version[] = [];

export function useResolvedFilters(
  view: SettingsView | undefined,
  structure: StructureView | undefined,
): ResolvedFilters | null {
  const f = useFilters((s) => s.dashboard);
  const versions = view?.settings.versions ?? NO_VERSIONS;
  const compare = versions.find((v) => v.code === f.compare) ?? defaultCompare(versions);
  const reference = versions.find((v) => v.code === f.reference) ?? defaultReference(versions, compare);
  const perimeter = f.perimeter || 'HOLDING';
  const entity = perimeter.startsWith('E:') ? perimeter.slice(2) : null;
  const entities = structure?.entities ?? [];
  const start =
    entities.find((n) => n.entity.code === entity)?.entity.fyStartMonth ??
    entities[0]?.entity.fyStartMonth ??
    1;
  const fiscal = compare && structure ? fiscalRange(compare.fiscalYear, start) : null;
  // Last month with actuals of the compared version (default end month).
  const probe = useConsolidation(
    fiscal && compare && !f.month
      ? {
          perimeter: perimeterOf(perimeter),
          from: fiscal.from,
          to: fiscal.to,
          versions: [compare.code],
          mode: 'AGGREGATED',
          allocation: false,
          dims: [{ kind: 'PERIOD' }],
          alignTo: null,
        }
      : null,
  );
  return useMemo(() => {
    if (!fiscal || !compare) return null;
    let month = f.month;
    if (!month) {
      if (probe.isPending && !probe.isError) return null;
      const last = (probe.data?.cells ?? [])
        .filter((c) => c.values.some((v) => v !== 0))
        .map((c) => c.key[0] ?? '')
        .sort()
        .pop();
      month = last ?? fiscal.to;
    }
    const prior =
      f.prior === '-'
        ? null
        : (versions.find((v) => v.code === f.prior)?.code ??
          byKind(versions, 'REALISE', compare.fiscalYear - 1)?.code ??
          null);
    let rangeFrom = fiscal.from;
    let rangeTo = clampMonth(month, fiscal.from, fiscal.to);
    if (f.period === 'MONTH') rangeFrom = rangeTo;
    if (f.period === 'YEAR') rangeTo = fiscal.to;
    if (f.period === 'CUSTOM') {
      rangeTo = month;
      rangeFrom = f.from && f.from <= month ? f.from : shiftMonth(month, -11);
    }
    const otherYear = !!reference && reference.fiscalYear !== compare.fiscalYear;
    const shift =
      otherYear && f.align === 'FISCAL_YEAR' ? 12 * (reference.fiscalYear - compare.fiscalYear) : 0;
    return {
      ...f,
      otherYear,
      referenceFrom: shiftMonth(rangeFrom, shift),
      referenceTo: shiftMonth(rangeTo, shift),
      perimeter,
      month,
      compare: compare.code,
      reference: reference?.code ?? '',
      prior: prior ?? '-',
      priorVersion: prior,
      rangeFrom,
      rangeTo,
      fiscalFrom: fiscal.from,
      fiscalTo: fiscal.to,
    };
    // `fiscal` is derived from `compare` and `start`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [f, compare, reference, perimeter, start, versions, probe.data, probe.isPending, probe.isError]);
}

/** The core request of the dashboards; null when it cannot be built. */
export function useDashboardRequest(r: ResolvedFilters | null): DashboardRequest | null {
  const { mode, allocation } = useFilters();
  return useMemo(() => {
    if (!r || !r.reference || !r.compare || r.reference === r.compare) return null;
    return {
      perimeter: perimeterOf(r.perimeter),
      from: r.rangeFrom,
      to: r.rangeTo,
      reference: r.reference,
      compare: r.compare,
      prior: r.priorVersion,
      fiscalFrom: r.fiscalFrom,
      fiscalTo: r.fiscalTo,
      mode: mode === 'consolidated' ? 'CONSOLIDATED' : 'AGGREGATED',
      allocation,
      alignment: r.align,
    };
  }, [r, mode, allocation]);
}

export function useSummaryReport(request: DashboardRequest | null) {
  return useQuery({
    queryKey: ['summary-report', request],
    queryFn: () => rpc<SummaryReport>({ cmd: 'summaryReport', args: request as DashboardRequest }),
    enabled: request !== null,
    placeholderData: keepPreviousData,
  });
}

export function usePnlStatement(request: DashboardRequest | null) {
  return useQuery({
    queryKey: ['pnl-statement', request],
    queryFn: () => rpc<PnlStatement>({ cmd: 'pnlStatement', args: request as DashboardRequest }),
    enabled: request !== null,
    placeholderData: keepPreviousData,
  });
}

export function useTitles() {
  return useQuery({
    queryKey: ['dashboard-titles'],
    queryFn: () => rpc<DashboardTitle[]>({ cmd: 'listTitles' }),
  });
}

/** Key of an edited title: the page and the filters it was written for. */
export function titleKey(page: string, request: DashboardRequest): string {
  const p = request.perimeter;
  const scope =
    p.kind === 'HOLDING'
      ? 'HOLDING'
      : p.kind === 'ENTITIES'
        ? `E:${p.codes.join(',')}`
        : p.kind === 'GROUP'
          ? `G:${p.code}`
          : p.kind;
  return [page, scope, request.from, request.to, request.reference, request.compare, request.mode].join('|');
}
