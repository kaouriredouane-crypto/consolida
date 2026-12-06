import type { TFunction } from 'i18next';
import type { ReactNode } from 'react';
import type { Comment } from '@/backend/generated/Comment';
import type { SummaryReport } from '@/backend/generated/SummaryReport';
import type { ProjectSettings } from '@/backend/generated/ProjectSettings';
import type { Labels } from '@/features/consolidation/use-consolidation';
import type { DrillTarget } from '@/features/dashboard/drill-navigator';
import type { Unit } from '@/lib/format';
import { FlowsCard } from './flows-card';
import { KeyMessages } from './key-messages';
import { KpiGrid } from './kpi-grid';
import { TopVariances } from './top-variances';
import { WaterfallCard } from './waterfall-card';

interface Args {
  data: SummaryReport;
  labels: Labels;
  settings: ProjectSettings;
  comments: Comment[];
  unit: Unit;
  source: string;
  t: TFunction;
  /** Measure, unit, period and scope line of a visual. */
  scope: (measure: string, unit?: string) => string;
  onTarget: (target: DrillTarget) => void;
}

/**
 * The sections of the summary, built once and shown both on the page and
 * as the pages of « Le mode comité ».
 */
export function summarySections(a: Args): Record<'kpis' | 'bridge' | 'flows' | 'top', ReactNode> {
  const { data, labels, t, scope, source, onTarget } = a;
  return {
    kpis: (
      <section className="flex flex-col gap-8" aria-labelledby="kpi-band-title">
        <div className="-mb-3">
          <p className="kicker">{t('common.figure', { n: 1 })}</p>
          <h2 id="kpi-band-title" className="mt-1.5 text-h2 font-semibold tracking-tight text-text">
            {t('summary.kpiBandTitle')}
          </h2>
        </div>
        {[false, true].map((mobile) => (
          <KpiGrid
            key={String(mobile)}
            mobile={mobile}
            kpis={data.kpis}
            reference={data.reference}
            labels={labels}
            settings={a.settings}
            onDetails={(kpi) => onTarget({ rowId: kpi.line, column: 'compare' })}
          />
        ))}
        <p className="-mt-3 text-caption text-text-3" data-testid="summary-source">
          {source}
        </p>
      </section>
    ),
    bridge: (
      <div className="mt-6 grid grid-cols-1 gap-x-12 gap-y-10 lg:grid-cols-12">
        <div className="lg:col-span-7" id="waterfall">
          <WaterfallCard
            figure={t('common.figure', { n: 2 })}
            report={data}
            labels={labels}
            subtitle={scope(t('summary.bridgeMeasure'), t('units.MAD'))}
            source={source}
          />
        </div>
        <div className="lg:col-span-5">
          <KeyMessages comments={a.comments} labels={labels} />
        </div>
      </div>
    ),
    flows: (
      <div className="mt-6" id="flows">
        <FlowsCard
          figure={t('common.figure', { n: 3 })}
          report={data}
          labels={labels}
          subtitle={scope(t('summary.flowsMeasure'))}
          source={source}
          onSelect={(rowId) => onTarget({ rowId, column: 'compare' })}
        />
      </div>
    ),
    top: (
      <div className="mt-6 grid grid-cols-1 gap-x-12 gap-y-10 lg:grid-cols-2">
        {(['unfavorable', 'favorable'] as const).map((side, i) => (
          <TopVariances
            key={side}
            figure={t('common.figure', { n: 4 + i })}
            title={t(side === 'unfavorable' ? 'summary.topUnfavorable' : 'summary.topFavorable')}
            subtitle={scope(t('summary.topMeasure'))}
            source={source}
            items={side === 'unfavorable' ? data.topUnfavorable : data.topFavorable}
            reference={data.reference}
            labels={labels}
            unit={a.unit}
            testId={`top-${side}`}
            onOpen={(item) => onTarget({ rowId: `A:${item.account}:E:${item.entity}`, column: 'compare' })}
          />
        ))}
      </div>
    ),
  };
}
