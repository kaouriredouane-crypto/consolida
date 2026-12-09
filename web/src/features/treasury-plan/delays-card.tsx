import type { PlanEntity } from '@/backend/generated/PlanEntity';
import { ChartFrame } from '@/components/ui/chart-frame';
import { useCodeT } from '@/lib/i18n-helpers';
import { DelayRow } from './delay-row';

const HEAD = ['vat', 'actualDso', 'actualDpo', 'mode', 'dso', 'dpo'] as const;

/** Payment delays used by the plan, entity by entity. */
export function DelaysCard({ entities }: { entities: PlanEntity[] }) {
  const { t } = useCodeT();
  return (
    <ChartFrame
      title={t('treasuryPlan.delays.title')}
      subtitle={t('treasuryPlan.delays.subtitle')}
      source={t('treasuryPlan.delays.source')}
      figure={t('treasury.figure', { n: 3 })}
      titleId="tp-delays-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full min-w-[56rem] text-small" data-testid="tp-delays">
          <caption className="sr-only">{t('treasuryPlan.delays.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="px-3 py-2 text-start font-medium">
                {t('treasuryPlan.delays.entity')}
              </th>
              {HEAD.map((k) => (
                <th key={k} scope="col" className="px-3 py-2 text-end font-medium">
                  {t(`treasuryPlan.delays.${k}`)}
                </th>
              ))}
              <th scope="col">
                <span className="sr-only">{t('treasuryPlan.delays.save')}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {entities.map((e) => (
              <DelayRow
                key={`${e.entity}-${e.setting.mode}-${e.setting.dso}-${e.setting.dpo}-${e.dso}-${e.dpo}`}
                e={e}
              />
            ))}
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
