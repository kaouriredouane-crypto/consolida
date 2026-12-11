import { Percent, Plus, Save } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { useToasts } from '@/components/ui/toast';
import { useSettings } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { AddAccountDialog, UpliftDialog } from './budget-dialogs';
import { BudgetGrid } from './budget-grid';
import { BudgetToolbar, type Selection } from './budget-toolbar';
import { rowOf, useDraft } from './use-draft';
import { BUDGET_KINDS, useGlobalBudget, useGlobalBudgetSave } from './use-global-budget';

/** Global budget of an entity: balance of classes 6 and 7 (roadmap step 3). */
export function GlobalBudgetPage() {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const settings = useSettings();
  const structure = useStructure();
  const allVersions = settings.data?.settings.versions ?? [];
  const versions = allVersions.filter((v) => BUDGET_KINDS.includes(v.kind));
  const entities = structure.data?.entities ?? [];
  const [picked, setPicked] = useState<Selection | null>(null);
  const first = versions.find((v) => !v.locked) ?? versions[0];
  const selection: Selection | null =
    picked ??
    (first && entities[0] ? { version: first.code, entity: entities[0].entity.code, reference: null } : null);
  const view = useGlobalBudget(selection);
  const draft = useDraft(view.data);
  const save = useGlobalBudgetSave();
  const [dialog, setDialog] = useState<'add' | 'uplift' | null>(null);
  const reference = view.data?.reference;
  // A new reference: the lines on its profile are spread again by the core.
  useEffect(() => {
    void draft.reprofile();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [reference]);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.business'), t('nav.globalBudget')]}
      title={t('globalBudget.title')}
      subtitle={t('globalBudget.subtitle')}
      actions={
        view.data?.canEdit ? (
          <>
            <Button variant="secondary" onClick={() => setDialog('uplift')} data-testid="gb-uplift">
              <Percent />
              {t('globalBudget.uplift.button')}
            </Button>
            <Button variant="secondary" onClick={() => setDialog('add')} data-testid="gb-add">
              <Plus />
              {t('globalBudget.add.button')}
            </Button>
            <Button
              disabled={!draft.dirty || draft.hasErrors || save.isPending}
              data-testid="gb-save"
              onClick={() =>
                selection &&
                view.data &&
                save.mutate(
                  {
                    version: selection.version,
                    entity: selection.entity,
                    reference: view.data.reference ?? '',
                    lines: Object.values(draft.lines),
                  },
                  {
                    onSuccess: () => {
                      draft.reset();
                      push({ text: t('globalBudget.saved') });
                    },
                  },
                )
              }
            >
              <Save />
              {t('globalBudget.save')}
            </Button>
          </>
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
      <div className="flex flex-col gap-6" data-testid="gb-empty">
        {header}
        <EmptyState
          title={t('globalBudget.empty.title')}
          body={t('globalBudget.empty.body')}
          action={<EmptyAction kind="versions" />}
        />
      </div>
    );
  const data = view.data;
  if (!data || !selection)
    return (
      <div className="flex flex-col gap-6" data-testid="gb-loading">
        {header}
        <Skeleton className="h-24 w-full" />
        <Skeleton className="h-96 w-full" />
      </div>
    );

  const change = (s: Selection) => {
    const scope = s.version !== selection.version || s.entity !== selection.entity;
    if (scope) draft.reset();
    setPicked(s);
  };
  const used = new Set(draft.rows.map((r) => r.account));
  const free = (settings.data?.settings.accounts ?? []).filter(
    (a) => !used.has(a.code) && !(settings.data?.settings.accounts ?? []).some((c) => c.parent === a.code),
  );
  const savedLine = data.savedAt
    ? t('globalBudget.savedLine', {
        date: new Date(data.savedAt).toLocaleString(),
        author: data.savedBy ?? '',
      })
    : t('globalBudget.notSaved');

  return (
    <div className="flex flex-col gap-6" data-testid="global-budget">
      {header}
      <BudgetToolbar
        selection={selection}
        versions={versions}
        entities={entities}
        references={data.references}
        reference={data.reference}
        allVersions={allVersions}
        onChange={change}
      />
      <div className="flex flex-col gap-1">
        <p className="text-small text-text-2">
          {t('globalBudget.intro', { bu: data.bu })}{' '}
          {t('globalBudget.unit', {
            currency: entities.find((e) => e.entity.code === selection.entity)?.entity.currency ?? '',
          })}
        </p>
        <p className="text-caption text-text-3" data-testid="gb-saved">
          {data.locked ? t('globalBudget.locked') : savedLine}
        </p>
      </div>
      {save.error ? (
        <p role="alert" className="text-small text-negative" data-testid="gb-error">
          {errorMessage(t, save.error)}
        </p>
      ) : null}
      {draft.rows.length === 0 ? (
        <EmptyState title={t('globalBudget.noAccounts.title')} body={t('globalBudget.noAccounts.body')} />
      ) : (
        <BudgetGrid draft={draft} months={data.months} disabled={!data.canEdit || save.isPending} />
      )}
      <AddAccountDialog
        open={dialog === 'add'}
        accounts={free}
        onClose={() => setDialog(null)}
        onAdd={(a) => {
          draft.add(rowOf(a));
          setDialog(null);
        }}
      />
      <UpliftDialog
        open={dialog === 'uplift'}
        pending={false}
        onClose={() => setDialog(null)}
        onApply={(bps) => {
          void draft.uplift(
            draft.rows.filter((r) => r.reference.some((m) => m !== 0)).map((r) => r.account),
            bps,
          );
          setDialog(null);
        }}
      />
    </div>
  );
}
