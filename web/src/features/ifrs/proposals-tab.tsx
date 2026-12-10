import { useState } from 'react';
import type { IfrsAction } from '@/backend/generated/IfrsAction';
import type { IfrsItem } from '@/backend/generated/IfrsItem';
import type { IfrsView } from '@/backend/generated/IfrsView';
import type { Standard } from '@/backend/generated/Standard';
import { EmptyState } from '@/components/ui/empty-state';
import { Field } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { standardName, STANDARDS } from './format';
import { ProposalCard } from './proposal-card';
import { useIfrsDecide } from './use-ifrs';

type Filter = 'ALL' | Standard;
const MAX_REASON = 500;

/** Proposals by standard, with their decision (group roles only). */
export function ProposalsTab({ view }: { view: IfrsView }) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const decide = useIfrsDecide();
  const [filter, setFilter] = useState<Filter>('ALL');
  const [rejecting, setRejecting] = useState<IfrsItem | null>(null);
  const [reason, setReason] = useState('');
  const names = new Map(view.entities.map((e) => [e.code, e.name]));
  const order = (i: IfrsItem) => STANDARDS.indexOf(i.proposal.standard);
  const items = view.items
    .filter((i) => filter === 'ALL' || i.proposal.standard === filter)
    .sort((a, b) => order(a) - order(b) || a.proposal.entity.localeCompare(b.proposal.entity));
  const send = (item: IfrsItem, action: IfrsAction, why = '') => {
    const p = item.proposal;
    decide.mutate(
      {
        version: view.version,
        period: view.period,
        entity: p.entity,
        standard: p.standard,
        fingerprint: p.fingerprint,
        action,
        reason: why,
      },
      {
        onSuccess: () => {
          push({
            text: tc(`ifrs.toasts.${action}`, { entity: p.entity, standard: standardName(p.standard) }),
          });
          setRejecting(null);
          setReason('');
        },
        onError: (e) => {
          if (action !== 'REJECT') push({ text: errorMessage(t, e) });
        },
      },
    );
  };
  const count = (s: Standard) => view.items.filter((i) => i.proposal.standard === s).length;
  return (
    <div className="flex flex-col gap-6">
      <SegmentedControl<Filter>
        label={t('ifrs.filter.label')}
        value={filter}
        onChange={setFilter}
        testId="ifrs-filter"
        options={[
          { value: 'ALL', label: t('ifrs.filter.all', { count: view.items.length }) },
          ...STANDARDS.map((s) => ({ value: s, label: `${standardName(s)} (${count(s)})` })),
        ]}
      />
      {items.length === 0 ? (
        <EmptyState title={t('ifrs.proposals.empty.title')} body={t('ifrs.proposals.empty.body')} />
      ) : (
        items.map((item) => (
          <ProposalCard
            key={`${item.proposal.entity}-${item.proposal.standard}`}
            item={item}
            entityName={names.get(item.proposal.entity) ?? item.proposal.entity}
            canDecide={view.canDecide && !view.locked}
            pending={decide.isPending}
            onValidate={() => send(item, 'VALIDATE')}
            onReject={() => {
              decide.reset();
              setReason('');
              setRejecting(item);
            }}
            onReset={() => send(item, 'RESET')}
          />
        ))
      )}
      {rejecting ? (
        <FormDialog
          open
          destructive
          title={t('ifrs.rejectDialog.title', {
            entity: rejecting.proposal.entity,
            standard: standardName(rejecting.proposal.standard),
          })}
          body={t('ifrs.rejectDialog.body')}
          submitLabel={t('ifrs.decision.reject')}
          cancelLabel={t('settings.cancel')}
          canSubmit={reason.trim() !== '' && reason.length <= MAX_REASON}
          pending={decide.isPending}
          error={decide.isError ? errorMessage(t, decide.error) : null}
          testId="ifrs-reject-dialog"
          onCancel={() => setRejecting(null)}
          onSubmit={() => send(rejecting, 'REJECT', reason.trim())}
        >
          <Field
            label={t('ifrs.rejectDialog.reason')}
            help={t('ifrs.rejectDialog.help', { max: MAX_REASON })}
          >
            {({ id, describedBy }) => (
              <textarea
                id={id}
                rows={4}
                maxLength={MAX_REASON}
                value={reason}
                aria-describedby={describedBy}
                onChange={(e) => setReason(e.target.value)}
                className="w-full rounded-sm border border-border bg-surface px-3 py-2 text-small"
                data-testid="ifrs-reject-reason"
              />
            )}
          </Field>
        </FormDialog>
      ) : null}
    </div>
  );
}
