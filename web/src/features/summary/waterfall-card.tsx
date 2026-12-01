import { useCallback, useState } from 'react';
import { useIsMobile } from '@/lib/use-media';
import type { Summary } from '@/backend/generated/Summary';
import { WaterfallChart } from '@/components/charts/waterfall-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { SegmentedControl } from '@/components/ui/segmented-control';
import type { Lookup } from '@/demo/use-demo';
import { useCodeT } from '@/lib/i18n-helpers';

type View = 'family' | 'entity';

/** Budget → actual bridge, by account family or by entity (D01, D03). */
export function WaterfallCard({ summary, lookup }: { summary: Summary; lookup: Lookup }) {
  const compact = useIsMobile();
  const { t, tc } = useCodeT();
  const [view, setView] = useState<View>('family');
  const steps = view === 'family' ? summary.waterfallByFamily : summary.waterfallByEntity;
  const labelOf = useCallback(
    (code: string) => {
      if (['BUDGET', 'ACTUAL', 'OTHERS', 'IC_DIFF'].includes(code)) return tc(`steps.${code}`);
      if (view === 'entity') return lookup.entityShort(code);
      return tc(`families.${code}`);
    },
    [tc, view, lookup],
  );
  return (
    <ChartFrame
      titleId="waterfall-title"
      title={t('summary.waterfallTitle')}
      subtitle={t('summary.waterfallSubtitle')}
      source={t('common.source')}
      className="h-full scroll-mt-20"
      actions={
        <SegmentedControl<View>
          label={t('summary.waterfallTitle')}
          value={view}
          onChange={setView}
          testId="waterfall-switch"
          options={[
            { value: 'family', label: t('summary.byFamily') },
            { value: 'entity', label: t('summary.byEntity') },
          ]}
        />
      }
    >
      <div id="waterfall-chart">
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
