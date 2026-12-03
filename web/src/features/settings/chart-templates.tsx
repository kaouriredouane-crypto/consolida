import { useMutation, useQueryClient } from '@tanstack/react-query';
import { Check } from 'lucide-react';
import { useState } from 'react';
import type { ChartTemplate } from '@/backend/generated/ChartTemplate';
import type { ImportReport } from '@/backend/generated/ImportReport';
import type { StructureView } from '@/backend/generated/StructureView';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { SETTINGS_KEY } from './use-settings';

export const CHART_TEMPLATES: ChartTemplate[] = [
  'CGNC_SIMPLIFIED',
  'HIGHER_EDUCATION',
  'CLINIC',
  'GENERIC_INTERNATIONAL',
];

/**
 * Templates proposed for the group: one per sector present among its
 * entities (higher education, health), the CGNC for any other sector or an
 * empty group. A mixed group gets several, merged into one group chart.
 */
export function proposedTemplates(structure: StructureView | undefined): ChartTemplate[] {
  const proposed = new Set<ChartTemplate>();
  for (const { entity } of structure?.entities ?? []) {
    proposed.add(
      entity.sector === 'HIGHER_EDUCATION'
        ? 'HIGHER_EDUCATION'
        : entity.sector === 'HEALTH'
          ? 'CLINIC'
          : 'CGNC_SIMPLIFIED',
    );
  }
  if (proposed.size === 0) proposed.add('CGNC_SIMPLIFIED');
  return CHART_TEMPLATES.filter((t) => proposed.has(t));
}

/**
 * Chart templates to tick, then added together to the single group chart:
 * codes already present are kept (never overwritten), so a mixed group
 * combines its sectors' templates without duplicates.
 */
export function ChartTemplates({
  structure,
  testId,
}: {
  structure: StructureView | undefined;
  testId: string;
}) {
  const { t, tc } = useCodeT();
  const client = useQueryClient();
  const proposed = proposedTemplates(structure);
  const [selected, setSelected] = useState<Set<ChartTemplate>>(new Set(proposed));
  const apply = useMutation({
    mutationFn: async () => {
      const total = { imported: 0, skipped: 0 };
      for (const template of CHART_TEMPLATES.filter((x) => selected.has(x))) {
        const r = await rpc<ImportReport>({ cmd: 'applyChartTemplate', args: { template } });
        total.imported += r.imported;
        total.skipped += r.skipped;
      }
      return total;
    },
    onSuccess: () => void client.invalidateQueries({ queryKey: SETTINGS_KEY }),
  });
  const toggle = (v: ChartTemplate) =>
    setSelected((s) => {
      const next = new Set(s);
      if (next.has(v)) next.delete(v);
      else next.add(v);
      return next;
    });
  return (
    <div className="flex flex-col gap-4" data-testid={testId}>
      <p className="text-small text-text-2">{t('settings.accounts.templatesHint')}</p>
      <div
        role="group"
        aria-label={t('settings.accounts.templates')}
        className="grid grid-cols-1 gap-2 sm:grid-cols-2"
      >
        {CHART_TEMPLATES.map((v) => {
          const on = selected.has(v);
          return (
            <label
              key={v}
              className={cn(
                'flex cursor-pointer items-start gap-3 rounded-md border p-4 transition-colors',
                on ? 'border-accent bg-accent-soft' : 'border-border hover:bg-surface-2',
              )}
            >
              <input
                type="checkbox"
                className="mt-0.5 size-4 shrink-0 accent-[var(--accent)]"
                checked={on}
                onChange={() => toggle(v)}
                data-testid={`template-${v}`}
              />
              <span className="flex min-w-0 flex-col gap-1">
                <span className="text-body font-medium">{tc(`settings.chartTemplates.${v}`)}</span>
                <span className="text-caption text-text-2">
                  {proposed.includes(v) ? t('setup.proposed') : tc(`setup.templateHint.${v}`)}
                </span>
              </span>
            </label>
          );
        })}
      </div>
      <Button
        className="self-start"
        disabled={apply.isPending || selected.size === 0}
        onClick={() => apply.mutate()}
        data-testid="template-apply"
      >
        {t('settings.accounts.templateApply', { count: selected.size })}
      </Button>
      {apply.data ? (
        <p className="flex items-center gap-2 text-small text-positive-text" role="status">
          <Check className="size-4" aria-hidden="true" />
          {t('settings.templateDone', { imported: apply.data.imported, skipped: apply.data.skipped })}
        </p>
      ) : null}
      {apply.error ? (
        <p role="alert" className="text-small text-negative">
          {errorMessage(t, apply.error)}
        </p>
      ) : null}
    </div>
  );
}
