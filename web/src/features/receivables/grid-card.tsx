import { RotateCcw, Save } from 'lucide-react';
import { useState } from 'react';
import type { ProvisionView } from '@/backend/generated/ProvisionView';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { Input } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { parsePercent, scaledToText } from '@/lib/parse-input';
import { BUCKET_KEYS } from './format';
import { useProvisionGridSave } from './use-receivables';

/** Default rates of the grid, in basis points (decided by the owner; the core holds the same). */
const DEFAULT_GRID = [0, 0, 0, 0, 2_500, 5_000, 10_000];

/**
 * Provision rate per aging bucket. Editable by the group administrator and
 * controller; the core checks that the rates never decrease with age.
 */
export function GridCard({ view }: { view: ProvisionView }) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const save = useProvisionGridSave();
  const [texts, setTexts] = useState(() => view.grid.map((r) => scaledToText(r)));
  const parsed = texts.map((s) => parsePercent(s));
  const invalid = parsed.map((b) => b === null || b > 10_000);
  const grid = parsed.map((b) => b ?? 0);
  const changed = grid.some((b, i) => b !== view.grid[i]);
  const submit = (next: number[]) =>
    save.mutate(
      { grid: next },
      {
        onSuccess: () => {
          setTexts(next.map((r) => scaledToText(r)));
          push({ text: t('receivables.grid.saved') });
        },
        onError: (e) => push({ text: errorMessage(t, e) }),
      },
    );
  return (
    <ChartFrame
      title={t('receivables.grid.title')}
      subtitle={t(view.defaultGrid ? 'receivables.grid.subtitleDefault' : 'receivables.grid.subtitle')}
      source={t('receivables.grid.source')}
      figure={t('receivables.figure', { n: 7 })}
      titleId="rc-grid-title"
    >
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-4 lg:grid-cols-7" data-testid="rc-grid">
        {BUCKET_KEYS.map((k, i) => (
          <label key={k} className="flex flex-col gap-1 rounded-md border border-border bg-surface px-3 py-2">
            <span className="text-caption text-text-3">{tc(`receivables.buckets.${k}`)}</span>
            {view.canEditGrid ? (
              <span className="inline-flex items-center gap-1">
                <Input
                  value={texts[i] ?? ''}
                  inputMode="decimal"
                  invalid={invalid[i] ?? false}
                  className="h-8 w-full text-end tabular"
                  data-testid={`rc-grid-${i}`}
                  disabled={save.isPending}
                  onChange={(e) => setTexts((all) => all.map((s, j) => (j === i ? e.target.value : s)))}
                />
                <span className="text-text-3">%</span>
              </span>
            ) : (
              <span className="text-h3 tabular" data-testid={`rc-grid-${i}`}>
                {formatBps(view.grid[i])}
              </span>
            )}
          </label>
        ))}
      </div>
      {view.canEditGrid ? (
        <div className="mt-4 flex flex-wrap justify-end gap-2">
          <Button
            variant="ghost"
            disabled={save.isPending || view.defaultGrid}
            onClick={() => submit(DEFAULT_GRID)}
            data-testid="rc-grid-reset"
          >
            <RotateCcw className="size-4" aria-hidden="true" />
            {t('receivables.grid.reset')}
          </Button>
          <Button
            disabled={save.isPending || !changed || invalid.some(Boolean)}
            onClick={() => submit(grid)}
            data-testid="rc-grid-save"
          >
            <Save className="size-4" aria-hidden="true" />
            {t('receivables.grid.save')}
          </Button>
        </div>
      ) : (
        <p className="mt-3 text-small text-text-3">{t('receivables.grid.readOnly')}</p>
      )}
    </ChartFrame>
  );
}
