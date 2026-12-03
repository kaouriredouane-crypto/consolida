import { useMemo, useState } from 'react';
import type { LandingMethod } from '@/backend/generated/LandingMethod';
import type { LandingRequest } from '@/backend/generated/LandingRequest';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Field, Input, Select } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { fiscalRange } from '@/features/consolidation/controls';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatPeriod, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { LandingTable, METHODS } from './landing-table';
import { chartOrder, perimeterOf, useLandingReport, type AnalysisChoices } from './use-analysis';

interface Props {
  view: SettingsView;
  structure: StructureView;
  choices: AnalysisChoices;
  labels: Labels;
  unit: Unit;
}

/** Full-year landing by the three methods, per account (EX-V04). */
export function LandingTab({ view, structure, choices, labels, unit }: Props) {
  const { t, tc, locale } = useCodeT();
  const { mode, allocation } = useFilters();
  const versions = view.settings.versions;
  const budget = versions.find((v) => v.code === choices.reference);
  const actual = versions.find((v) => v.code === choices.compare);
  const landings = versions.filter((v) => v.kind === 'ATTERRISSAGE' && v.fiscalYear === budget?.fiscalYear);
  const [manual, setManual] = useState<string>(landings[0]?.code ?? '');
  const [method, setMethod] = useState<LandingMethod>('BUDGET_REMAINING');
  const [trend, setTrend] = useState(3);
  const [overrides, setOverrides] = useState<Record<string, LandingMethod>>({});
  const entity = choices.perimeter.startsWith('E:') ? choices.perimeter.slice(2) : null;
  const start =
    structure.entities.find((n) => n.entity.code === entity)?.entity.fyStartMonth ??
    structure.entities[0]?.entity.fyStartMonth ??
    1;
  const range = useMemo(() => (budget ? fiscalRange(budget.fiscalYear, start) : null), [budget, start]);
  const request: LandingRequest | null = useMemo(
    () =>
      range && actual && budget && actual.code !== budget.code && trend >= 1 && trend <= 12
        ? {
            perimeter: perimeterOf(choices.perimeter),
            from: range.from,
            to: range.to,
            actual: actual.code,
            budget: budget.code,
            manual: manual || null,
            lastActual: null,
            trendMonths: trend,
            method,
            overrides,
            mode: mode === 'consolidated' ? 'CONSOLIDATED' : 'AGGREGATED',
            allocation,
          }
        : null,
    [range, actual, budget, choices.perimeter, manual, trend, method, overrides, mode, allocation],
  );
  const report = useLandingReport(request);
  const rows = useMemo(
    () =>
      report.data
        ? chartOrder(report.data.rows, new Map(view.settings.accounts.map((a) => [a.code, a.sort])))
        : [],
    [report.data, view],
  );

  return (
    <div className="flex flex-col gap-4">
      <div className="grid gap-4 rounded-md border border-border bg-surface p-4 shadow-card sm:grid-cols-3">
        <Field label={t('analysis.landing.method')}>
          {(p) => (
            <Select
              {...p}
              value={method}
              onChange={(e) => {
                setMethod(e.target.value as LandingMethod);
                setOverrides({});
              }}
              data-testid="landing-method"
            >
              {METHODS.map((m) => (
                <option key={m} value={m} disabled={m === 'MANUAL' && !manual}>
                  {tc(`analysis.landing.methods.${m}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('analysis.landing.trendMonths')} help={t('analysis.landing.trendHelp')}>
          {(p) => (
            <Input
              {...p}
              type="number"
              min={1}
              max={12}
              value={trend}
              onChange={(e) => setTrend(Number.parseInt(e.target.value, 10) || 1)}
              data-testid="landing-trend"
            />
          )}
        </Field>
        <Field label={t('analysis.landing.manual')}>
          {(p) => (
            <Select
              {...p}
              value={manual}
              onChange={(e) => setManual(e.target.value)}
              data-testid="landing-manual"
            >
              <option value="">{t('analysis.landing.none')}</option>
              {landings.map((v) => (
                <option key={v.code} value={v.code}>
                  {v.code} · {v.label}
                </option>
              ))}
            </Select>
          )}
        </Field>
      </div>
      {!request ? (
        <EmptyState title={t('analysis.sameVersion')} body={t('analysis.emptyBody')} />
      ) : report.isError ? (
        <ErrorState onRetry={() => void report.refetch()} />
      ) : !report.data ? (
        <Skeleton className="h-80 w-full" />
      ) : (
        <>
          <p className="text-small text-text-2" data-testid="landing-status">
            {t('analysis.landing.exercise')} {range?.from && formatPeriod(range.from, locale, 'short')} –{' '}
            {range?.to && formatPeriod(range.to, locale, 'short')} ·{' '}
            {report.data.lastActual
              ? t('analysis.landing.lastActual', {
                  month: formatPeriod(report.data.lastActual, locale, 'short'),
                  count: report.data.remainingMonths,
                })
              : t('analysis.landing.noActual')}
          </p>
          <LandingTable
            report={report.data}
            rows={rows}
            labels={labels}
            unit={unit}
            manualEnabled={manual !== ''}
            onOverride={(account, m) => setOverrides((o) => ({ ...o, [account]: m }))}
          />
        </>
      )}
    </div>
  );
}
