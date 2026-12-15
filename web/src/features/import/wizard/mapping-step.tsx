import { useQueryClient } from '@tanstack/react-query';
import { CheckCircle2 } from 'lucide-react';
import { useState } from 'react';
import type { Account } from '@/backend/generated/Account';
import type { UnmappedLine } from '@/backend/generated/UnmappedLine';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { SETTINGS_KEY } from '../../settings/use-settings';
import { useWizard } from './store';
import { DriversMapping } from './drivers-mapping';
import { Line } from './mapping-line';
import { useCheck } from './use-import';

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
  /** Adds the proposed CGNC account to the group chart, then links the line to it. */
  const onCreate = async (line: UnmappedLine, account: Account) => {
    setError(null);
    try {
      await rpc({ cmd: 'saveSetting', args: { kind: 'ACCOUNT', data: account } });
      await client.invalidateQueries({ queryKey: SETTINGS_KEY });
    } catch (e) {
      setError(errorMessage(t, e));
      return;
    }
    await onMap(line, account.code);
  };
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
                onCreate={onCreate}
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
