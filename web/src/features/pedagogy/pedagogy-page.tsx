import { FileUp, Trash2 } from 'lucide-react';
import { useRef, useState } from 'react';
import type { NomFilter } from '@/backend/generated/NomFilter';
import type { PedagogyOverview } from '@/backend/generated/PedagogyOverview';
import type { PedagogySource } from '@/backend/generated/PedagogySource';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import { useToasts } from '@/components/ui/toast';
import { ReadError } from '@/features/import/workbook';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { ConcordancePanel } from './concordance-panel';
import { ExportButton } from './export/export-button';
import { GatewayView } from './gateway/gateway-view';
import { HypothesesView } from './hypotheses/hypotheses-view';
import { NominalView } from './nominal-view';
import { StatView } from './stat-view';
import { SteeringView } from './steering/steering-view';
import { usePedagogyImport, usePedagogyOverview, usePedagogyRemove } from './use-pedagogy';

function SourceLine({ source }: { source: PedagogySource }) {
  const { t, locale } = useCodeT();
  const format = (iso: string) => {
    const date = new Date(iso);
    return Number.isNaN(date.getTime())
      ? iso
      : new Intl.DateTimeFormat(locale, { dateStyle: 'medium' }).format(date);
  };
  const when = format(source.importedAt);
  return (
    <p className="text-caption text-text-3" data-testid="pedagogy-source">
      {t('pedagogy.source', { file: source.fileName, date: when, author: source.author })}
      {source.editedAt
        ? ` · ${t('pedagogy.edited', { date: format(source.editedAt), author: source.editedBy ?? '' })}`
        : ''}
    </p>
  );
}

type View = 'report' | 'steering' | 'edit' | 'bridge';

function kinds(o: PedagogyOverview): WorkbookKind[] {
  return [
    ...(o.statistical ? (['STATISTICAL'] as const) : []),
    ...(o.nominal ? (['NOMINATIVE'] as const) : []),
  ];
}

