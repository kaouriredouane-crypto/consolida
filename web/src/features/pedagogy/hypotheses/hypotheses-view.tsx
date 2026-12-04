import { Save } from 'lucide-react';
import { useState } from 'react';
import type { NomModel } from '@/backend/generated/NomModel';
import type { StatModel } from '@/backend/generated/StatModel';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { Button } from '@/components/ui/button';
import { ErrorState } from '@/components/ui/error-state';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { AssignmentsEditor } from './assignments-editor';
import { HeadcountsEditor } from './headcounts-editor';
import { NOM_FIELDS, STAT_FIELDS } from './param-fields';
import { ParamsEditor } from './params-editor';
import { SwitchPanel } from './switch-panel';
import { TeachersEditor } from './teachers-editor';
import { useModel, useUpdateModel } from './use-hypotheses';

type Tab = 'params' | 'headcounts' | 'assignments' | 'teachers' | 'switch';

const TABS: Record<WorkbookKind, Tab[]> = {
  STATISTICAL: ['params', 'headcounts', 'switch'],
  NOMINATIVE: ['params', 'headcounts', 'assignments', 'teachers'],
};

interface Props {
  kind: WorkbookKind;
  hasNominal: boolean;
  onSwitched: () => void;
}

/** Hypotheses changed in the application, journaled (EX-PE71). */
export function HypothesesView({ kind, hasNominal, onSwitched }: Props) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const view = useModel(kind);
  const update = useUpdateModel();
  const [tab, setTab] = useState<Tab>('params');
  const [stat, setStat] = useState<StatModel | null>(null);
  const [nom, setNom] = useState<NomModel | null>(null);
  if (view.isError) return <ErrorState onRetry={() => void view.refetch()} />;
  const data = view.data;
  if (!data) return <Skeleton className="h-96 w-full" />;
  const s = stat ?? data.stat;
  const n = nom ?? data.nominal;
  const dirty = stat !== null || nom !== null;
  const off = !data.canEdit || update.isPending;
  const reset = () => {
    setStat(null);
    setNom(null);
    update.reset();
  };
  const save = () =>
    update.mutate(
      { kind, stat: kind === 'STATISTICAL' ? s : null, nominal: kind === 'NOMINATIVE' ? n : null },
      {
        onSuccess: () => {
          reset();
          push({ text: t('pedagogy.edit.saved') });
        },
      },
    );

  return (
    <section
      className="flex flex-col gap-5 rounded-md border border-border bg-surface p-5 shadow-card sm:p-6"
      data-testid="hypotheses"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="text-h3 font-semibold text-text">{t('pedagogy.edit.title')}</h2>
          <p className="mt-1 text-small text-text-2">{t('pedagogy.edit.subtitle')}</p>
        </div>
        <SegmentedControl
          label={t('pedagogy.edit.tabsLabel')}
          value={tab}
          options={TABS[kind].map((v) => ({ value: v, label: tc(`pedagogy.edit.tabs.${v}`) }))}
          onChange={setTab}
          testId="hyp-tabs"
        />
      </div>
      {s && tab === 'params' ? (
        <ParamsEditor model={s} fields={STAT_FIELDS} disabled={off} onChange={setStat} />
      ) : null}
      {n && tab === 'params' ? (
        <ParamsEditor
          model={n.params}
          fields={NOM_FIELDS}
          disabled={off}
          onChange={(params) => setNom({ ...n, params })}
        />
      ) : null}
      {s && tab === 'headcounts' ? (
        <HeadcountsEditor
          rows={s.cohorts.map((c) => ({
            label: c.label,
            detail: `${c.program} · ${c.curriculum}`,
            headcount: c.headcount,
          }))}
          disabled={off}
          onChange={(i, headcount) =>
            setStat({ ...s, cohorts: s.cohorts.map((c, k) => (k === i ? { ...c, headcount } : c)) })
          }
        />
      ) : null}
      {n && tab === 'headcounts' ? (
        <HeadcountsEditor
          rows={n.cohorts.map((c) => ({ label: c.label, detail: String(c.year), headcount: c.headcount }))}
          disabled={off}
          onChange={(i, headcount) =>
            setNom({ ...n, cohorts: n.cohorts.map((c, k) => (k === i ? { ...c, headcount } : c)) })
          }
        />
      ) : null}
      {n && tab === 'assignments' ? (
        <AssignmentsEditor
          rows={n.assignments}
          teachers={n.teachers}
          disabled={off}
          onChange={(i, row) =>
            setNom({ ...n, assignments: n.assignments.map((a, k) => (k === i ? row : a)) })
          }
        />
      ) : null}
      {n && tab === 'teachers' ? (
        <TeachersEditor
          rows={n.teachers}
          disabled={off}
          onChange={(i, row) => setNom({ ...n, teachers: n.teachers.map((x, k) => (k === i ? row : x)) })}
        />
      ) : null}
      {s && tab === 'switch' ? (
        <SwitchPanel model={s} hasNominal={hasNominal} canEdit={data.canEdit && !dirty} onDone={onSwitched} />
      ) : null}
      {data.canEdit && tab !== 'switch' ? (
        <div className="flex flex-wrap items-center justify-end gap-3 border-t border-border pt-4">
          {update.error ? (
            <p role="alert" className="text-small text-negative" data-testid="hyp-error">
              {errorMessage(t, update.error)}
            </p>
          ) : (
            <p className="text-caption text-text-3">{t('pedagogy.edit.journal')}</p>
          )}
          {dirty ? (
            <Button variant="ghost" onClick={reset} disabled={update.isPending}>
              {t('settings.cancel')}
            </Button>
          ) : null}
          <Button onClick={save} disabled={!dirty || update.isPending} data-testid="hyp-save">
            <Save aria-hidden="true" />
            {t('pedagogy.edit.save')}
          </Button>
        </div>
      ) : null}
    </section>
  );
}
