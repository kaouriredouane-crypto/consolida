import type { Alignment } from '@/backend/generated/Alignment';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import type { LandingReport } from '@/backend/generated/LandingReport';
import type { LandingRequest } from '@/backend/generated/LandingRequest';
import type { Perimeter } from '@/backend/generated/Perimeter';
import type { VarianceReport } from '@/backend/generated/VarianceReport';
import type { VarianceRequest } from '@/backend/generated/VarianceRequest';
import type { ConsolidationMode } from '@/stores/filters';
import { rpc } from '@/project/use-project';

/** Page-level choices of the analysis (mode and allocation: common filters). */
export interface AnalysisChoices {
  /** `HOLDING`, `E:<entity>` or `G:<group>`. */
  perimeter: string;
  from: string;
  to: string;
  reference: string;
  compare: string;
  /** Months of the reference: its own fiscal year (default) or the same months. */
  alignment?: Alignment;
}

export function perimeterOf(code: string): Perimeter {
  if (code.startsWith('E:')) return { kind: 'ENTITIES', codes: [code.slice(2)] };
  if (code.startsWith('G:')) return { kind: 'GROUP', code: code.slice(2) };
  return { kind: 'HOLDING' };
}

/** The single entity of the perimeter, if any (comments need one). */
export function singleEntity(code: string): string | null {
  return code.startsWith('E:') ? code.slice(2) : null;
}

export function toVarianceRequest(
  c: AnalysisChoices,
  mode: ConsolidationMode,
  allocation: boolean,
): VarianceRequest | null {
  if (!c.from || !c.to || c.from > c.to || !c.reference || !c.compare || c.reference === c.compare) {
    return null;
  }
  return {
    perimeter: perimeterOf(c.perimeter),
    from: c.from,
    to: c.to,
    reference: c.reference,
    compare: c.compare,
    mode: mode === 'consolidated' ? 'CONSOLIDATED' : 'AGGREGATED',
    allocation,
    alignment: c.alignment ?? 'FISCAL_YEAR',
  };
}

export function useVarianceReport(request: VarianceRequest | null) {
  return useQuery({
    queryKey: ['variance-report', request],
    queryFn: () => rpc<VarianceReport>({ cmd: 'varianceReport', args: request as VarianceRequest }),
    enabled: request !== null,
    placeholderData: keepPreviousData,
  });
}

export function useLandingReport(request: LandingRequest | null) {
  return useQuery({
    queryKey: ['landing-report', request],
    queryFn: () => rpc<LandingReport>({ cmd: 'landingReport', args: request as LandingRequest }),
    enabled: request !== null,
    placeholderData: keepPreviousData,
  });
}

/** Display order: the families in chart order, each followed by its accounts. */
export function chartOrder<R extends { family: string; account: string | null }>(
  rows: R[],
  sortOf: Map<string, number>,
): R[] {
  const rank = (code: string | null) => (code ? (sortOf.get(code) ?? 1e9) : 1e9);
  // A system line (account code = family code) is shown once, as its family.
  const accounts = rows
    .filter((r) => r.account !== null && r.account !== r.family)
    .sort((a, b) => rank(a.account) - rank(b.account));
  const first = (family: string) => rank(accounts.find((a) => a.family === family)?.account ?? null);
  const families = rows.filter((r) => r.account === null).sort((a, b) => first(a.family) - first(b.family));
  return families.flatMap((f) => [f, ...accounts.filter((a) => a.family === f.family)]);
}
