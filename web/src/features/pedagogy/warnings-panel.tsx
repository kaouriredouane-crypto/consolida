import { TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import type { PedWarning } from '@/backend/generated/PedWarning';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { useCodeT } from '@/lib/i18n-helpers';

const SHOWN = 8;

/** Warnings of an engine, grouped by code: the computation goes on as in Excel. */
export function WarningsPanel({ warnings, source }: { warnings: PedWarning[]; source: string }) {
  const { t, tc } = useCodeT();
  const [all, setAll] = useState(false);
  const codes = [...new Set(warnings.map((w) => w.code))];
  return (
    <ChartFrame
      title={t('pedagogy.warnings.title', { count: warnings.length })}
      subtitle={t('pedagogy.warnings.subtitle')}
      source={source}
    >
      {warnings.length === 0 ? (
        <p className="text-small text-text-3">{t('pedagogy.warnings.none')}</p>
      ) : (
        <div className="flex flex-col gap-4" data-testid="pedagogy-warnings">
          {codes.map((code) => {
            const items = warnings.filter((w) => w.code === code);
            const visible = all ? items : items.slice(0, SHOWN);
            return (
              <section key={code} data-testid={`warning-${code}`}>
                <h3 className="flex items-center gap-2 text-small font-semibold text-warning-text">
                  <TriangleAlert className="size-4 shrink-0" aria-hidden="true" />
                  {tc(`pedagogy.warnings.codes.${code}`)}
                  <span className="rounded-full bg-warning/10 px-2 text-caption tabular">{items.length}</span>
                </h3>
                <ul className="mt-2 flex flex-wrap gap-1.5">
                  {visible.map((w, i) => (
                    <li
                      key={`${w.subject}-${w.line ?? ''}-${i}`}
                      className="rounded-sm border border-border bg-surface-2 px-2 py-0.5 font-mono text-caption text-text-2"
                    >
                      {w.subject}
                      {w.line ? ` · ${t('pedagogy.warnings.line', { line: w.line })}` : ''}
                    </li>
                  ))}
                  {items.length > visible.length ? (
                    <li className="px-1 text-caption text-text-3">
                      {t('pedagogy.warnings.more', { count: items.length - visible.length })}
                    </li>
                  ) : null}
                </ul>
              </section>
            );
          })}
          {warnings.length > SHOWN && !all ? (
            <Button variant="ghost" size="sm" className="self-start" onClick={() => setAll(true)}>
              {t('pedagogy.warnings.showAll')}
            </Button>
          ) : null}
        </div>
      )}
    </ChartFrame>
  );
}
