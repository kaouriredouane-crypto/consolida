import { useCallback, useState } from 'react';
import type { SummaryReport } from '@/backend/generated/SummaryReport';
import { WaterfallChart } from '@/components/charts/waterfall-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { SegmentedControl } from '@/components/ui/segmented-control';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';

type View = 'line' | 'entity';

interface Props {
  report: SummaryReport;
  labels: Labels;
  subtitle: string;
  source: string;
  figure?: string | undefined;
}

/** Reference → compared bridge of the net result, by line or by entity (D01). */
export function WaterfallCard({ report, labels, subtitle, source, figure }: Props) {
  const compact = useIsMobile();
  const { t } = useCodeT();
  const [view, setView] = useState<View>('line');
  const steps = view === 'line' ? report.waterfallByLine : report.waterfallByEntity;
  const labelOf = useCallback(
    (code: string) => {
      if (code === 'REFERENCE') return report.reference;
      if (code === 'COMPARE') return report.compare;
      if (code === 'OTHERS') return t('steps.OTHERS');
      return view === 'entity' ? labels.entity(code) : labels.family(code);
    },
    [t, view, labels, report.reference, report.compare],
  );
  return (
    <ChartFrame
      titleId="waterfall-title"
      figure={figure}
      title={t('summary.waterfallTitleVersions', { reference: report.reference, compare: report.compare })}
      subtitle={subtitle}
      source={source}
      className="h-full scroll-mt-20"
      actions={
        <SegmentedControl<View>
          label={t('summary.waterfallTitle')}
          value={view}
          onChange={setView}
          testId="waterfall-switch"
          options={[
            { value: 'line', label: t('summary.byFamily') },
            { value: 'entity', label: t('summary.byEntity') },
          ]}
        />
      }
    >
      <div id="waterfall-chart" data-testid="waterfall-chart">
        <WaterfallChart
          steps={steps}
          labelOf={labelOf}
          label={t('summary.waterfallTitle')}
          compact={compact}
          className={compact ? 'h-60' : 'h-72'}
        />
      </div>
    </ChartFrame>
  );
}
