import { useState } from 'react';
import type { KpiImportItem } from '@/backend/generated/KpiImportItem';
import type { KpiImportPreview } from '@/backend/generated/KpiImportPreview';
import { Button } from '@/components/ui/button';
import { SidePanel } from '@/components/ui/side-panel';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  preview: KpiImportPreview | null;
  pending: boolean;
  error: string | null;
  onApply: (replace: string[]) => void;
  onClose: () => void;
}

const key = (i: KpiImportItem) => `${i.isGroup ? 'GROUP' : 'KPI'}:${i.code}`;

const TONE: Record<KpiImportItem['status'], string> = {
  NEW: 'bg-positive/10 text-positive-text',
  SAME: 'bg-surface-2 text-text-2',
  DIFFERENT: 'bg-warning/10 text-warning-text',
  INVALID: 'bg-negative/10 text-negative-text',
};

/**
 * Preview of a KPI file before import (decision of 05/12/2026): new items
 * are added, identical ones left, different ones replaced only if ticked,
 * invalid ones never imported. Nothing is written before « Importer ».
 */
export function KpiImportPanel({ preview, pending, error, onApply, onClose }: Props) {
  const { t, tc, i18n } = useCodeT();
  const en = i18n.language === 'en';
  const [replace, setReplace] = useState<Set<string>>(new Set());
  if (!preview) return null;
  const items = preview.items;
  const importable = items.filter(
    (i) => i.status === 'NEW' || (i.status === 'DIFFERENT' && replace.has(key(i))),
  ).length;
  const reason = (i: KpiImportItem) =>
    i.formulaError ? tc(i.formulaError.key, { detail: i.formulaError.detail }) : i.error ? tc(i.error) : null;
  return (
    <SidePanel
      open
      onOpenChange={(o) => (o ? undefined : onClose())}
      title={t('kpiFile.previewTitle')}
      description={t('kpiFile.previewBody')}
    >
      <div className="flex flex-col gap-4" data-testid="kpi-import-panel">
        {preview.error ? (
          <p role="alert" className="text-body text-negative" data-testid="kpi-import-error">
            {tc(preview.error)}
          </p>
        ) : (
          <ul className="flex flex-col divide-y divide-border rounded-md border border-border">
            {items.map((i) => (
              <li key={key(i)} className="flex flex-col gap-1 px-3 py-2.5" data-testid="kpi-import-item">
                <div className="flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <p className="caption-label text-text-3">
                      {t(i.isGroup ? 'kpiFile.group' : 'kpiFile.kpi')} ·{' '}
                      <span className="font-mono">{i.code}</span>
                    </p>
                    <p className="truncate text-body font-medium text-text">{en ? i.labelEn : i.labelFr}</p>
                  </div>
                  <span
                    className={cn(
                      'shrink-0 rounded-sm px-1.5 py-0.5 text-caption font-semibold',
                      TONE[i.status],
                    )}
                    data-testid="kpi-import-status"
                  >
                    {t(`kpiFile.status.${i.status}`)}
                  </span>
                </div>
                {i.formula ? (
                  <code className="truncate font-mono text-caption text-text-2" title={i.formula}>
                    {i.formula}
                  </code>
                ) : null}
                {i.status === 'INVALID' && reason(i) ? (
                  <p className="text-caption text-negative">{reason(i)}</p>
                ) : null}
                {i.status === 'DIFFERENT' ? (
                  <label className="flex items-center gap-2 text-small text-text">
                    <input
                      type="checkbox"
                      className="size-4 accent-[var(--accent)]"
                      checked={replace.has(key(i))}
                      onChange={(e) => {
                        const next = new Set(replace);
                        if (e.target.checked) next.add(key(i));
                        else next.delete(key(i));
                        setReplace(next);
                      }}
                      data-testid="kpi-import-replace"
                    />
                    {t('kpiFile.replace')}
                  </label>
                ) : null}
              </li>
            ))}
          </ul>
        )}
        {error ? (
          <p role="alert" className="text-small text-negative">
            {error}
          </p>
        ) : null}
        <div className="flex justify-end gap-2">
          <Button variant="secondary" onClick={onClose}>
            {t('settings.cancel')}
          </Button>
          <Button
            onClick={() => onApply([...replace])}
            disabled={pending || importable === 0 || preview.error !== null}
            data-testid="kpi-import-apply"
          >
            {t('kpiFile.apply', { count: importable })}
          </Button>
        </div>
      </div>
    </SidePanel>
  );
}
