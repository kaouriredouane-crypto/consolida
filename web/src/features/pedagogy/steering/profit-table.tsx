import type { ProfitRow } from '@/backend/generated/ProfitRow';
import { StatusChip } from '@/components/ui/status-chip';
import { formatCompact, formatInteger, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { DataTable, type Column } from '../data-table';
import { ppm } from '../format';
import { BreakEvenBar } from './break-even-bar';

interface ProfitTableProps {
  rows: ProfitRow[];
  total?: ProfitRow | undefined;
  /** Label of the first column (program or cohort). */
  head: string;
  totalLabel: string;
  testId: string;
}

/** Margin and break-even headcount by program or by cohort (v1.1). */
export function ProfitTable({ rows, total, head, totalLabel, testId }: ProfitTableProps) {
  const { t, tc } = useCodeT();
  const na = t('pedagogy.steering.profit.na');
  const naTitle = (r: ProfitRow) => tc(`pedagogy.steering.profit.coverage.${r.coverage}`);
  // A total over programs with different fees has no single fee nor break-even.
  const missing = (r: ProfitRow) =>
    r.coverage === 'FULL' ? (
      <span title={t('pedagogy.steering.profit.mixed')}>—</span>
    ) : (
      <span title={naTitle(r)}>{na}</span>
    );
  const columns: Column<ProfitRow>[] = [
    { key: 'l', label: head, cell: (r) => (r === total ? totalLabel : r.label) },
    {
      key: 'n',
      label: t('pedagogy.steering.profit.col.headcount'),
      numeric: true,
      cell: (r) => formatInteger(r.headcount),
    },
    {
      key: 'f',
      label: t('pedagogy.steering.profit.col.fee'),
      numeric: true,
      secondary: true,
      cell: (r) => (r.fee === null ? missing(r) : formatMoney(r.fee)),
    },
    {
      key: 'r',
      label: t('pedagogy.steering.profit.col.revenue'),
      numeric: true,
      secondary: true,
      cell: (r) => (r.coverage === 'NO_REVENUE' ? na : formatCompact(r.revenue)),
    },
    {
      key: 'c',
      label: t('pedagogy.steering.profit.col.cost'),
      numeric: true,
      secondary: true,
      cell: (r) => formatCompact(r.cost),
    },
    {
      key: 'm',
      label: t('pedagogy.steering.profit.col.margin'),
      numeric: true,
      cell: (r) =>
        r.margin === null ? (
          <span title={naTitle(r)}>{na}</span>
        ) : (
          <span className={r.margin < 0 ? 'text-negative-text' : undefined} title={formatMoney(r.margin)}>
            {formatCompact(r.margin)}
          </span>
        ),
    },
    {
      key: 'p',
      label: t('pedagogy.steering.profit.col.rate'),
      numeric: true,
      secondary: true,
      cell: (r) => (r.marginRatePpm === null ? na : ppm(r.marginRatePpm)),
    },
    {
      key: 'b',
      label: t('pedagogy.steering.profit.col.breakEven'),
      numeric: true,
      cell: (r) =>
        r.breakEven === null ? (
          missing(r)
        ) : (
          <span className="inline-flex items-center justify-end gap-2">
            <BreakEvenBar headcount={r.headcount} breakEven={r.breakEven} />
            {formatInteger(r.breakEven)}
          </span>
        ),
    },
    {
      key: 's',
      label: t('pedagogy.steering.profit.col.safety'),
      numeric: true,
      cell: (r) =>
        r.safety === null ? (
          missing(r)
        ) : (
          <StatusChip tone={r.safety < 0 ? 'negative' : 'positive'}>
            {t('pedagogy.steering.profit.students', { count: formatInteger(r.safety, { signed: true }) })}
          </StatusChip>
        ),
    },
  ];
  return (
    <DataTable
      testId={testId}
      columns={columns}
      rows={rows}
      total={total}
      rowKey={(r) => `${r.program ?? ''}|${r.cohort ?? ''}`}
    />
  );
}
