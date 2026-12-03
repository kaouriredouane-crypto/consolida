import { CheckCircle2, Sparkles, XCircle } from 'lucide-react';
import { Link } from '@tanstack/react-router';
import type { ImportCheck } from '@/backend/generated/ImportCheck';
import { formatCents } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/**
 * Step 6 for a sheet of driver quantities: the drivers are recognised by
 * their code or their label; an unknown one blocks (no « à classer »).
 */
export function DriversMapping({ check }: { check: ImportCheck }) {
  const { t, i18n } = useCodeT();
  const en = i18n.language === 'en';
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.drivers.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.drivers.subtitle')}</p>
      </div>
      {check.unmapped.length === 0 ? (
        <p
          className="flex items-center gap-2 rounded-md bg-positive/10 px-4 py-3 text-small text-positive-text"
          data-testid="import-all-mapped"
        >
          <CheckCircle2 className="size-4" aria-hidden="true" />
          {t('import.drivers.allKnown')}
        </p>
      ) : (
        <>
          <p className="text-small text-text-2" data-testid="import-unmapped-count">
            {t('import.drivers.unknown', { count: String(check.unmapped.length) })}{' '}
            <Link
              to="/settings/drivers"
              className="font-medium text-accent underline-offset-2 hover:underline"
            >
              {t('import.drivers.manage')}
            </Link>
          </p>
          <ul className="flex flex-col gap-3">
            {check.unmapped.map((line) => (
              <li
                key={`${line.entity}|${line.code}|${line.label}`}
                className="rounded-md border border-border p-4"
                data-testid={`import-unmapped-${line.code || line.label}`}
              >
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                  <p className="flex min-w-0 items-center gap-2">
                    <XCircle className="size-4 shrink-0 text-negative" aria-hidden="true" />
                    <span className="font-mono text-small text-text-2">{line.code || '—'}</span>
                    <span className="font-medium">{line.label || '—'}</span>
                  </p>
                  <p className="text-caption text-text-2 tabular">
                    {t('import.mapping.rows', { count: String(line.rows) })} · {formatCents(line.cents)}
                  </p>
                </div>
                {line.suggestions.length ? (
                  <p className="mt-2 flex flex-wrap items-center gap-1.5 text-small text-text-2">
                    <Sparkles className="size-4 text-accent" aria-hidden="true" />
                    {t('import.drivers.maybe')}{' '}
                    {line.suggestions.map((s) => (
                      <span
                        key={s.account}
                        className="rounded-sm bg-surface-2 px-2 py-0.5 font-medium text-text"
                      >
                        {s.account} · {en ? s.labelEn : s.labelFr}
                      </span>
                    ))}
                  </p>
                ) : null}
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}