/** Teaching budget (PRD §10, EX-D08): reports of the imported reference workbooks. */
export function PedagogyPage() {
  const { t, tc } = useCodeT();
  const [filter, setFilter] = useState<NomFilter>({ year: null, semester: null });
  const [chosen, setChosen] = useState<WorkbookKind | null>(null);
  const [removing, setRemoving] = useState(false);
  const [view, setView] = useState<View>('report');
  const [importError, setImportError] = useState<string | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const overview = usePedagogyOverview(filter);
  const importer = usePedagogyImport();
  const remover = usePedagogyRemove();
  const push = useToasts((s) => s.push);
  const data = overview.data;
  const available = data ? kinds(data) : [];
  const kind = chosen && available.includes(chosen) ? chosen : available[0];
  const source = kind === 'STATISTICAL' ? data?.statistical?.source : data?.nominal?.source;
  const methodName = (k: WorkbookKind) => tc(`pedagogy.methods.${k}`);

  const onFile = (file: File | undefined) => {
    if (!file) return;
    setImportError(null);
    importer.mutate(file, {
      onSuccess: (r) => {
        setChosen(r.kind);
        push({
          text: t('pedagogy.import.success', {
            method: methodName(r.kind),
            count: r.warnings,
            gaps: r.concordance.gaps,
            checked: r.concordance.checked,
          }),
        });
      },
      onError: (e) => setImportError(e instanceof ReadError ? tc(e.key) : errorMessage(t, e)),
    });
  };
  const importButton = data?.canImport ? (
    <>
      <input
        ref={input}
        type="file"
        accept=".xlsx,.xlsm,.xls,.ods"
        className="sr-only"
        data-testid="pedagogy-file"
        aria-label={t('pedagogy.import.button')}
        onChange={(e) => {
          onFile(e.target.files?.[0]);
          e.target.value = '';
        }}
      />
      <Button
        onClick={() => input.current?.click()}
        disabled={importer.isPending}
        data-testid="pedagogy-import"
      >
        <FileUp className="size-4" aria-hidden="true" />
        {importer.isPending ? t('pedagogy.import.reading') : t('pedagogy.import.button')}
      </Button>
    </>
  ) : null;
  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.business'), t('nav.pedagogy')]}
      title={t('pedagogy.title')}
      subtitle={t('pedagogy.subtitle')}
      actions={importButton}
    />
  );

  if (overview.isError)
    return (
      <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
        {header}
        <ErrorState onRetry={() => void overview.refetch()} />
      </div>
    );
  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      {header}
      {importError ? (
        <p
          role="alert"
          className="rounded-sm bg-negative/10 px-4 py-2.5 text-small text-negative-text"
          data-testid="pedagogy-import-error"
        >
          {importError}
        </p>
      ) : null}
      {!data ? (
        <div className="flex flex-col gap-4" data-testid="pedagogy-loading">
          <Skeleton className="h-16 w-full" />
          <div className="grid grid-cols-2 gap-4 md:grid-cols-6">
            {[0, 1, 2, 3, 4, 5].map((i) => (
              <Skeleton key={i} className="h-20 w-full" />
            ))}
          </div>
          <Skeleton className="h-72 w-full" />
        </div>
      ) : !kind ? (
        <div className="rounded-md border border-border bg-surface shadow-card" data-testid="pedagogy-empty">
          <EmptyState
            title={t('pedagogy.empty.title')}
            body={
              data.canImport
                ? `${t('pedagogy.empty.body')} ${t('pedagogy.import.hint')}`
                : t('pedagogy.empty.reader')
            }
            action={importButton}
          />
        </div>
      ) : (
        <>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex min-w-0 max-w-full flex-wrap items-center gap-3">
              <SegmentedControl
                label={t('pedagogy.methodLabel')}
                value={kind}
                options={available.map((k) => ({ value: k, label: methodName(k) }))}
                onChange={setChosen}
                testId="pedagogy-method"
              />
              <SegmentedControl
                label={t('pedagogy.viewLabel')}
                value={view}
                options={(data.canImport
                  ? (['report', 'steering', 'edit', 'bridge'] as const)
                  : (['report', 'steering'] as const)
                ).map((v) => ({
                  value: v,
                  label: t(`pedagogy.views.${v}`),
                }))}
                onChange={setView}
                testId="pedagogy-view"
              />
            </div>
            <div className="flex items-center gap-3">
              {source ? <SourceLine source={source} /> : null}
              {data.canImport ? <ExportButton kind={kind} /> : null}
              {data.canImport ? (
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={t('pedagogy.import.remove')}
                  title={t('pedagogy.import.remove')}
                  onClick={() => setRemoving(true)}
                  data-testid="pedagogy-remove"
                >
                  <Trash2 className="size-4" aria-hidden="true" />
                </Button>
              ) : null}
            </div>
          </div>
          {view === 'steering' ? (
            <SteeringView data={data} kind={kind} canEdit={data.canImport} onOpen={setView} />
          ) : view === 'bridge' && data.canImport ? (
            <GatewayView key={kind} kind={kind} />
          ) : view === 'edit' && data.canImport ? (
            <HypothesesView
              key={`${kind}-${source?.importedAt ?? ''}`}
              kind={kind}
              hasNominal={Boolean(data.nominal)}
              onSwitched={() => setChosen('NOMINATIVE')}
            />
          ) : (
            <>
              {source?.concordance ? (
                <ConcordancePanel key={source.importedAt} data={source.concordance} />
              ) : null}
              {kind === 'STATISTICAL' && data.statistical ? <StatView data={data.statistical} /> : null}
              {kind === 'NOMINATIVE' && data.nominal ? (
                <NominalView data={data.nominal} filter={filter} onFilter={setFilter} />
              ) : null}
            </>
          )}
          <ConfirmDialog
            open={removing}
            title={t('pedagogy.import.removeTitle')}
            body={t('pedagogy.import.removeBody', { method: methodName(kind).toLowerCase() })}
            confirmLabel={t('pedagogy.import.remove')}
            cancelLabel={t('settings.cancel')}
            pending={remover.isPending}
            error={remover.error ? errorMessage(t, remover.error) : null}
            onCancel={() => setRemoving(false)}
            onConfirm={() =>
              remover.mutate(kind, {
                onSuccess: () => {
                  setRemoving(false);
                  push({ text: t('pedagogy.import.removed') });
                },
              })
            }
          />
        </>
      )}
    </div>
  );
}
