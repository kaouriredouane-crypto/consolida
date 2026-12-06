import type { KpiCard as Kpi } from '@/backend/generated/KpiCard';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { formatKpiValue } from './kpi-grid';

interface Props {
  period: string;
  headline: string;
  kpi: Kpi | undefined;
  versions: string;
}

/** First page of « Le mode comité »: the message and the net result. */
export function PresenterCover({ period, headline, kpi, versions }: Props) {
  const { t, tc } = useCodeT();
  return (
    <div className="flex flex-col gap-10 border-b-2 border-rule-strong pb-10" data-testid="presenter-cover">
      <p className="kicker">
        {t('summary.present.cover')} · {period}
      </p>
      <p className="max-w-[60rem] text-[clamp(2rem,4.5vw,3.5rem)] leading-[1.08] font-semibold tracking-[-0.03em] text-balance text-text">
        {headline}
      </p>
      {kpi ? (
        <div className="flex flex-wrap items-end gap-x-10 gap-y-4">
          <span
            className={`text-[clamp(4rem,10vw,8rem)] leading-none font-bold tracking-[-0.06em] tabular ${kpi.favorable ? 'text-positive' : 'text-negative'}`}
          >
            {formatBps(kpi.varianceBps, { signed: true })}
          </span>
          <span className="flex flex-col gap-1 pb-3 text-body text-text-2">
            <span className="font-semibold text-text">
              {tc('kpis.NET_RESULT')} · {formatKpiValue(kpi, kpi.compare)}
            </span>
            <span>{versions}</span>
          </span>
        </div>
      ) : null}
    </div>
  );
}
