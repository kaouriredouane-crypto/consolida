import type { ViewResult } from '@/backend/generated/ViewResult';
import { BarChart } from '@/components/charts/bar-chart';
import { HeatmapChart } from '@/components/charts/heatmap-chart';
import { MultiLineChart } from '@/components/charts/multi-line-chart';
import { WaterfallChart } from '@/components/charts/waterfall-chart';
import { formatAmount, formatBps, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import type { useViewLabels } from './labels';

/** Rows drawn at most by a chart (the table shows all of them). */
export const CHART_ROWS = 12;
const WATERFALL_ROWS = 25;

interface Props {
  result: ViewResult;
  names: { reference: string; compare: string };
  fmt: ReturnType<typeof useViewLabels>;
  unit: Unit;
  className: string;
}

function Hint({ text }: { text: string }) {
  return (
    <p
      className="rounded-md border border-dashed border-border px-4 py-6 text-center text-small text-text-2"
      data-testid="views-chart-hint"
    >
      {text}
    </p>
  );
}

/** Chart of a view; the values come from the engine, the chart only draws them. */
export function ViewChart({ result, names, fmt, unit, className }: Props) {
  const { t } = useCodeT();
  const { spec, columns, rows } = result;
  const dims = spec.rows;
  const label = t(`views.visuals.${spec.visual}`);
  const shown = rows.slice(0, CHART_ROWS);
  const pct = columns[0]?.measure === 'VARIANCE_PCT';
  const amount = (v: number) => formatAmount(v, unit);
  const index = (m: string) => columns.findIndex((c) => c.key === m);

  if (spec.visual === 'WATERFALL') {
    const [r, c, v] = [index('REFERENCE'), index('COMPARE'), index('VARIANCE')];
    if (r < 0 || c < 0 || v < 0) return <Hint text={t('views.waterfallNeeds')} />;
    if (rows.length > WATERFALL_ROWS)
      return <Hint text={t('views.waterfallTooMany', { count: WATERFALL_ROWS })} />;
    const steps = [
      { code: 'START', kind: 'START' as const, amount: result.total[r] ?? 0 },
      ...rows.map((row, i) => ({ code: `R${i}`, kind: 'DELTA' as const, amount: row.values[v] ?? 0 })),
      { code: 'END', kind: 'END' as const, amount: result.total[c] ?? 0 },
    ];
    const labelOf = (code: string) => {
      if (code === 'START') return names.reference;
      if (code === 'END') return names.compare;
      const row = rows[Number(code.slice(1))];
      return row ? fmt.rowLabel(dims, row) : code;
    };
    return (
      <div data-testid="views-waterfall">
        <WaterfallChart steps={steps} labelOf={labelOf} label={label} className={className} />
      </div>
    );
  }

  if (spec.visual === 'HEATMAP') {
    const byMonths = spec.columns === 'PERIODS';
    const p = index('VARIANCE_PCT');
    if (byMonths ? !pct : dims.length !== 2 || p < 0) return <Hint text={t('views.heatmapNeeds')} />;
    const rowKeys = byMonths
      ? shown.map((r) => r.key.join('|'))
      : [...new Set(rows.map((r) => r.key[0] ?? ''))].slice(0, CHART_ROWS);
    const colKeys = byMonths
      ? columns.map((c) => c.key)
      : [...new Set(rows.map((r) => r.key[1] ?? ''))].slice(0, 16);
    const points = byMonths
      ? shown.flatMap((r) =>
          columns.map((c, i) => ({ row: r.key.join('|'), column: c.key, bps: r.values[i] ?? null })),
        )
      : rows.map((r) => ({ row: r.key[0] ?? '', column: r.key[1] ?? '', bps: r.values[p] ?? null }));
    const rowLabel = (k: string) =>
      byMonths
        ? fmt.rowLabel(dims, { key: k.split('|'), values: [] })
        : dims[0]
          ? fmt.dimValue(dims[0], k)
          : k;
    const columnLabel = (k: string) => {
      if (byMonths) {
        const c = columns.find((x) => x.key === k);
        return c ? fmt.columnLabel(c, names) : k;
      }
      return dims[1] ? fmt.dimValue(dims[1], k) : k;
    };
    return (
      <div data-testid="views-heatmap">
        <HeatmapChart
          rows={rowKeys}
          columns={colKeys}
          points={points}
          rowLabel={rowLabel}
          columnLabel={columnLabel}
          label={label}
          className={className}
        />
      </div>
    );
  }

  if (spec.columns === 'PERIODS') {
    const categories = columns.map((c) => fmt.columnLabel(c, names));
    const series = shown.map((r) => ({ name: fmt.rowLabel(dims, r), values: r.values }));
    const format = pct ? (v: number) => formatBps(v) : amount;
    return spec.visual === 'LINES' ? (
      <div data-testid="views-lines">
        <MultiLineChart
          categories={categories}
          series={series}
          format={format}
          label={label}
          className={className}
        />
      </div>
    ) : (
      <div data-testid="views-bars">
        <BarChart
          categories={categories}
          series={series.map((s, i) => ({ name: s.name, values: s.values.map((v) => v ?? 0), color: i % 8 }))}
          format={format}
          label={label}
          showLegend
          className={className}
        />
      </div>
    );
  }

  // Measures in columns: amounts only (a percentage has no common scale with them).
  const amountColumns = columns.map((c, i) => [c, i] as const).filter(([c]) => c.measure !== 'VARIANCE_PCT');
  if (amountColumns.length === 0) return <Hint text={t('views.chartAmounts')} />;
  const categories = shown.map((r) => fmt.rowLabel(dims, r));
  const color = (m: string, i: number): number | 'muted' => (m === 'REFERENCE' ? 'muted' : i % 8);
  return spec.visual === 'LINES' ? (
    <div data-testid="views-lines">
      <MultiLineChart
        categories={categories}
        series={amountColumns.map(([c, i]) => ({
          name: fmt.columnLabel(c, names),
          values: shown.map((r) => r.values[i] ?? null),
        }))}
        format={amount}
        label={label}
        className={className}
      />
    </div>
  ) : (
    <div data-testid="views-bars">
      <BarChart
        categories={categories}
        series={amountColumns.map(([c, i], n) => ({
          name: fmt.columnLabel(c, names),
          values: shown.map((r) => r.values[i] ?? 0),
          color: color(c.measure, n),
        }))}
        format={amount}
        label={label}
        horizontal
        showLegend
        className={className}
      />
    </div>
  );
}
