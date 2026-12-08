import { Link } from '@tanstack/react-router';
import type { StructureView } from '@/backend/generated/StructureView';
import type { Version } from '@/backend/generated/Version';
import { Field, Input, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { columnName, fiscalStart, hasField, UNALLOCATED } from './config';
import { useWizard } from './store';

const FROM_COLUMN = '';

/** Step 5: entity, BU, version and fiscal year the figures belong to. */
export function ContextStep({
  structure,
  versions,
  error,
}: {
  structure: StructureView;
  versions: Version[];
  error: string | null;
}) {
  const { t, tc, locale } = useCodeT();
  const { config, setConfig } = useWizard();
  if (!config) return null;
  const column = (field: 'ENTITY' | 'BU' | 'VERSION') => config.columns.find((c) => c.field === field);
  const fromColumn = (field: 'ENTITY' | 'BU' | 'VERSION') => {
    const c = column(field);
    return c ? t('import.context.fromColumn', { column: `${columnName(c.index)} « ${c.header} »` }) : null;
  };
  const entities = structure.entities.filter((n) => n.entity.active);
  const node = entities.find((n) => n.entity.code === config.entity);
  const bus = node
    ? node.bus.filter((b) => b.active)
    : entities.flatMap((n) => n.bus.filter((b) => b.active));
  const [startYear, startMonth] = config.startPeriod.split('-').map(Number);
  const setStart = (y: number, m: number) =>
    setConfig({ ...config, startPeriod: `${y}-${String(m).padStart(2, '0')}` });
  const months = Array.from({ length: 12 }, (_, i) =>
    new Intl.DateTimeFormat(locale, { month: 'long', timeZone: 'UTC' }).format(
      new Date(Date.UTC(2000, i, 1)),
    ),
  );
  const pickVersion = (code: string) => {
    const v = versions.find((x) => x.code === code);
    const start = v
      ? fiscalStart(v.fiscalYear, node?.entity.fyStartMonth ?? startMonth ?? 1)
      : config.startPeriod;
    setConfig({ ...config, version: code || null, startPeriod: start });
  };
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.context.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.context.subtitle')}</p>
      </div>
      {versions.length === 0 ? (
        <div
          className="rounded-md bg-warning/12 px-4 py-3 text-small"
          role="alert"
          data-testid="import-no-version"
        >
          <p className="font-medium text-warning-text">{t('import.context.noVersion')}</p>
          <Link
            to="/settings/versions"
            className="mt-1 inline-block font-medium text-accent underline-offset-2 hover:underline"
          >
            {t('import.context.createVersion')}
          </Link>
        </div>
      ) : null}
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label={t('import.context.version')} help={fromColumn('VERSION') ?? undefined}>
          {({ id, describedBy }) => (
            <Select
              id={id}
              aria-describedby={describedBy}
              value={config.version ?? FROM_COLUMN}
              onChange={(e) => pickVersion(e.target.value)}
              data-testid="import-version"
            >
              {hasField(config.columns, 'VERSION') || !config.version ? (
                <option value={FROM_COLUMN}>{fromColumn('VERSION') ?? t('import.context.choose')}</option>
              ) : null}
              {versions.map((v) => (
                <option key={v.code} value={v.code} disabled={v.locked}>
                  {v.code} · {v.label} ({tc(`settings.versions.kinds.${v.kind}`)})
                  {v.locked ? ` · ${t('settings.versions.locked')}` : ''}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('import.context.entity')} help={fromColumn('ENTITY') ?? undefined}>
          {({ id, describedBy }) => (
            <Select
              id={id}
              aria-describedby={describedBy}
              value={config.entity ?? FROM_COLUMN}
              onChange={(e) =>
                setConfig({
                  ...config,
                  entity: e.target.value || null,
                  bu: config.bu === UNALLOCATED ? UNALLOCATED : null,
                })
              }
              data-testid="import-entity"
            >
              {hasField(config.columns, 'ENTITY') || !config.entity ? (
                <option value={FROM_COLUMN}>{fromColumn('ENTITY') ?? t('import.context.choose')}</option>
              ) : null}
              {entities.map((n) => (
                <option key={n.entity.code} value={n.entity.code}>
                  {n.entity.code} · {n.entity.name}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field
          label={t('import.context.bu')}
          help={
            fromColumn('BU') ?? (config.bu === UNALLOCATED ? t('import.context.unallocatedHelp') : undefined)
          }
        >
          {({ id, describedBy }) => (
            <Select
              id={id}
              aria-describedby={describedBy}
              value={config.bu ?? FROM_COLUMN}
              onChange={(e) => setConfig({ ...config, bu: e.target.value || null })}
              data-testid="import-bu"
            >
              <option value={FROM_COLUMN}>{fromColumn('BU') ?? t('import.context.choose')}</option>
              {config.target === 'AMOUNTS' && (
                <option value={UNALLOCATED}>{t('import.context.unallocated')}</option>
              )}
              {bus.map((b) => (
                <option key={`${b.entity}-${b.code}`} value={b.code}>
                  {b.code} · {b.name}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <fieldset className="flex flex-col gap-1.5">
          <legend className="mb-1.5 text-small font-medium">{t('import.context.start')}</legend>
          <div className="grid grid-cols-[1fr_96px] gap-2">
            <Select
              aria-label={t('import.context.startMonth')}
              value={startMonth}
              onChange={(e) => setStart(startYear ?? 2027, Number(e.target.value))}
              data-testid="import-start-month"
            >
              {months.map((m, i) => (
                <option key={m} value={i + 1}>
                  {m}
                </option>
              ))}
            </Select>
            <Input
              aria-label={t('import.context.startYear')}
              type="number"
              min={2000}
              max={2100}
              className="tabular"
              value={startYear}
              onChange={(e) => setStart(Number(e.target.value) || 2027, startMonth ?? 1)}
              data-testid="import-start-year"
            />
          </div>
          <p className="text-caption text-text-2">{t('import.context.startHelp')}</p>
        </fieldset>
      </div>
      {error ? (
        <p
          role="alert"
          className="rounded-sm bg-negative/10 px-4 py-2.5 text-small text-negative-text"
          data-testid="import-config-error"
        >
          {error}
        </p>
      ) : null}
    </div>
  );
}
