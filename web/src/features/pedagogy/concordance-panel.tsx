import { CircleCheck, Info, TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import type { CheckUnit } from '@/backend/generated/CheckUnit';
import type { Concordance } from '@/backend/generated/Concordance';
import { Button } from '@/components/ui/button';
import { formatCents } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { cn } from '@/lib/cn';
import { hours4, ppm } from './format';

function value(v: number, unit: CheckUnit): string {
  if (unit === 'MONEY') return formatCents(v, { decimals: true });
  if (unit === 'HOURS') return hours4(v);
  return ppm(v);
}

/** Result of the check against the totals cached by Excel (EX-PE70). */
export function ConcordancePanel({ data }: { data: Concordance }) {
  const { t, tc } = useCodeT();
  const [open, setOpen] = useState(data.gaps > 0);
  const tone = data.skipped ? 'info' : data.gaps > 0 ? 'warning' : 'positive';
  const Icon = tone === 'info' ? Info : tone === 'warning' ? TriangleAlert : CircleCheck;
  const lines = [...data.lines].sort((a, b) => Number(a.ok) - Number(b.ok));
  return (
    <section
      className={cn(
        'rounded-md border px-4 py-3',
        tone === 'positive' && 'border-positive/30 bg-positive/5',
        tone === 'warning' && 'border-warning/40 bg-warning/5',
        tone === 'info' && 'border-border bg-surface-2',
      )}
      data-testid="pedagogy-concordance"
      data-gaps={data.gaps}
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p
          className={cn(
            'flex items-center gap-2 text-small font-medium',
            tone === 'positive' && 'text-positive-text',
            tone === 'warning' && 'text-warning-text',
            tone === 'info' && 'text-text-2',
          )}
        >
          <Icon className="size-4 shrink-0" aria-hidden="true" />
          {data.skipped
            ? tc(`pedagogy.concordance.skipped.${data.skipped}`)
            : data.gaps > 0
              ? t('pedagogy.concordance.gaps', { gaps: data.gaps, count: data.checked })
              : t('pedagogy.concordance.ok', { count: data.checked })}
        </p>
        {data.lines.length > 0 ? (
          <Button variant="ghost" size="sm" onClick={() => setOpen((o) => !o)} aria-expanded={open}>
            {open ? t('pedagogy.concordance.hide') : t('pedagogy.concordance.show')}
          </Button>
        ) : null}
      </div>
      {open && data.lines.length > 0 ? (
        <div className="mt-3 max-h-80 overflow-auto">
          <table className="w-full min-w-[640px] text-small" data-testid="concordance-lines">
            <thead className="sticky top-0 bg-surface text-caption uppercase tracking-wide text-text-3">
              <tr>
                <th className="py-2 pr-3 text-left font-medium">{t('pedagogy.concordance.cell')}</th>
                <th className="py-2 pr-3 text-left font-medium">{t('pedagogy.concordance.label')}</th>
                <th className="py-2 pr-3 text-right font-medium">{t('pedagogy.concordance.excel')}</th>
                <th className="py-2 pr-3 text-right font-medium">{t('pedagogy.concordance.engine')}</th>
                <th className="py-2 text-right font-medium">{t('pedagogy.concordance.diff')}</th>
              </tr>
            </thead>
            <tbody>
              {lines.map((l) => (
                <tr
                  key={`${l.sheet}!${l.cell}`}
                  className={cn('border-t border-border', !l.ok && 'text-warning-text')}
                  data-ok={l.ok}
                >
                  <td className="py-1.5 pr-3 font-mono text-caption">
                    {l.sheet}!{l.cell}
                  </td>
                  <td className="py-1.5 pr-3">
                    {l.label} <span className="text-text-3">· {l.column}</span>
                  </td>
                  <td className="py-1.5 pr-3 text-right tabular">{value(l.excel, l.unit)}</td>
                  <td className="py-1.5 pr-3 text-right tabular">{value(l.engine, l.unit)}</td>
                  <td className="py-1.5 text-right tabular">{l.ok ? '—' : value(l.diff, l.unit)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : null}
    </section>
  );
}
