import type { VpmSplit } from '@/backend/generated/VpmSplit';
import { cn } from '@/lib/cn';
import { formatAmount, formatCents, formatQuantity, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** Volume, mix and price effects of one account (EX-A03). */
export function VpmDetail({ vpm, variance, unit }: { vpm: VpmSplit; variance: number; unit: Unit }) {
  const { t } = useCodeT();
  const parts = [
    { key: 'volume', value: vpm.volume },
    { key: 'mix', value: vpm.mix },
    { key: 'price', value: vpm.price },
  ] as const;
  // Bars scaled on the largest absolute part (display only).
  const max = Math.max(1, ...parts.map((p) => Math.abs(p.value)), Math.abs(variance));
  return (
    <div className="flex flex-col gap-3" data-testid="vpm-detail">
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <p className="text-small font-semibold text-text">{t('analysis.effects.title')}</p>
        <p className="text-caption text-text-2">
          {t('analysis.effects.qty', {
            driver: vpm.driver,
            reference: formatQuantity(vpm.qtyReference),
            compare: formatQuantity(vpm.qtyCompare),
          })}
        </p>
      </div>
      <dl className="grid gap-2 sm:grid-cols-3">
        {parts.map((p) => (
          <div
            key={p.key}
            className="rounded-sm border border-border bg-surface p-3"
            data-testid={`vpm-${p.key}`}
          >
            <dt className="text-caption text-text-2">{t(`analysis.effects.${p.key}`)}</dt>
            <dd
              title={formatCents(p.value)}
              className={cn(
                'mt-1 text-h3 font-semibold tabular',
                p.value >= 0 ? 'text-positive-text' : 'text-negative',
              )}
            >
              {formatAmount(p.value, unit)}
            </dd>
            <div className="mt-2 h-1.5 rounded-full bg-surface-2" aria-hidden="true">
              <div
                className={cn('h-full rounded-full', p.value >= 0 ? 'bg-positive' : 'bg-negative')}
                style={{ width: `${Math.round((Math.abs(p.value) / max) * 100)}%` }}
              />
            </div>
          </div>
        ))}
      </dl>
      <p className="text-caption text-text-3">{t('analysis.effects.help')}</p>
    </div>
  );
}
