import { useEffect, useId, useState } from 'react';
import type { SectorKpiUnit } from '@/backend/generated/SectorKpiUnit';
import { useKpiPreview } from '@/features/dashboard/use-analytics';
import { useDashboardRequest, useResolvedFilters } from '@/features/dashboard/use-dashboard';
import { formatKpi } from '@/features/kpis/format';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import type { SettingsData } from '../settings-data';

interface Props {
  data: SettingsData;
  formula: string;
  unit: SectorKpiUnit;
  sector: string;
  onChange: (formula: string) => void;
}

const EXAMPLES = [
  'SAFE_DIV(FAM("PERSONNEL"), FAM("REVENUE"))',
  'SAFE_DIV(GRP("TUITION"), AVG(DRV("STUDENTS")))',
  'RUB("EBITDA") - REF(RUB("EBITDA"))',
];

/** Waits for the user to stop typing before asking the core. */
function useSettled<T>(value: T, ms = 350): T {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const id = window.setTimeout(() => setSettled(value), ms);
    return () => window.clearTimeout(id);
  }, [value, ms]);
  return settled;
}

/**
 * Formula of a custom KPI, checked by the core while typing, with its value
 * on the current dashboard filters (EX-K03).
 */
export function FormulaEditor({ data, formula, unit, sector, onChange }: Props) {
  const { t, tc } = useCodeT();
  const id = useId();
  const filters = useDashboardRequest(useResolvedFilters(data.view, data.structure));
  const settled = useSettled(formula);
  const preview = useKpiPreview(
    filters && settled.trim() ? { filters, formula: settled, unit, sector } : null,
  );
  const p = preview.data;
  const error = p?.error ?? null;
  return (
    <div className="flex flex-col gap-2 sm:col-span-2">
      <label htmlFor={id} className="text-small font-medium text-text">
        {t('settings.customKpis.formula')}
      </label>
      <textarea
        id={id}
        rows={3}
        spellCheck={false}
        maxLength={1000}
        value={formula}
        onChange={(e) => onChange(e.target.value)}
        aria-invalid={error ? true : undefined}
        aria-describedby={`${id}-preview`}
        className={cn(
          'w-full rounded-sm border bg-surface px-3 py-2 font-mono text-small text-text',
          'transition-colors duration-150 hover:border-text-3 focus-visible:border-accent',
          error ? 'border-negative' : 'border-border',
        )}
        data-testid="field-formula"
      />
      <details className="text-caption text-text-2">
        <summary className="cursor-pointer select-none">{t('settings.customKpis.syntaxTitle')}</summary>
        <p className="mt-1">{t('settings.customKpis.syntaxBody')}</p>
        <ul className="mt-1 flex flex-col gap-0.5 font-mono">
          {EXAMPLES.map((e) => (
            <li key={e}>
              <button
                type="button"
                className="text-start text-accent hover:underline"
                onClick={() => onChange(e)}
              >
                {e}
              </button>
            </li>
          ))}
        </ul>
      </details>
      <div
        id={`${id}-preview`}
        aria-live="polite"
        className="rounded-sm bg-surface-2 px-3 py-2 text-small"
        data-testid="formula-preview"
      >
        {!filters ? (
          <span className="text-text-3">{t('settings.customKpis.previewUnavailable')}</span>
        ) : !formula.trim() ? (
          <span className="text-text-3">{t('settings.customKpis.previewEmpty')}</span>
        ) : !p || settled !== formula ? (
          <span className="text-text-3">{t('settings.customKpis.previewChecking')}</span>
        ) : error ? (
          <span className="text-negative" data-testid="formula-error">
            {tc(error.key, { detail: error.detail })}{' '}
            <span className="text-text-3">
              {t('settings.customKpis.position', { position: String(error.position + 1) })}
            </span>
          </span>
        ) : (
          <div className="flex flex-col gap-1">
            <span className="text-positive-text" data-testid="formula-ok">
              {t('settings.customKpis.formulaOk')}
            </span>
            <span className="tabular text-text" data-testid="formula-value">
              {t('settings.customKpis.previewValue', {
                compare: filters.compare,
                compareValue: formatKpi({ unit }, p.compare),
                reference: filters.reference,
                referenceValue: formatKpi({ unit }, p.reference),
              })}
            </span>
            <span className="text-caption text-text-3">
              {t('settings.customKpis.previewScope', { count: p.entities })}
            </span>
            {p.missingDrivers.length > 0 ? (
              <span className="text-warning-text">
                {t('settings.customKpis.missingDrivers', { drivers: p.missingDrivers.join(', ') })}
              </span>
            ) : null}
          </div>
        )}
      </div>
    </div>
  );
}
