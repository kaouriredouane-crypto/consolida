import { Copy, Lock, Unlock } from 'lucide-react';
import { useState } from 'react';
import type { StatusAction } from '@/backend/generated/StatusAction';
import type { VersionState } from '@/backend/generated/VersionState';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { StatusChip } from '@/components/ui/status-chip';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useCan } from '@/project/use-project';
import type { CommentCell } from '@/features/comments/comments-panel';
import { PendingComments } from './pending-comments';
import { statusTone, useLockVersion, useSetStatus } from './use-workflow';

export interface Labels {
  entity: (code: string) => string;
  account: (code: string) => string;
}

interface DetailProps {
  state: VersionState;
  labels: Labels;
  onComment: (cell: CommentCell) => void;
  onUnlock: () => void;
  onDuplicate: () => void;
}

/** Actions offered on an entity, by status and permission. */
function actionsFor(status: string, hasData: boolean, can: { submit: boolean; validate: boolean }) {
  const out: StatusAction[] = [];
  if (status === 'BROUILLON' && hasData && can.submit) out.push('SUBMIT');
  if (status === 'SOUMIS' && can.validate) out.push('VALIDATE');
  if ((status === 'SOUMIS' || status === 'VALIDE') && can.validate) out.push('REJECT');
  return out;
}

/** Status by entity, actions, mandatory comments, lock and duplication. */
export function VersionDetail({ state, labels, onComment, onUnlock, onDuplicate }: DetailProps) {
  const { t, tc } = useCodeT();
  const can = { submit: useCan('SUBMIT_VERSION'), validate: useCan('VALIDATE_VERSION') };
  const canLock = useCan('LOCK_VERSION');
  const canDuplicate = useCan('MANAGE_STRUCTURE');
  const setStatus = useSetStatus();
  const lock = useLockVersion();
  const [confirmLock, setConfirmLock] = useState(false);
  const [selected, setSelected] = useState<string | null>(null);
  const v = state.version;
  const withData = state.entities.filter((e) => e.hasData);
  const done = withData.filter((e) => e.status === 'VALIDE' || e.status === 'VERROUILLE').length;
  const focus = selected ?? withData.find((e) => e.status === 'SOUMIS')?.entity ?? null;

  return (
    <section
      className="flex flex-col gap-5 rounded-md border border-border bg-surface p-5 shadow-card"
      aria-labelledby="version-detail-title"
      data-testid="version-detail"
    >
      <header className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h2 id="version-detail-title" className="text-h2 font-semibold text-text">
              {v.label} <span className="font-mono text-small font-normal text-text-3">{v.code}</span>
            </h2>
            <StatusChip tone={statusTone(state.status)}>{tc(`workflow.status.${state.status}`)}</StatusChip>
          </div>
          <p className="mt-1 text-small text-text-2">
            {state.reference
              ? t('workflow.reference', { version: state.reference })
              : t('workflow.noReference')}
            {' · '}
            {t('workflow.progress', { done, total: withData.length })}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          {canDuplicate ? (
            <Button variant="secondary" onClick={onDuplicate} data-testid="version-duplicate">
              <Copy aria-hidden="true" />
              {t('workflow.actions.duplicate')}
            </Button>
          ) : null}
          {canLock && v.locked ? (
            <Button variant="secondary" onClick={onUnlock} data-testid="version-unlock">
              <Unlock aria-hidden="true" />
              {t('workflow.actions.unlock')}
            </Button>
          ) : null}
          {canLock && !v.locked ? (
            <Button
              onClick={() => setConfirmLock(true)}
              disabled={withData.length === 0 || done < withData.length}
              title={done < withData.length ? t('workflow.lockHint') : undefined}
              data-testid="version-lock"
            >
              <Lock aria-hidden="true" />
              {t('workflow.actions.lock')}
            </Button>
          ) : null}
        </div>
      </header>
      {canLock && !v.locked && done < withData.length ? (
        <p className="text-caption text-text-3" data-testid="lock-hint">
          {t('workflow.lockHint')}
        </p>
      ) : null}
      {v.locked ? (
        <p className="rounded-md bg-surface-2 px-3 py-2 text-small text-text-2" data-testid="locked-banner">
          {t('workflow.lockedBanner')}
        </p>
      ) : null}
      <div className="relative overflow-x-auto">
        <table className="w-full border-collapse text-body" data-testid="workflow-entities">
          <caption className="sr-only">{t('workflow.entities')}</caption>
          <thead>
            <tr className="border-b border-border text-small text-text-3">
              <th scope="col" className="px-3 py-2 text-start font-medium">
                {t('workflow.entity')}
              </th>
              <th scope="col" className="px-3 py-2 text-start font-medium">
                {t('workflow.statusLabel')}
              </th>
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('workflow.actions.label')}
              </th>
            </tr>
          </thead>
          <tbody>
            {state.entities.map((e) => (
              <tr
                key={e.entity}
                className="border-b border-border last:border-b-0"
                data-testid={`workflow-row-${e.entity}`}
                aria-selected={focus === e.entity}
              >
                <th scope="row" className="px-3 py-2.5 text-start font-medium">
                  <button
                    type="button"
                    onClick={() => setSelected(e.entity)}
                    className="rounded-xs text-start hover:text-accent focus-visible:outline-2 focus-visible:outline-accent"
                  >
                    {labels.entity(e.entity)}
                  </button>
                </th>
                <td className="px-3 py-2.5">
                  {e.hasData ? (
                    <StatusChip tone={statusTone(e.status)}>{tc(`workflow.status.${e.status}`)}</StatusChip>
                  ) : (
                    <span className="text-small text-text-3">{t('workflow.noData')}</span>
                  )}
                </td>
                <td className="px-3 py-2.5">
                  <div className="flex flex-wrap justify-end gap-1.5">
                    {actionsFor(e.status, e.hasData, can).map((action) => (
                      <Button
                        key={action}
                        size="sm"
                        variant={action === 'REJECT' ? 'ghost' : 'secondary'}
                        disabled={setStatus.isPending}
                        data-testid={`workflow-${action.toLowerCase()}-${e.entity}`}
                        onClick={() => {
                          setSelected(e.entity);
                          setStatus.mutate({ version: v.code, entity: e.entity, action });
                        }}
                      >
                        {t(`workflow.actions.${action}`)}
                      </Button>
                    ))}
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {setStatus.error ? (
        <p role="alert" className="text-small text-negative" data-testid="workflow-error">
          {errorMessage(t, setStatus.error)}
        </p>
      ) : null}
      {focus && !v.locked ? (
        <PendingComments state={state} entity={focus} labels={labels} onComment={onComment} />
      ) : null}
      <ConfirmDialog
        open={confirmLock}
        title={t('workflow.lockTitle', { version: v.code })}
        body={t('workflow.lockBody')}
        confirmLabel={t('workflow.actions.lock')}
        cancelLabel={t('settings.cancel')}
        pending={lock.isPending}
        error={lock.error ? errorMessage(t, lock.error) : null}
        onCancel={() => {
          lock.reset();
          setConfirmLock(false);
        }}
        onConfirm={() => lock.mutate(v.code, { onSuccess: () => setConfirmLock(false) })}
      />
    </section>
  );
}
