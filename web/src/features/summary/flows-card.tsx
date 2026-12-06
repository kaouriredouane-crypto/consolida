import { useCallback } from 'react';
import type { SummaryReport } from '@/backend/generated/SummaryReport';
import { FlowChart } from '@/components/charts/flow-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';

interface Props {
  report: SummaryReport;
  labels: Labels;
  subtitle: string;
  source: string;
  figure: string;
  onSelect: (rowId: string) => void;
}

/** « Le flux du résultat »: from the income to the net result (D01). */
export function FlowsCard({ report, labels, subtitle, source, figure, onSelect }: Props) {
  const { t, tc } = useCodeT();
  const compact = useIsMobile();
  const labelOf = useCallback(
    (id: string) => {
      if (id === 'INCOME') return tc('subtotals.INCOME');
      const [kind, code = ''] = id.split(':');
      if (kind === 'S') return tc(`subtotals.${code}`);
      if (kind === 'F') return tc(`families.${code}`);
      return labels.family(code);
    },
    [tc, labels],
  );
  if (report.flows.links.length === 0) return null;
  return (
    <ChartFrame
      titleId="flows-title"
      figure={figure}
      title={t('summary.flowsTitle', { compare: report.compare })}
      subtitle={
        report.flows.stoppedAt
          ? `${subtitle} · ${t('summary.flowsStopped', { balance: tc(`subtotals.${report.flows.stoppedAt}`) })}`
          : subtitle
      }
      source={source}
    >
      <div data-testid="flows-chart">
        <FlowChart
          flows={report.flows}
          labelOf={labelOf}
          label={t('summary.flowsTitle', { compare: report.compare })}
          compact={compact}
          className={compact ? 'h-80' : 'h-[26rem]'}
          onSelect={onSelect}
        />
      </div>
    </ChartFrame>
  );
}
