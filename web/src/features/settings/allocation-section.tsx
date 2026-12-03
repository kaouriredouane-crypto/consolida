import type { AllocationKey } from '@/backend/generated/AllocationKey';
import { StatusChip } from '@/components/ui/status-chip';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { parsePercent, scaledToText } from '@/lib/parse-input';
import { Input } from '@/components/ui/field';
import { RecordFields, type FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { useOptions, type SettingsData } from './settings-data';

/** Target BUs of a key; shares are typed only for the fixed method. */
function TargetsEditor({
  draft,
  setDraft,
  bus,
  setValidity,
}: {
  draft: AllocationKey;
  setDraft: (next: AllocationKey) => void;
  bus: { value: string; label: string }[];
  setValidity: (name: string, ok: boolean) => void;
}) {
  const { t } = useCodeT();
  const fixed = draft.method === 'FIXED';
  const shares = new Map(draft.targets.map((x) => [x.bu, x.shareBps]));
  const total = draft.targets.reduce((sum, x) => sum + (x.shareBps ?? 0), 0);
  const toggle = (bu: string, on: boolean) =>
    setDraft({
      ...draft,
      targets: on
        ? bus
            .filter((b) => b.value === bu || shares.has(b.value))
            .map((b) => ({ bu: b.value, shareBps: shares.get(b.value) ?? (fixed ? 0 : null) }))
        : draft.targets.filter((x) => x.bu !== bu),
    });
  return (
    <fieldset className="flex flex-col gap-2" data-testid="allocation-targets">
      <legend className="mb-1 text-small font-medium">{t('settings.allocation.targets')}</legend>
      <div className="flex flex-col divide-y divide-border rounded-sm border border-border">
        {bus
          .filter((b) => b.value !== draft.sourceBu)
          .map((b) => (
            <div key={b.value} className="flex h-10 items-center gap-3 px-3">
              <label className="flex flex-1 items-center gap-2 text-small">
                <input
                  type="checkbox"
                  className="size-4 accent-[var(--accent)]"
                  checked={shares.has(b.value)}
                  onChange={(e) => toggle(b.value, e.target.checked)}
                />
                <span className="truncate">{b.label}</span>
              </label>
              {fixed && shares.has(b.value) ? (
                <Input
                  aria-label={`${t('settings.allocation.share')} ${b.value}`}
                  inputMode="decimal"
                  className="h-8 w-24 text-end tabular"
                  defaultValue={scaledToText(shares.get(b.value) ?? 0)}
                  onChange={(e) => {
                    const v = parsePercent(e.target.value);
                    setValidity(`share-${b.value}`, v !== null);
                    if (v !== null)
                      setDraft({
                        ...draft,
                        targets: draft.targets.map((x) => (x.bu === b.value ? { ...x, shareBps: v } : x)),
                      });
                  }}
                />
              ) : null}
            </div>
          ))}
      </div>
      {fixed ? (
        <p
          className={total === 10_000 ? 'text-caption text-text-2' : 'text-caption text-warning'}
          data-testid="allocation-total"
        >
          {t('settings.allocation.total', { total: formatBps(total) })}
        </p>
      ) : (
        <p className="text-caption text-text-2">
          {t(`settings.allocation.basisHelp.${draft.method === 'DRIVER' ? 'DRIVER' : 'REVENUE'}`)}
        </p>
      )}
    </fieldset>
  );
}

/** Support BU allocation keys and step-down cascade (EX-P23, EX-C22). */
export function AllocationSection(data: SettingsData) {
  const { t, tc } = useCodeT();
  const { bus, drivers, codes } = useOptions(data);
  const supportBus = data.structure.entities.flatMap((n) =>
    n.bus.filter((b) => b.role === 'SUPPORT').map((b) => b.code),
  );
  const sources = bus.filter((b) => supportBus.includes(b.value));
  // Changing the method resets what no longer applies (driver, shares).
  const adjust = (next: AllocationKey, prev: AllocationKey): AllocationKey =>
    next.method === prev.method
      ? next
      : {
          ...next,
          driver: next.method === 'DRIVER' ? (next.driver ?? drivers[0]?.value ?? null) : null,
          targets: next.targets.map((x) => ({
            ...x,
            shareBps: next.method === 'FIXED' ? (x.shareBps ?? 0) : null,
          })),
        };
  const fields = (draft: AllocationKey): FieldSpec<AllocationKey>[] => [
    {
      name: 'code',
      label: t('settings.fields.code'),
      type: 'text',
      maxLength: 20,
      upper: true,
      locked: true,
      mono: true,
    },
    { name: 'cascadeOrder', label: t('settings.fields.cascadeOrder'), type: 'int', min: 1 },
    { name: 'name', label: t('settings.fields.name'), type: 'text', wide: true },
    {
      name: 'sourceBu',
      label: t('settings.fields.sourceBu'),
      type: 'select',
      options: sources.length ? sources : bus,
      wide: true,
    },
    {
      name: 'method',
      label: t('settings.fields.method'),
      type: 'select',
      options: codes('settings.methods', ['DRIVER', 'REVENUE', 'FIXED']),
    },
    ...(draft.method === 'DRIVER'
      ? [
          {
            name: 'driver',
            label: t('settings.fields.driver'),
            type: 'select',
            options: drivers,
          } as FieldSpec<AllocationKey>,
        ]
      : []),
    { name: 'active', label: t('settings.fields.active'), type: 'check' },
  ];
  return (
    <RecordSection<AllocationKey>
      id="allocation"
      kind="ALLOCATION_KEY"
      rows={[...data.view.settings.allocationKeys].sort((a, b) => a.cascadeOrder - b.cascadeOrder)}
      keyOf={(k) => k.code}
      canEdit={data.canEdit}
      minWidth={760}
      blank={() => ({
        code: '',
        name: '',
        method: 'REVENUE',
        driver: null,
        sourceBu: sources[0]?.value ?? '',
        targets: [],
        cascadeOrder: data.view.settings.allocationKeys.length + 1,
        active: true,
      })}
      renderForm={(draft, setDraft, isNew, setValidity) => (
        <>
          <RecordFields
            fields={fields(draft)}
            value={draft}
            isNew={isNew}
            onChange={(next) => setDraft(adjust(next, draft))}
            onValidity={setValidity}
          />
          <TargetsEditor
            key={`${draft.method}-${draft.sourceBu}`}
            draft={draft}
            setDraft={setDraft}
            bus={bus}
            setValidity={setValidity}
          />
        </>
      )}
      columns={[
        {
          key: 'order',
          header: t('settings.fields.cascadeOrder'),
          cell: (k) => k.cascadeOrder,
          className: 'tabular w-20',
        },
        {
          key: 'name',
          header: t('settings.fields.name'),
          cell: (k) => (
            <>
              {k.name} <span className="text-caption font-normal text-text-3">{k.code}</span>
            </>
          ),
        },
        {
          key: 'source',
          header: t('settings.fields.sourceBu'),
          cell: (k) => k.sourceBu,
          className: 'font-mono',
        },
        {
          key: 'method',
          header: t('settings.fields.method'),
          cell: (k) => `${tc(`settings.methods.${k.method}`)}${k.driver ? ` · ${k.driver}` : ''}`,
          className: 'text-text-2',
        },
        {
          key: 'targets',
          header: t('settings.allocation.targets'),
          cell: (k) => k.targets.map((x) => x.bu).join(', '),
          className: 'text-text-2',
        },
        {
          key: 'active',
          header: t('settings.fields.active'),
          cell: (k) => (
            <StatusChip tone={k.active ? 'positive' : 'neutral'}>
              {k.active ? t('settings.yes') : t('settings.no')}
            </StatusChip>
          ),
        },
      ]}
    />
  );
}
