import { formatCents, formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useDrivers, useWizard } from './store';

/** Step 8: account × month table of what will be written. */
export function PreviewStep() {
  const { t, i18n, locale } = useCodeT();
  const { check } = useWizard();
  const drivers = useDrivers();
  if (!check) return null;
  const { preview } = check;
  const en = i18n.language === 'en';
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.preview.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.preview.subtitle')}</p>
      </div>
      {preview.rows.length === 0 ? (
        <p className="rounded-md bg-surface-2 px-4 py-3 text-small text-text-2">
          {t('import.preview.empty')}
        </p>
      ) : (
        <div className="relative max-h-[520px] overflow-auto rounded-md border border-border">
          <table className="w-full border-collapse text-small" data-testid="import-preview">
            <thead className="sticky top-0 z-10 bg-surface-2 text-caption text-text-2">
              <tr>
                <th scope="col" className="sticky start-0 bg-surface-2 px-3 py-2 text-start font-medium">
                  {drivers ? t('import.drivers.driver') : t('common.account')}
                </th>
                {preview.periods.map((p) => (
                  <th key={p} scope="col" className="px-3 py-2 text-end font-medium whitespace-nowrap">
                    {formatPeriod(p, locale, 'short')}
                  </th>
                ))}
                <th scope="col" className="px-3 py-2 text-end font-semibold text-text">
                  {t('common.total')}
                </th>
              </tr>
            </thead>
            <tbody>
              {preview.rows.map((r) => (
                <tr key={r.account || '_'} className="border-t border-border">
                  <th
                    scope="row"
                    className="sticky start-0 max-w-64 truncate bg-surface px-3 py-2 text-start font-normal"
                  >
                    {r.account ? (
                      <>
                        <span className="me-2 font-mono text-caption text-text-3">{r.account}</span>
                        {en ? r.labelEn : r.labelFr}
                      </>
                    ) : (
                      <span className="text-warning-text">{t('import.preview.toClassify')}</span>
                    )}
                  </th>
                  {r.values.map((v, i) => (
                    <td key={preview.periods[i]} className="px-3 py-2 text-end tabular whitespace-nowrap">
                      {v === 0 ? <span className="text-text-3">–</span> : formatCents(v)}
                    </td>
                  ))}
                  <td className="px-3 py-2 text-end font-medium tabular whitespace-nowrap">
                    {formatCents(r.total)}
                  </td>
                </tr>
              ))}
            </tbody>
            <tfoot>
              <tr className="border-t-2 border-border bg-surface-2 font-semibold">
                <th scope="row" className="sticky start-0 bg-surface-2 px-3 py-2 text-start">
                  {t('common.total')}
                </th>
                {preview.totals.map((v, i) => (
                  <td key={preview.periods[i]} className="px-3 py-2 text-end tabular whitespace-nowrap">
                    {formatCents(v)}
                  </td>
                ))}
                <td
                  className="px-3 py-2 text-end tabular whitespace-nowrap"
                  data-testid="import-preview-total"
                >
                  {formatCents(preview.total)}
                </td>
              </tr>
            </tfoot>
          </table>
        </div>
      )}
      <p className="text-caption text-text-3">{t('import.preview.unit')}</p>
    </div>
  );
}
