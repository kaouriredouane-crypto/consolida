import { Plus, Split } from 'lucide-react';
import { useState } from 'react';
import type { AnalyticRule } from '@/backend/generated/AnalyticRule';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { useSettings } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { AllocationTable } from './allocation-table';
import { AnalyticToolbar, type Selection } from './analytic-toolbar';
import { emptyRule, RuleDialog } from './rule-dialog';
import { RulesTable } from './rules-table';
import { useAnalytic, useAnalyticApply, useAnalyticSaveRules } from './use-analytic';

/** Analytical allocation of the « Non réparti » BU to the BUs (roadmap step 4). */
export function AnalyticPage() {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const settings = useSettings();
  const structure = useStructure();
  const versions = settings.data?.settings.versions ?? [];
  const accounts = settings.data?.settings.accounts ?? [];
  const entities = structure.data?.entities ?? [];
  const [picked, setPicked] = useState<Selection | null>(null);
  const first = versions.find((v) => !v.locked) ?? versions[0];
  const selection: Selection | null =
    picked ?? (first && entities[0] ? { version: first.code, entity: entities[0].entity.code } : null);
  const view = useAnalytic(selection);
  const saveRules = useAnalyticSaveRules();
  const apply = useAnalyticApply();
  const [editing, setEditing] = useState<{ index: number | null; rule: AnalyticRule } | null>(null);
  const [confirm, setConfirm] = useState(false);
  const data = view.data;

  const persist = (rules: AnalyticRule[], done?: () => void) =>
    selection &&
    saveRules.mutate(
      { version: selection.version, entity: selection.entity, rules },
      {
        onSuccess: () => {
          done?.();
          push({ text: t('analytic.rulesSaved') });
        },
      },
    );

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.business'), t('nav.analytic')]}
      title={t('analytic.title')}
      subtitle={t('analytic.subtitle')}
      actions={
        data?.canEdit ? (
          <Button
            disabled={apply.isPending || data.rows.length === 0}
            onClick={() => setConfirm(true)}
            data-testid="an-apply"
          >
            <Split />
            {t('analytic.apply.button')}
          </Button>
        ) : null
      }
    />
  );

  if (settings.isError || structure.isError || view.isError)
    return (
      <div className="flex flex-col gap-6">
        {header}
        <ErrorState onRetry={() => void view.refetch()} message={errorMessage(t, view.error)} />
      </div>
    );
  if (settings.data && structure.data && (versions.length === 0 || entities.length === 0))
    return (
      <div className="flex flex-col gap-6" data-testid="an-empty">
        {header}
        <EmptyState
          title={t('analytic.empty.title')}
          body={t('analytic.empty.body')}
          action={<EmptyAction kind="structure" />}
        />
      </div>
    );
  if (!data || !selection)
    return (
      <div className="flex flex-col gap-6" data-testid="an-loading">
        {header}
        <Skeleton className="h-24 w-full" />
        <Skeleton className="h-96 w-full" />
      </div>
    );

  const status = data.locked ? (
    <StatusChip tone="locked">{t('analytic.status.locked')}</StatusChip>
  ) : data.stale ? (
    <StatusChip tone="warning">{t('analytic.status.stale')}</StatusChip>
  ) : data.appliedAt ? (
    <StatusChip tone="positive">{t('analytic.status.applied')}</StatusChip>
  ) : (
    <StatusChip tone="neutral">{t('analytic.status.notApplied')}</StatusChip>
  );
  const nextCode = () => {
    let n = data.rules.length + 1;
    while (data.rules.some((r) => r.code === `R${n}`)) n += 1;
    return `R${n}`;
  };

  return (
    <div className="flex flex-col gap-6" data-testid="analytic">
      {header}
      <AnalyticToolbar selection={selection} versions={versions} entities={entities} onChange={setPicked} />
      <div className="flex flex-col gap-1">
        <p className="text-small text-text-2">{t('analytic.intro', { bu: data.bu })}</p>
        <p className="flex flex-wrap items-center gap-2 text-caption text-text-3" data-testid="an-status">
          {status}
          {data.appliedAt
            ? t('analytic.appliedLine', {
                date: new Date(data.appliedAt).toLocaleString(),
                author: data.appliedBy ?? '',
              })
            : null}
        </p>
      </div>
      {apply.error ? (
        <p role="alert" className="text-small text-negative" data-testid="an-error">
          {errorMessage(t, apply.error)}
        </p>
      ) : null}
      <Card>
        <CardHeader
          title={t('analytic.rules.title')}
          subtitle={t('analytic.rules.subtitle')}
          action={
            data.canEdit ? (
              <Button
                variant="secondary"
                onClick={() => setEditing({ index: null, rule: emptyRule(nextCode()) })}
                data-testid="an-add"
              >
                <Plus />
                {t('analytic.rules.add')}
              </Button>
            ) : null
          }
        />
        <CardBody>
          {data.rules.length === 0 ? (
            <EmptyState title={t('analytic.rules.emptyTitle')} body={t('analytic.rules.emptyBody')} />
          ) : (
            <RulesTable
              rules={data.rules}
              keys={data.keys}
              disabled={!data.canEdit || saveRules.isPending}
              onEdit={(i) => {
                const rule = data.rules[i];
                if (rule) setEditing({ index: i, rule });
              }}
              onRemove={(i) => persist(data.rules.filter((_, j) => j !== i))}
              onToggle={(i) => persist(data.rules.map((r, j) => (j === i ? { ...r, active: !r.active } : r)))}
            />
          )}
        </CardBody>
      </Card>
      <Card>
        <CardHeader
          title={t('analytic.table.title')}
          subtitle={t('analytic.table.subtitle', { bu: data.bu })}
        />
        <CardBody>
          {data.rows.length === 0 ? (
            <EmptyState
              title={t('analytic.table.emptyTitle')}
              body={t('analytic.table.emptyBody', { bu: data.bu })}
            />
          ) : (
            <AllocationTable view={data} />
          )}
        </CardBody>
      </Card>
      {editing ? (
        <RuleDialog
          key={editing.index ?? 'new'}
          open
          rule={editing.rule}
          isNew={editing.index === null}
          accounts={accounts}
          bus={data.bus}
          keys={data.keys}
          pending={saveRules.isPending}
          error={saveRules.error ? errorMessage(t, saveRules.error) : null}
          onClose={() => {
            saveRules.reset();
            setEditing(null);
          }}
          onSubmit={(rule) => {
            const rules =
              editing.index === null
                ? [...data.rules, rule]
                : data.rules.map((r, j) => (j === editing.index ? rule : r));
            persist(rules, () => setEditing(null));
          }}
        />
      ) : null}
      <ConfirmDialog
        open={confirm}
        title={t('analytic.apply.title')}
        body={t('analytic.apply.body', { version: selection.version, entity: selection.entity })}
        confirmLabel={t('analytic.apply.confirm')}
        cancelLabel={t('settings.cancel')}
        tone="primary"
        pending={apply.isPending}
        onCancel={() => setConfirm(false)}
        onConfirm={() =>
          apply.mutate(selection, {
            onSuccess: () => push({ text: t('analytic.apply.done') }),
            onSettled: () => setConfirm(false),
          })
        }
      />
    </div>
  );
}
