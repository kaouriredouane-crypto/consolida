import { CheckCircle2, CircleDashed, Link2, Sparkles } from 'lucide-react';
import type { ImportSample } from '@/backend/generated/ImportSample';
import { Button } from '@/components/ui/button';
import { Field, Input, Select } from '@/components/ui/field';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { cn } from '@/lib/cn';
import { formatBps, formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

export function OrientationStep({ sample }: { sample: ImportSample }) {
  const { t, tc } = useCodeT();
  const options = ['MONTHS_IN_COLUMNS', 'MONTHS_IN_ROWS', 'PERIOD_COLUMN'] as const;
  return (
    <div className="flex flex-col gap-5">
      <fieldset>
        <legend className="text-h2 font-semibold">{t('import.orientation.title')}</legend>
        <div role="radiogroup" className="mt-4 grid gap-3 lg:grid-cols-3">
          {options.map((o) => {
            const active = o === sample.orientation;
            return (
              <div
                key={o}
                role="radio"
                aria-checked={active}
                tabIndex={active ? 0 : -1}
                className={cn(
                  'rounded-md border p-4 transition-colors',
                  active ? 'border-accent bg-accent-soft' : 'border-border bg-surface hover:bg-surface-2',
                )}
              >
                {active ? (
                  <StatusChip tone="accent" className="mb-2">
                    {t('import.orientation.detected')}
                  </StatusChip>
                ) : (
                  <span className="mb-2 block h-6" aria-hidden="true" />
                )}
                <p className="text-body font-semibold">{tc(`import.orientation.${o}`)}</p>
                <p className="mt-1 text-small text-text-2">{tc(`import.orientation.${o}_hint`)}</p>
              </div>
            );
          })}
        </div>
      </fieldset>
      <ul className="flex flex-col gap-2 text-small text-text-2">
        <li className="flex items-center gap-2">
          <CheckCircle2 className="size-4 text-positive" aria-hidden="true" />
          {t('import.orientation.header', {
            row: String(sample.headerRow),
            first: String(sample.firstDataRow),
            last: String(sample.lastDataRow),
          })}
        </li>
        <li className="flex items-center gap-2">
          <CheckCircle2 className="size-4 text-positive" aria-hidden="true" />
          {t('import.orientation.months')}
        </li>
      </ul>
      <div className="flex flex-wrap gap-1.5">
        {sample.columns
          .filter((c) => c.period)
          .map((c) => (
            <span key={c.source} className="rounded-sm bg-surface-2 px-2 py-1 text-caption text-text-2">
              {c.source} → <span className="font-medium text-text">{c.period}</span>
            </span>
          ))}
      </div>
    </div>
  );
}

export function ColumnsStep({ sample }: { sample: ImportSample }) {
  const { t, tc, locale } = useCodeT();
  const fields = ['ACCOUNT_CODE', 'ACCOUNT_LABEL', 'BU', 'AMOUNT', 'PARTNER_ENTITY', 'IGNORE'] as const;
  return (
    <div>
      <h2 className="text-h2 font-semibold">{t('import.columns.title')}</h2>
      <table className="mt-4 w-full text-body">
        <thead>
          <tr className="border-b border-border text-text-3">
            <th scope="col" className="caption-label py-2 text-start">
              {t('import.columns.source')}
            </th>
            <th scope="col" className="caption-label py-2 text-start">
              {t('import.columns.target')}
            </th>
            <th scope="col" className="caption-label py-2 text-start">
              {t('import.columns.period')}
            </th>
            <th scope="col" className="caption-label py-2 text-end">
              {t('import.columns.confidence')}
            </th>
          </tr>
        </thead>
        <tbody>
          {sample.columns.slice(0, 8).map((c) => (
            <tr key={c.source} className="border-b border-border">
              <th scope="row" className="py-2 pe-3 text-start font-medium">
                {c.source}
              </th>
              <td className="py-2 pe-3">
                <Select
                  aria-label={`${t('import.columns.target')} — ${c.source}`}
                  defaultValue={c.field}
                  className="h-8 max-w-48"
                >
                  {fields.map((f) => (
                    <option key={f} value={f}>
                      {tc(`import.columns.fields.${f}`)}
                    </option>
                  ))}
                </Select>
              </td>
              <td className="py-2 pe-3 text-text-2">{c.period ? formatPeriod(c.period, locale) : '—'}</td>
              <td className="py-2 text-end">
                <StatusChip tone={c.confidenceBps >= 9_000 ? 'positive' : 'warning'}>
                  {formatBps(c.confidenceBps)}
                </StatusChip>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="mt-2 text-caption text-text-3">+ {sample.columns.length - 8} …</p>
    </div>
  );
}

export function ContextStep({ sample, entityName }: { sample: ImportSample; entityName: string }) {
  const { t } = useCodeT();
  return (
    <div className="flex max-w-xl flex-col gap-5">
      <h2 className="text-h2 font-semibold">{t('import.context.title')}</h2>
      <Field label={t('import.context.entity')} help={t('import.context.fixed')}>
        {(p) => (
          <Input
            id={p.id}
            aria-describedby={p.describedBy}
            readOnly
            value={`${sample.entityCode} · ${entityName}`}
          />
        )}
      </Field>
      <Field label={t('import.context.bu')} help={t('import.context.buFromColumn')}>
        {(p) => (
          <Input
            id={p.id}
            aria-describedby={p.describedBy}
            readOnly
            value="HOSP → Hospitalisation · CONS → Consultations"
          />
        )}
      </Field>
      <div className="grid gap-5 sm:grid-cols-2">
        <Field label={t('import.context.version')}>
          {(p) => <Input id={p.id} readOnly value={t('import.context.versionValue')} />}
        </Field>
        <Field label={t('import.context.year')}>
          {(p) => <Input id={p.id} readOnly value={t('import.context.yearValue')} />}
        </Field>
      </div>
      <p className="flex items-center gap-2 rounded-sm bg-accent-soft px-3 py-2 text-small text-accent">
        <Link2 className="size-4" aria-hidden="true" />
        {t('import.context.partner')}
      </p>
    </div>
  );
}

export function MappingStep({
  sample,
  mapped,
  onMap,
}: {
  sample: ImportSample;
  mapped: Set<string>;
  onMap: (code: string, target: string | null) => void;
}) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const isDone = (code: string, status: string) => status === 'REMEMBERED' || mapped.has(code);
  const done = sample.accounts.filter((a) => isDone(a.sourceCode, a.status)).length;
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <h2 className="text-h2 font-semibold">{t('import.mapping.title')}</h2>
        <p className="text-small text-text-2 tabular" data-testid="mapping-progress">
          {t('import.mapping.progress', { done: String(done), total: String(sample.accounts.length) })}
        </p>
      </div>
      <div className="h-1.5 overflow-hidden rounded-full bg-surface-2" aria-hidden="true">
        <div
          className="h-full rounded-full bg-accent transition-[width] duration-200"
          style={{ width: `${(done * 100) / sample.accounts.length}%` }}
        />
      </div>
      <ul className="flex flex-col divide-y divide-border rounded-md border border-border">
        {sample.accounts.map((a) => {
          const ok = isDone(a.sourceCode, a.status);
          const best = a.suggestions[0];
          const status = a.status === 'REMEMBERED' ? 'REMEMBERED' : ok ? 'MAPPED' : a.status;
          return (
            <li key={a.sourceCode} className="flex flex-col gap-2.5 p-4">
              <div className="flex min-w-0 items-baseline justify-between gap-3">
                <p className="truncate text-body font-medium">
                  <span className="text-text-3 tabular">{a.sourceCode}</span> · {a.sourceLabel}
                </p>
                <p className="shrink-0 text-caption text-text-3">
                  {t('import.mapping.rows', { count: String(a.rows) })}
                </p>
              </div>
              <div className="flex flex-wrap items-center gap-2">
                <StatusChip
                  tone={status === 'UNMAPPED' ? 'negative' : status === 'SUGGESTED' ? 'warning' : 'positive'}
                >
                  {tc(`import.mapping.${status}`)}
                </StatusChip>
                {best ? (
                  <span className="inline-flex items-center gap-1.5 rounded-sm border border-border px-2 py-1 text-small">
                    {a.status === 'REMEMBERED' || ok ? (
                      <CheckCircle2 className="size-3.5 text-positive" aria-hidden="true" />
                    ) : (
                      <Sparkles className="size-3.5 text-accent" aria-hidden="true" />
                    )}
                    <span className="tabular text-text-3">{best.accountCode}</span>{' '}
                    {tc(`accounts.${best.accountCode}`)}
                    <span className="text-caption text-text-3">
                      · {t('import.mapping.score', { value: formatBps(best.scoreBps) })}
                    </span>
                  </span>
                ) : null}
                {!ok && best ? (
                  <Button
                    className="ms-auto"
                    size="sm"
                    variant={a.status === 'UNMAPPED' ? 'secondary' : 'primary'}
                    onClick={() => {
                      onMap(a.sourceCode, best.accountCode);
                      push({
                        text: t('import.mapping.toast', {
                          source: a.sourceCode,
                          target: `${best.accountCode} ${tc(`accounts.${best.accountCode}`)}`,
                        }),
                        actionLabel: t('import.mapping.undo'),
                        onAction: () => onMap(a.sourceCode, null),
                      });
                    }}
                  >
                    {t('import.mapping.accept')}
                  </Button>
                ) : null}
              </div>
            </li>
          );
        })}
      </ul>
      {done < sample.accounts.length ? (
        <p className="flex items-center gap-2 text-small text-warning-text">
          <CircleDashed className="size-4" aria-hidden="true" />
          {t('import.mapping.blocking')}
        </p>
      ) : null}
    </div>
  );
}
