import { FolderPlus, Link2, Sparkles } from 'lucide-react';
import { useState } from 'react';
import type { Account } from '@/backend/generated/Account';
import type { UnmappedLine } from '@/backend/generated/UnmappedLine';
import { Button } from '@/components/ui/button';
import { Select } from '@/components/ui/field';
import { formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** One source account without a group account, with its suggestions. */
export function Line({
  line,
  accounts,
  canMap,
  onMap,
  onCreate,
}: {
  line: UnmappedLine;
  accounts: Account[];
  canMap: boolean;
  onMap: (line: UnmappedLine, account: string) => Promise<void>;
  onCreate: (line: UnmappedLine, account: Account) => Promise<void>;
}) {
  const { t, i18n } = useCodeT();
  const en = i18n.language === 'en';
  const label = (code: string) => {
    const a = accounts.find((x) => x.code === code);
    return a ? `${a.code} · ${en ? a.labelEn : a.labelFr}` : code;
  };
  const [target, setTarget] = useState(line.suggestions[0]?.account ?? '');
  const [busy, setBusy] = useState(false);
  const run = async (action: () => Promise<void>) => {
    setBusy(true);
    try {
      await action();
    } finally {
      setBusy(false);
    }
  };
  const proposal = line.proposal;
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
              onClick={() => void run(() => onMap(line, s.account))}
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
      {proposal ? (
        <div className="mt-3 flex flex-wrap items-center gap-2">
          <Button
            variant="secondary"
            size="sm"
            disabled={!canMap || busy}
            onClick={() => void run(() => onCreate(line, proposal))}
            data-testid={`import-create-${line.code}`}
          >
            <FolderPlus aria-hidden="true" className="text-accent" />
            {t('import.mapping.create', {
              account: `${proposal.code} · ${en ? proposal.labelEn : proposal.labelFr}`,
            })}
          </Button>
          <span className="text-caption text-text-3">
            {t('import.mapping.createHint', { parent: proposal.parent ? label(proposal.parent) : '—' })}
          </span>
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
        <Button disabled={!canMap || !target || busy} onClick={() => void run(() => onMap(line, target))}>
          <Link2 aria-hidden="true" />
          {t('import.mapping.accept')}
        </Button>
      </div>
    </li>
  );
}
