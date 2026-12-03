import { useQueryClient } from '@tanstack/react-query';
import { CheckCircle2, Link2, Sparkles } from 'lucide-react';
import { useState } from 'react';
import type { Account } from '@/backend/generated/Account';
import type { UnmappedLine } from '@/backend/generated/UnmappedLine';
import { Button } from '@/components/ui/button';
import { Select } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { SETTINGS_KEY } from '../../settings/use-settings';
import { useWizard } from './store';
import { DriversMapping } from './drivers-mapping';
import { useCheck } from './use-import';

/** One source account without a group account, with its suggestions. */
function Line({
  line,
  accounts,
  canMap,
  onMap,
}: {
  line: UnmappedLine;
  accounts: Account[];
  canMap: boolean;
  onMap: (line: UnmappedLine, account: string) => Promise<void>;
}) {
  const { t, i18n } = useCodeT();
  const en = i18n.language === 'en';
  const label = (code: string) => {
    const a = accounts.find((x) => x.code === code);
    return a ? `${a.code} · ${en ? a.labelEn : a.labelFr}` : code;
  };
  const [target, setTarget] = useState(line.suggestions[0]?.account ?? '');
  const [busy, setBusy] = useState(false);
  const run = async (account: string) => {
    setBusy(true);
    try {
      await onMap(line, account);
    } finally {
      setBusy(false);
    }
  };
  return (
    <li
      className="rounded-md border border-border p-4"
      data-testid={`import-unmapped-${line.code || line.label}`}
    >
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <p className="min-w-0">
          <span className="font-mono text-small text-text-2">{line.code || '—'}</span>{' '}
          <span className="font-medium">{line.label || '—'}</span>
          <span className="ms-2 text-caption text-text-3">{line.entity}</span>
        </p>
        <p className="text-caption text-text-2 tabular">
          {t('import.mapping.rows', { count: String(line.rows) })} · {formatMoney(line.cents)}
        </p>
      </div>
      {line.suggestions.length ? (
        <div className="mt-3 flex flex-wrap gap-2">
          {line.suggestions.map((s) => (
            <Button
              key={s.account}
              variant="secondary"
              size="sm"
              disabled={!canMap || busy}
              onClick={() => void run(s.account)}
              data-testid={`import-suggestion-${s.account}`}
            >
              <Sparkles aria-hidden="true" className="text-accent" />
              {s.account} · {en ? s.labelEn : s.labelFr}
              <span className="text-caption text-text-3">
                {t('import.mapping.score', { value: String(s.score) })}
              </span>
            </Button>
          ))}
        </div>
      ) : null}
      <div className="mt-3 grid gap-2 sm:grid-cols-[1fr_auto]">
        <Select
          aria-label={t('import.mapping.target', { source: line.code || line.label })}
          value={target}
          disabled={!canMap}
          onChange={(e) => setTarget(e.target.value)}
        >
          <option value="">{t('import.mapping.choose')}</option>
          {accounts.map((a) => (
            <option key={a.code} value={a.code}>
              {label(a.code)}
            </option>
          ))}
        </Select>
        <Button disabled={!canMap || !target || busy} onClick={() => void run(target)}>
          <Link2 aria-hidden="true" />
          {t('import.mapping.accept')}
        </Button>
      </div>
    </li>
  );
}

/**
 * Step 6: source accounts without a group account. « Relier » saves an
 * exact mapping rule of the entity (remembered for the next imports).
 */
export function MappingStep({
  accounts,
  canMap,
  policy,
}: {
  accounts: Account[];
  canMap: boolean;
  policy: string;
}) {
  const { t } = useCodeT();
  const { check, config } = useWizard();
  const recheck = useCheck();
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const [error, setError] = useState<string | null>(null);
  if (!check || !config) return null;
  if (config.target === 'DRIVERS') return <DriversMapping check={check} />;
  const leaves = accounts.filter((a) => !accounts.some((b) => b.parent === a.code));
  const onMap = async (line: UnmappedLine, account: string) => {
    setError(null);
    try {
      await rpc({
        cmd: 'saveSetting',
        args: {
          kind: 'MAPPING_RULE',
          data: {
            id: '',
            entity: line.entity,
            priority: 10,
            matchType: 'EXACT',
            matchOn: line.code ? 'CODE' : 'LABEL',
            pattern: line.code || line.label,
            account,
          },
        },
      });
      void client.invalidateQueries({ queryKey: SETTINGS_KEY });
      await recheck.mutateAsync(config);
      push({ text: t('import.mapping.toast', { source: line.code || line.label, target: account }) });
    } catch (e) {
      setError(errorMessage(t, e));
    }
  };
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.mapping.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.mapping.subtitle')}</p>
      </div>
      {check.unmapped.length === 0 ? (
        <p
          className="flex items-center gap-2 rounded-md bg-positive/10 px-4 py-3 text-small text-positive-text"
          data-testid="import-all-mapped"
        >
          <CheckCircle2 className="size-4" aria-hidden="true" />
          {t('import.mapping.allMapped')}
        </p>
      ) : (
        <>
          <p className="text-small text-text-2" data-testid="import-unmapped-count">
            {t(policy === 'BLOCK' ? 'import.mapping.blocking' : 'import.mapping.toClassify', {
              count: String(check.unmapped.length),
            })}
          </p>
          <ul className="flex flex-col gap-3">
            {check.unmapped.map((line) => (
              <Line
                key={`${line.entity}|${line.code}|${line.label}`}
                line={line}
                accounts={leaves}
                canMap={canMap}
                onMap={onMap}
              />
            ))}
          </ul>
        </>
      )}
      {error ? (
        <p role="alert" className="text-small text-negative">
          {error}
        </p>
      ) : null}
      {!canMap ? <p className="text-caption text-text-3">{t('import.mapping.readOnly')}</p> : null}
    </div>
  );
}
