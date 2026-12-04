import type { CohortCost } from '@/backend/generated/CohortCost';
import type { CostColumn } from '@/backend/generated/CostColumn';
import type { DashColumn } from '@/backend/generated/DashColumn';
import type { NatureCost } from '@/backend/generated/NatureCost';
import type { PermanentRow } from '@/backend/generated/PermanentRow';
import type { VacataireRow } from '@/backend/generated/VacataireRow';
import { formatCompact, formatInteger, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { DataTable, type Column } from './data-table';
import { hours4, ppm, ppmPoints } from './format';

type Row = { key: string; cash: string; valued: string };

/** Cash cost and valued cost side by side (`DASHBOARD`, R-N26 to R-N27). */
export function CompareTable({ cash, valued }: { cash: DashColumn; valued: DashColumn }) {
  const { t } = useCodeT();
  const line = (key: string, f: (d: DashColumn) => string): Row => ({
    key,
    cash: f(cash),
    valued: f(valued),
  });
  const rows: Row[] = [
    line('hours', (d) => hours4(d.hours)),
    line('permHours', (d) => hours4(d.permHours)),
    line('vacHours', (d) => hours4(d.vacHours)),
    line('directorHours', (d) => hours4(d.directorHours)),
    line('vacCost', (d) => formatMoney(d.vacCost)),
    line('permanents', (d) => formatMoney(d.permanents)),
    line('cost', (d) => formatMoney(d.cost)),
    line('students', (d) => formatInteger(d.students)),
    line('hoursPerStudent', (d) => hours4(d.hoursPerStudent)),
    line('costPerStudent', (d) => formatMoney(d.costPerStudent)),
    line('costPerHour', (d) => formatMoney(d.costPerHour)),
    line('permHoursShare', (d) => ppm(d.permHoursSharePpm)),
    line('permValueShare', (d) => ppm(d.permValueSharePpm)),
    line('gap', (d) => ppmPoints(d.gapPpm)),
    line('revenue', (d) => formatMoney(d.revenue)),
    line('margin', (d) => formatMoney(d.margin)),
    line('marginRate', (d) => ppm(d.marginRatePpm)),
  ];
  const columns: Column<Row>[] = [
    { key: 'l', label: '', cell: (r) => t(`pedagogy.nom.rows.${r.key}` as 'pedagogy.nom.rows.cost') },
    { key: 'c', label: t('pedagogy.nom.cash'), numeric: true, cell: (r) => r.cash },
    { key: 'v', label: t('pedagogy.nom.valued'), numeric: true, cell: (r) => r.valued },
  ];
  return (
    <DataTable testId="nom-compare" columns={columns} rows={rows} rowKey={(r) => r.key} minWidth={360} />
  );
}

export function columnLabel(t: ReturnType<typeof useCodeT>['t'], c: CostColumn): string {
  return c.kind === 'SCENARIO'
    ? t('pedagogy.nom.columns.SCENARIO', { rate: formatMoney(c.rateCents ?? 0) })
    : t(`pedagogy.nom.columns.${c.kind}`);
}

/** Full cost by cohort of one column of `COÛT PÉDAGOGIQUE`. */
export function CohortCostTable({ column }: { column: CostColumn }) {
  const { t } = useCodeT();
  const total: CohortCost = {
    ...(column.cohorts[0] as CohortCost),
    year: 0,
    label: t('pedagogy.stat.pole'),
    students: column.cohorts.reduce((a, c) => a + c.students, 0),
    fullCost: column.fullCost,
    margin: column.margin,
  };
  const columns: Column<CohortCost>[] = [
    { key: 'c', label: t('pedagogy.nom.col.cohort'), cell: (c) => c.label },
    {
      key: 'n',
      label: t('pedagogy.stat.col.headcount'),
      numeric: true,
      secondary: true,
      cell: (c) => formatInteger(c.students),
    },
    { key: 'f', label: t('pedagogy.nom.col.fullCost'), numeric: true, cell: (c) => formatMoney(c.fullCost) },
    { key: 'm', label: t('pedagogy.nom.col.margin'), numeric: true, cell: (c) => formatCompact(c.margin) },
  ];
  if (column.cohorts.length === 0) return null;
  return (
    <DataTable
      testId="nom-cohort-costs"
      columns={columns}
      rows={column.cohorts}
      total={total}
      rowKey={(c) => String(c.year)}
      minWidth={360}
    />
  );
}

export function NatureCostTable({ rows }: { rows: NatureCost[] }) {
  const { t } = useCodeT();
  const columns: Column<NatureCost>[] = [
    { key: 'n', label: t('pedagogy.nom.col.nature'), cell: (n) => n.nature },
    { key: 'h', label: t('pedagogy.nom.col.hours'), numeric: true, cell: (n) => hours4(n.hours) },
    { key: 'c', label: t('pedagogy.nom.col.cost'), numeric: true, cell: (n) => formatCompact(n.cost) },
    { key: 's', label: t('pedagogy.nom.col.share'), numeric: true, cell: (n) => ppm(n.sharePpm) },
  ];
  return (
    <DataTable testId="nom-natures" columns={columns} rows={rows} rowKey={(n) => n.nature} minWidth={320} />
  );
}

export function PermanentsTable({ rows }: { rows: PermanentRow[] }) {
  const { t } = useCodeT();
  const columns: Column<PermanentRow>[] = [
    {
      key: 't',
      label: t('pedagogy.nom.col.teacher'),
      cell: (p) => <span className="font-mono">{p.code}</span>,
    },
    {
      key: 'a',
      label: t('pedagogy.nom.col.annualCost'),
      numeric: true,
      secondary: true,
      cell: (p) => formatMoney(p.annualCost),
    },
    {
      key: 'h',
      label: t('pedagogy.nom.col.contractHours'),
      numeric: true,
      cell: (p) => hours4(p.contractHours),
    },
    {
      key: 'e',
      label: t('pedagogy.nom.col.teachingHours'),
      numeric: true,
      cell: (p) => hours4(p.teachingHours),
    },
    {
      key: 'r',
      label: t('pedagogy.nom.col.hourlyCost'),
      numeric: true,
      secondary: true,
      cell: (p) => formatMoney(p.hourlyCost),
    },
    {
      key: 'o',
      label: t('pedagogy.nom.col.offValue'),
      numeric: true,
      cell: (p) => formatCompact(p.offTeachingValue),
    },
  ];
  return <DataTable testId="nom-permanents" columns={columns} rows={rows} rowKey={(p) => p.code} />;
}

export function VacatairesTable({ rows }: { rows: VacataireRow[] }) {
  const { t } = useCodeT();
  const columns: Column<VacataireRow>[] = [
    {
      key: 't',
      label: t('pedagogy.nom.col.teacher'),
      cell: (v) => <span className="font-mono">{v.code}</span>,
    },
    { key: 'r', label: t('pedagogy.nom.col.rate'), numeric: true, cell: (v) => formatMoney(v.netRateCents) },
    { key: 'h', label: t('pedagogy.nom.col.hours'), numeric: true, cell: (v) => hours4(v.hours) },
    { key: 'm', label: t('pedagogy.nom.col.amount'), numeric: true, cell: (v) => formatMoney(v.amount) },
    {
      key: 's',
      label: t('pedagogy.nom.col.share'),
      numeric: true,
      secondary: true,
      cell: (v) => ppm(v.costSharePpm),
    },
  ];
  return (
    <DataTable testId="nom-vacataires" columns={columns} rows={rows} rowKey={(v) => v.code} minWidth={360} />
  );
}
