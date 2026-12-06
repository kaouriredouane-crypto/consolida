import type { SettingsView } from '@/backend/generated/SettingsView';
import type { ViewColumns } from '@/backend/generated/ViewColumns';
import type { ViewMeasure } from '@/backend/generated/ViewMeasure';
import type { ViewSpec } from '@/backend/generated/ViewSpec';
import type { ViewVisual } from '@/backend/generated/ViewVisual';
import { Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { dimKey, dimOf, normalize } from './spec';

const MEASURES: ViewMeasure[] = ['REFERENCE', 'COMPARE', 'VARIANCE', 'VARIANCE_PCT'];
const VISUALS: ViewVisual[] = ['TABLE', 'BARS', 'LINES', 'WATERFALL', 'HEATMAP'];

interface Props {
  view: SettingsView;
  labels: Labels;
  spec: ViewSpec;
  onChange: (spec: ViewSpec) => void;
}

function Chip({
  on,
  onClick,
  children,
  testId,
}: {
  on: boolean;
  onClick: () => void;
  children: string;
  testId?: string;
}) {
  return (
    <button
      type="button"
      aria-pressed={on}
      onClick={onClick}
      data-testid={testId}
      className={cn(
        'min-h-8 rounded-full border px-3 text-small transition-colors focus-visible:outline-2 focus-visible:outline-accent',
        on ? 'border-accent bg-accent-soft text-accent' : 'border-border text-text-2 hover:bg-surface-2',
      )}
    >
      {children}
    </button>
  );
}

/** Choices of a view: rows, columns, measures, families and visual (EX-D11). */
export function ViewBuilder({ view, labels, spec, onChange }: Props) {
  const { t } = useCodeT();
  const set = (patch: Partial<ViewSpec>) => onChange(normalize({ ...spec, ...patch }));
  const dims = [
    { key: 'FAMILY', label: t('views.dims.FAMILY') },
    { key: 'ACCOUNT', label: t('views.dims.ACCOUNT') },
    { key: 'ENTITY', label: t('views.dims.ENTITY') },
    { key: 'BU', label: t('views.dims.BU') },
    ...view.settings.axes.map((a) => ({
      key: `AXIS:${a.code}`,
      label: t('views.dims.AXIS', { axis: a.name }),
    })),
  ];
  const first = spec.rows[0] ? dimKey(spec.rows[0]) : 'ENTITY';
  const second = spec.rows[1] ? dimKey(spec.rows[1]) : '';
  const setRows = (a: string, b: string) => {
    const rows = [dimOf(a), b && b !== a ? dimOf(b) : null].filter((d) => d !== null);
    set({ rows });
  };
  const families = [...new Set(view.settings.accounts.map((a) => a.family))];
  const toggle = <T,>(xs: T[], x: T) => (xs.includes(x) ? xs.filter((y) => y !== x) : [...xs, x]);
  const label = 'caption-label text-text-3';
  return (
    <section
      className="flex flex-col gap-4 rounded-md border border-border bg-surface p-4 shadow-card sm:p-5"
      aria-label={t('views.current')}
      data-testid="views-builder"
    >
      <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
        <label className="flex flex-col gap-1">
          <span className={label}>{t('views.rows')}</span>
          <Select value={first} onChange={(e) => setRows(e.target.value, second)} data-testid="views-row1">
            {dims.map((d) => (
              <option key={d.key} value={d.key}>
                {d.label}
              </option>
            ))}
          </Select>
        </label>
        <label className="flex flex-col gap-1">
          <span className={label}>{t('views.rows2')}</span>
          <Select value={second} onChange={(e) => setRows(first, e.target.value)} data-testid="views-row2">
            <option value="">{t('views.none')}</option>
            {dims
              .filter((d) => d.key !== first)
              .map((d) => (
                <option key={d.key} value={d.key}>
                  {d.label}
                </option>
              ))}
          </Select>
        </label>
        <div className="flex flex-col gap-1">
          <span className={label}>{t('views.columns')}</span>
          <SegmentedControl<ViewColumns>
            label={t('views.columns')}
            value={spec.columns}
            onChange={(columns) => set({ columns })}
            options={(['MEASURES', 'PERIODS'] as const).map((v) => ({
              value: v,
              label: t(`views.columnsKinds.${v}`),
            }))}
            testId="views-columns"
          />
        </div>
        <label className="flex flex-col gap-1">
          <span className={label}>{t('views.visual')}</span>
          <Select
            value={spec.visual}
            onChange={(e) => set({ visual: e.target.value as ViewVisual })}
            data-testid="views-visual"
          >
            {VISUALS.map((v) => (
              <option
                key={v}
                value={v}
                disabled={v === 'WATERFALL' && (spec.rows.length !== 1 || spec.columns !== 'MEASURES')}
              >
                {t(`views.visuals.${v}`)}
              </option>
            ))}
          </Select>
        </label>
      </div>
      <div className="flex flex-col gap-2">
        <span className={label}>{t('views.measures')}</span>
        <div className="flex flex-wrap gap-2" data-testid="views-measures">
          {MEASURES.map((m) => (
            <Chip
              key={m}
              on={spec.measures.includes(m)}
              onClick={() =>
                set({ measures: MEASURES.filter((x) => (x === m) !== spec.measures.includes(x)) })
              }
              testId={`views-measure-${m}`}
            >
              {t(`views.measureKinds.${m}`)}
            </Chip>
          ))}
        </div>
      </div>
      <div className="flex flex-col gap-2">
        <span className={label}>{t('views.families')}</span>
        <div className="flex flex-wrap gap-2" data-testid="views-families">
          <Chip on={spec.families.length === 0} onClick={() => set({ families: [] })}>
            {t('views.allFamilies')}
          </Chip>
          {families.map((f) => (
            <Chip
              key={f}
              on={spec.families.includes(f)}
              onClick={() => set({ families: toggle(spec.families, f) })}
              testId={`views-family-${f}`}
            >
              {labels.family(f)}
            </Chip>
          ))}
        </div>
      </div>
      {spec.rows.length !== 1 || spec.columns !== 'MEASURES' ? (
        <p className="text-caption text-text-3">{t('views.waterfallHint')}</p>
      ) : null}
    </section>
  );
}
