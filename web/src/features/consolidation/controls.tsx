import type { ConsolidationRequest } from '@/backend/generated/ConsolidationRequest';
import type { Dim } from '@/backend/generated/Dim';
import type { Perimeter } from '@/backend/generated/Perimeter';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { Field, Input, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters, type ConsolidationMode } from '@/stores/filters';

/** Page-level choices (the mode, allocation and unit are the common filters). */
export interface Choices {
  /** `HOLDING`, `E:<entity>` or `G:<group>`. */
  perimeter: string;
  from: string;
  to: string;
  versions: string[];
}

/** At most three versions side by side. */
export const MAX_COMPARED = 3;

const pad = (m: number) => String(m).padStart(2, '0');

/** Months of a fiscal year, from the first entity's fiscal start month. */
export function fiscalRange(fiscalYear: number, startMonth: number): { from: string; to: string } {
  if (startMonth <= 1) return { from: `${fiscalYear}-01`, to: `${fiscalYear}-12` };
  return { from: `${fiscalYear - 1}-${pad(startMonth)}`, to: `${fiscalYear}-${pad(startMonth - 1)}` };
}

/** Latest fiscal year, actual first then budgets (EX-D00 default). */
export function defaultChoices(view: SettingsView, structure: StructureView): Choices {
  const versions = view.settings.versions;
  const year = Math.max(0, ...versions.map((v) => v.fiscalYear));
  const order = ['REALISE', 'BUDGET_INITIAL', 'BUDGET_REVISE', 'ATTERRISSAGE'];
  const rank = (kind: string) => (order.includes(kind) ? order.indexOf(kind) : order.length);
  const picked = versions
    .filter((v) => v.fiscalYear === year)
    .sort((a, b) => rank(a.kind) - rank(b.kind))
    .slice(0, 2)
    .map((v) => v.code);
  const start = structure.entities[0]?.entity.fyStartMonth ?? 1;
  return { perimeter: 'HOLDING', versions: picked, ...fiscalRange(year || new Date().getFullYear(), start) };
}

function perimeterOf(code: string): Perimeter {
  if (code.startsWith('E:')) return { kind: 'ENTITIES', codes: [code.slice(2)] };
  if (code.startsWith('G:')) return { kind: 'GROUP', code: code.slice(2) };
  return { kind: 'HOLDING' };
}

/** Builds the core request; null while the choices are incomplete. */
export function toRequest(
  c: Choices,
  mode: ConsolidationMode,
  allocation: boolean,
  dims: Dim[],
): ConsolidationRequest | null {
  if (!c.from || !c.to || c.from > c.to || c.versions.length === 0) return null;
  return {
    perimeter: perimeterOf(c.perimeter),
    from: c.from,
    to: c.to,
    versions: c.versions,
    mode: mode === 'consolidated' ? 'CONSOLIDATED' : 'AGGREGATED',
    allocation,
    dims,
    alignTo: null,
  };
}

interface ControlsProps {
  view: SettingsView;
  structure: StructureView;
  value: Choices;
  onChange: (value: Choices) => void;
}

/** Perimeter, months, versions, mode and allocation of the page. */
export function ConsolidationControls({ view, structure, value, onChange }: ControlsProps) {
  const { t } = useCodeT();
  const { mode, setMode, allocation, setAllocation } = useFilters();
  // Only the groups whose entities are all visible to the user.
  const visible = new Set(structure.entities.map((n) => n.entity.code));
  const groups = view.settings.groups.filter((g) => g.members.every((m) => visible.has(m)));
  const toggle = (code: string) => {
    const has = value.versions.includes(code);
    if (!has && value.versions.length >= MAX_COMPARED) return;
    onChange({
      ...value,
      versions: has ? value.versions.filter((v) => v !== code) : [...value.versions, code],
    });
  };
  return (
    <section
      aria-label={t('consolidation.controls')}
      className="flex flex-col gap-4 rounded-md border border-border bg-surface p-4 shadow-card"
      data-testid="conso-controls"
    >
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <Field label={t('filters.scope')}>
          {(p) => (
            <Select
              {...p}
              value={value.perimeter}
              onChange={(e) => onChange({ ...value, perimeter: e.target.value })}
              data-testid="conso-perimeter"
            >
              <option value="HOLDING">{t('consolidation.holding')}</option>
              {groups.length > 0 ? (
                <optgroup label={t('consolidation.groups')}>
                  {groups.map((g) => (
                    <option key={g.code} value={`G:${g.code}`}>
                      {g.name}
                    </option>
                  ))}
                </optgroup>
              ) : null}
              <optgroup label={t('consolidation.entities')}>
                {structure.entities.map((n) => (
                  <option key={n.entity.code} value={`E:${n.entity.code}`}>
                    {n.entity.name}
                  </option>
                ))}
              </optgroup>
            </Select>
          )}
        </Field>
        <Field label={t('consolidation.from')}>
          {(p) => (
            <Input
              {...p}
              type="month"
              value={value.from}
              max={value.to}
              onChange={(e) => onChange({ ...value, from: e.target.value })}
              data-testid="conso-from"
            />
          )}
        </Field>
        <Field label={t('consolidation.to')}>
          {(p) => (
            <Input
              {...p}
              type="month"
              value={value.to}
              min={value.from}
              onChange={(e) => onChange({ ...value, to: e.target.value })}
              data-testid="conso-to"
            />
          )}
        </Field>
        <div className="flex flex-col gap-2">
          <span className="text-small font-medium text-text">{t('filters.allocation')}</span>
          <SegmentedControl<'before' | 'after'>
            label={t('filters.allocation')}
            value={allocation ? 'after' : 'before'}
            onChange={(v) => setAllocation(v === 'after')}
            testId="conso-allocation"
            options={[
              { value: 'before', label: t('filters.before') },
              { value: 'after', label: t('filters.after') },
            ]}
          />
        </div>
      </div>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <fieldset className="flex flex-wrap items-center gap-2" data-testid="conso-versions">
          <legend className="sr-only">{t('filters.versions')}</legend>
          <span className="me-1 text-small font-medium text-text" aria-hidden="true">
            {t('filters.versions')}
          </span>
          {view.settings.versions.map((v) => {
            const on = value.versions.includes(v.code);
            return (
              <button
                key={v.code}
                type="button"
                aria-pressed={on}
                onClick={() => toggle(v.code)}
                disabled={!on && value.versions.length >= MAX_COMPARED}
                className={cn(
                  'h-8 rounded-full border px-3 text-small font-medium transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:opacity-50',
                  on
                    ? 'border-accent bg-accent-soft text-accent'
                    : 'border-border text-text-2 hover:border-text-3',
                )}
              >
                {v.code}
              </button>
            );
          })}
        </fieldset>
        <SegmentedControl<ConsolidationMode>
          label={t('filters.mode')}
          value={mode}
          onChange={setMode}
          testId="conso-mode"
          options={[
            { value: 'aggregated', label: t('filters.aggregated') },
            { value: 'consolidated', label: t('filters.consolidated') },
          ]}
        />
      </div>
    </section>
  );
}
