import type { CgncStep } from '@/backend/generated/CgncStep';
import { WaterfallChart } from '@/components/charts/waterfall-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';

/** SIG cascade N: revenue → value added → EBITDA → net result. */
export function CascadeCard(props: { steps: CgncStep[]; period: string; currency: string }) {
  const { t, tc } = useCodeT();
  const compact = useIsMobile();
  const labelOf = (code: string) => tc(`cgncDashboard.cascade.${code}`);
  return (
    <ChartFrame
      title={t('cgncDashboard.cascadeCard.title')}
      subtitle={t('cgncDashboard.cascadeCard.subtitle', { period: props.period, currency: props.currency })}
      source={t('cgncDashboard.source')}
      figure={t('cgncDashboard.figure', { n: 1 })}
      titleId="cd-cascade-title"
    >
      <div data-testid="cd-cascade">
        <WaterfallChart
          steps={props.steps}
          labelOf={labelOf}
          label={t('cgncDashboard.cascadeCard.title')}
          compact={compact}
          truncate={false}
        />
      </div>
    </ChartFrame>
  );
}
