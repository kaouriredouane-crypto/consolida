import { useEffect, useState } from 'react';
import type { KpiCard as Kpi } from '@/backend/generated/KpiCard';
import { cn } from '@/lib/cn';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { formatKpiValue, formatKpiVariance } from './kpi-grid';

interface Props {
  /** Element whose leaving the screen shows the band (the message title). */
  watch: HTMLElement | null;
  headline: string;
  kpi: Kpi | undefined;
  versions: string;
}

/**
 * « Le bandeau qui se replie » (DESIGN §5, signature): once the message
 * title has scrolled away, an ink band slides under the filter bar with
 * the net result and its variance, so that the message stays in sight
 * while reading the figures below. Display only.
 */
export function StickyBand({ watch, headline, kpi, versions }: Props) {
  const { tc } = useCodeT();
  const [shown, setShown] = useState(false);
  useEffect(() => {
    if (!watch || typeof IntersectionObserver === 'undefined') return;
    const observer = new IntersectionObserver(
      ([entry]) => setShown(Boolean(entry && !entry.isIntersecting && entry.boundingClientRect.top < 0)),
      { threshold: 0 },
    );
    observer.observe(watch);
    return () => observer.disconnect();
  }, [watch]);
  return (
    <div
      className="pointer-events-none sticky top-[var(--topbar-height)] z-20 -mb-8 h-0"
      aria-hidden={!shown}
    >
      <div
        className={cn(
          'flex items-center gap-4 overflow-hidden bg-rule-strong px-4 py-2.5 text-small text-bg',
          'transition-[transform,opacity] duration-200 ease-standard',
          shown ? 'pointer-events-auto translate-y-0 opacity-100' : '-translate-y-2 opacity-0',
        )}
        data-testid="sticky-band"
        data-shown={shown || undefined}
      >
        {kpi ? (
          <span className="flex shrink-0 items-baseline gap-2 tabular">
            <span className="font-semibold">{tc('kpis.NET_RESULT')}</span>
            <span>{formatKpiValue(kpi, kpi.compare)}</span>
            <span className="font-semibold">
              {(kpi.variance ?? 0) >= 0 ? '▲' : '▼'} {formatKpiVariance(kpi)} ·{' '}
              {formatBps(kpi.varianceBps, { signed: true })}
            </span>
          </span>
        ) : null}
        <span className="hidden min-w-0 flex-1 truncate opacity-80 lg:block" title={headline}>
          {headline}
        </span>
        <span className="ms-auto shrink-0 opacity-70">{versions}</span>
      </div>
    </div>
  );
}
