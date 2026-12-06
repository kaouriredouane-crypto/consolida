import type { ViewResult } from '@/backend/generated/ViewResult';
import { VarianceText } from '@/components/ui/variance';
import { useCodeT } from '@/lib/i18n-helpers';
import type { useViewLabels } from './labels';

interface Props {
  result: ViewResult;
  names: { reference: string; compare: string };
  fmt: ReturnType<typeof useViewLabels>;
}

/** Table of a view: one row per key, one column per measure or month, total last. */
export function ViewTable({ result, names, fmt }: Props) {
  const { t } = useCodeT();
  const dims = result.spec.rows;
  const isVariance = (i: number) => {
    const m = result.columns[i]?.measure;
    return m === 'VARIANCE' || m === 'VARIANCE_PCT';
  };
  const cell = (i: number, v: number | null) => {
    const c = result.columns[i];
    if (!c) return null;
    const text = fmt.value(c, v);
    return isVariance(i) && v !== null && v !== 0 ? (
      <VarianceText favorable={v > 0}>{text}</VarianceText>
    ) : (
      text
    );
  };
  return (
    <div
      tabIndex={0}
      className="scroll-region overflow-x-auto rounded-md border border-border bg-surface shadow-card"
    >
      <table className="w-full min-w-[560px] text-body" data-testid="views-table">
        <thead>
          <tr className="border-b border-border">
            {dims.map((d, i) => (
              <th key={i} scope="col" className="px-3 py-2 text-start caption-label text-text-3">
                {fmt.dimTitle(d)}
              </th>
            ))}
            {result.columns.map((c) => (
              <th
                key={c.key}
                scope="col"
                className="whitespace-nowrap px-3 py-2 text-end caption-label text-text-3"
              >
                {fmt.columnLabel(c, names)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {result.rows.map((r) => (
            <tr
              key={r.key.join('|')}
              className="border-b border-border/60 hover:bg-surface-2"
              data-testid="views-row"
            >
              {r.key.map((k, i) => (
                <th key={i} scope="row" className="min-w-40 px-3 py-2 text-start font-medium text-text">
                  {dims[i] ? fmt.dimValue(dims[i], k) : k}
                </th>
              ))}
              {r.values.map((v, i) => (
                <td key={i} className="whitespace-nowrap px-3 py-2 text-end tabular">
                  {cell(i, v)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
        <tfoot>
          <tr className="border-t border-border font-semibold" data-testid="views-total">
            <th scope="row" colSpan={dims.length} className="px-3 py-2.5 text-start text-text">
              {t('common.total')}
            </th>
            {result.total.map((v, i) => (
              <td key={i} className="whitespace-nowrap px-3 py-2.5 text-end tabular">
                {cell(i, v)}
              </td>
            ))}
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
