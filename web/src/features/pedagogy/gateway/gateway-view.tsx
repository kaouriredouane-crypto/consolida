import { Save, Send } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import type { GatewaySettings } from '@/backend/generated/GatewaySettings';
import type { GatewayTarget } from '@/backend/generated/GatewayTarget';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import { useToasts } from '@/components/ui/toast';
import { useSettings } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { CalendarEditor } from './calendar-editor';
import { MappingEditor, TuitionEditor } from './mapping-editor';
import { PlanPreview } from './plan-preview';
import { PublicationsList } from './publications-list';
import { TargetPicker } from './target-picker';
import { useCancelPublication, useGateway, useGatewaySave, usePublish } from './use-gateway';

function Panel(props: { title: string; subtitle: string; children: ReactNode; className?: string }) {
  return (
    <section
      className={`rounded-md border border-border bg-surface p-5 shadow-card sm:p-6 ${props.className ?? ''}`}
    >
      <h2 className="text-h3 font-semibold text-text">{props.title}</h2>
      <p className="mt-1 mb-4 text-small text-text-2">{props.subtitle}</p>
      {props.children}
    </section>
  );
}

const sameScope = (b: ImportBatch, t: GatewayTarget) =>
  b.status === 'ACTIVE' &&
  b.summary.versions.includes(t.version) &&
  b.summary.entities.includes(t.entity) &&
  b.summary.bus.includes(t.bu);

/** Gateway to the full budget (EX-PE80): settings, preview, publication. */
export function GatewayView({ kind }: { kind: WorkbookKind }) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const settings = useSettings();
  const structure = useStructure();
  const versions = settings.data?.settings.versions ?? [];
  const entities = structure.data?.entities.filter((e) => e.bus.length > 0) ?? [];
  const [picked, setPicked] = useState<GatewayTarget | null>(null);
  const firstVersion =
    versions.find((v) => !v.locked && v.kind === 'BUDGET') ?? versions.find((v) => !v.locked);
  const target: GatewayTarget | null =
    picked ??
    (firstVersion && entities[0]?.bus[0]
      ? {
          version: firstVersion.code,
          entity: entities[0].entity.code,
          bu: entities[0].bus[0].code,
          basis: 'CASH',
        }
      : null);
  const view = useGateway({ kind, target });
  const [draft, setDraft] = useState<GatewaySettings | null>(null);
  const [confirm, setConfirm] = useState<'publish' | ImportBatch | null>(null);
  const save = useGatewaySave();
  const publish = usePublish();
  const cancel = useCancelPublication();

  if (view.isError) return <ErrorState onRetry={() => void view.refetch()} />;
  const data = view.data;
  if (!data || !settings.data)
    return (
      <div className="grid gap-4 xl:grid-cols-2" data-testid="gateway-loading">
        <Skeleton className="h-80 w-full" />
        <Skeleton className="h-80 w-full" />
      </div>
    );
  const current = draft ?? data.settings;
  const dirty = draft !== null && JSON.stringify(draft) !== JSON.stringify(data.settings);
  const editing = data.canEdit && !save.isPending;
  const replacing = target ? data.publications.find((b) => sameScope(b, target)) : undefined;
  const canPublish = data.canEdit && data.saved && !dirty && data.blocking.length === 0 && target !== null;

  const onSave = () =>
    save.mutate(
      { kind, settings: current },
      {
        onSuccess: () => {
          setDraft(null);
          push({ text: t('pedagogy.bridge.saved') });
        },
      },
    );
  const onPublish = () =>
    target &&
    publish.mutate(
      { kind, target },
      {
        onSuccess: (b) => {
          setConfirm(null);
          push({ text: t('pedagogy.bridge.published', { count: b.facts }) });
        },
      },
    );
  const onCancel = (b: ImportBatch) =>
    cancel.mutate(b.id, {
      onSuccess: () => {
        setConfirm(null);
        push({ text: t('pedagogy.bridge.cancelledToast') });
      },
    });
  const pendingError = publish.error ?? cancel.error;

  return (
    <div className="flex flex-col gap-6" data-testid="gateway">
      <p className="text-small text-text-2">{tc(`pedagogy.bridge.intro.${kind}`)}</p>
      <div className="grid grid-cols-1 gap-6 xl:grid-cols-12">
        <Panel
          title={t('pedagogy.bridge.mappingTitle')}
          subtitle={t('pedagogy.bridge.mappingSubtitle')}
          className="xl:col-span-7"
        >
          <MappingEditor
            mapping={current.mapping}
            accounts={settings.data.settings.accounts}
            disabled={!editing}
            onChange={(mapping) => setDraft({ ...current, mapping })}
          />
          {kind === 'STATISTICAL' && current.tuition.length > 0 ? (
            <div className="mt-6 border-t border-border pt-5">
              <h3 className="mb-1 text-small font-semibold text-text">{t('pedagogy.bridge.tuitionTitle')}</h3>
              <p className="mb-3 text-caption text-text-3">{t('pedagogy.bridge.tuitionSubtitle')}</p>
              <TuitionEditor
                fees={current.tuition}
                disabled={!editing}
                onChange={(tuition) => setDraft({ ...current, tuition })}
              />
            </div>
          ) : null}
        </Panel>
        <Panel
          title={t('pedagogy.bridge.calendarTitle')}
          subtitle={tc(`pedagogy.bridge.calendarSubtitle.${kind}`)}
          className="xl:col-span-5"
        >
          <CalendarEditor
            months={current.calendar}
            semesters={kind === 'STATISTICAL'}
            disabled={!editing}
            onChange={(calendar) => setDraft({ ...current, calendar })}
          />
        </Panel>
      </div>
      {data.canEdit ? (
        <div className="flex flex-wrap items-center justify-end gap-3">
          {save.error ? (
            <p role="alert" className="text-small text-negative" data-testid="gateway-save-error">
              {errorMessage(t, save.error)}
            </p>
          ) : null}
          {dirty ? (
            <Button variant="ghost" onClick={() => setDraft(null)} disabled={save.isPending}>
              {t('settings.cancel')}
            </Button>
          ) : null}
          <Button
            variant={data.saved && !dirty ? 'secondary' : 'primary'}
            onClick={onSave}
            disabled={save.isPending || (data.saved && !dirty)}
            data-testid="gateway-save"
          >
            <Save aria-hidden="true" />
            {t('pedagogy.bridge.save')}
          </Button>
        </div>
      ) : null}
      <div className="grid grid-cols-1 gap-6 xl:grid-cols-12">
        <Panel
          title={t('pedagogy.bridge.publishTitle')}
          subtitle={t('pedagogy.bridge.publishSubtitle')}
          className="xl:col-span-7"
        >
          {target ? (
            <TargetPicker
              target={target}
              versions={versions}
              entities={entities}
              basis={kind === 'NOMINATIVE'}
              onChange={setPicked}
            />
          ) : (
            <p className="text-small text-text-3">{t('pedagogy.bridge.noTarget')}</p>
          )}
          <div className="mt-5">
            <PlanPreview view={data} dirty={dirty} />
          </div>
          {data.canEdit ? (
            <div className="mt-5 flex flex-wrap items-center justify-end gap-3">
              {!data.saved ? (
                <p className="text-caption text-text-3">{t('pedagogy.bridge.saveFirst')}</p>
              ) : null}
              <Button
                disabled={!canPublish || publish.isPending}
                onClick={() => (replacing ? setConfirm('publish') : onPublish())}
                data-testid="gateway-publish"
              >
                <Send aria-hidden="true" />
                {t('pedagogy.bridge.publish')}
              </Button>
            </div>
          ) : null}
        </Panel>
        <Panel
          title={t('pedagogy.bridge.historyTitle')}
          subtitle={t('pedagogy.bridge.historySubtitle')}
          className="xl:col-span-5 xl:self-start"
        >
          <PublicationsList
            items={data.publications}
            canEdit={data.canEdit}
            pending={cancel.isPending}
            onCancel={(b) => setConfirm(b)}
          />
        </Panel>
      </div>
      <ConfirmDialog
        open={confirm !== null}
        title={confirm === 'publish' ? t('pedagogy.bridge.replaceTitle') : t('pedagogy.bridge.cancelTitle')}
        body={
          confirm === 'publish'
            ? t('pedagogy.bridge.replaceBody', { id: replacing?.id ?? '' })
            : t('pedagogy.bridge.cancelBody')
        }
        confirmLabel={confirm === 'publish' ? t('pedagogy.bridge.publish') : t('pedagogy.bridge.cancel')}
        cancelLabel={t('settings.cancel')}
        pending={publish.isPending || cancel.isPending}
        error={pendingError ? errorMessage(t, pendingError) : null}
        onCancel={() => setConfirm(null)}
        onConfirm={() => (confirm === 'publish' ? onPublish() : confirm && onCancel(confirm))}
      />
    </div>
  );
}
