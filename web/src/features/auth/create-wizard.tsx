import { useQuery, useQueryClient } from '@tanstack/react-query';
import { ArrowLeft, ArrowRight, Loader2 } from 'lucide-react';
import { useState } from 'react';
import { getBackend } from '@/backend';
import type { ProjectStatus } from '@/backend';
import type { NewProject } from '@/backend/generated/NewProject';
import { Button } from '@/components/ui/button';
import { Stepper } from '@/components/ui/stepper';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, STATUS_KEY } from '@/project/use-project';
import { AuthLayout } from './auth-layout';
import { AdminStep, ProjectStep, RecoveryStep } from './create-steps';

export interface Draft extends NewProject {
  confirm: string;
  fileName: string | null;
}

/** Project creation (EX-F02, EX-F03): project, administrator, recovery key. */
export function CreateWizard({ onCancel }: { onCancel: () => void }) {
  const { t } = useCodeT();
  const client = useQueryClient();
  const backend = useQuery({ queryKey: ['backend'], queryFn: getBackend, staleTime: Infinity }).data;
  const [step, setStep] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [created, setCreated] = useState<{ status: ProjectStatus; recoveryKey: string } | null>(null);
  const [draft, setDraft] = useState<Draft>({
    holdingName: '',
    mode: 'FULL',
    currency: 'MAD',
    language: 'fr',
    adminLogin: 'admin',
    adminName: '',
    password: '',
    confirm: '',
    fileName: null,
  });
  const update = (patch: Partial<Draft>) => setDraft((d) => ({ ...d, ...patch }));
  const needsFile = Boolean(backend?.hasFiles);
  const step1Valid = draft.holdingName.trim().length > 0 && (!needsFile || draft.fileName !== null);
  const step2Valid =
    /^[A-Za-z0-9._-]{3,32}$/.test(draft.adminLogin) &&
    draft.adminName.trim().length > 0 &&
    draft.password.length >= 12 &&
    draft.password === draft.confirm;

  const create = async () => {
    setBusy(true);
    setError(null);
    try {
      const project: NewProject = {
        holdingName: draft.holdingName,
        mode: draft.mode,
        currency: draft.currency,
        language: draft.language,
        adminLogin: draft.adminLogin,
        adminName: draft.adminName,
        password: draft.password,
      };
      const result = await rpc<{ status: ProjectStatus; recoveryKey: string }>({
        cmd: 'createProject',
        args: project,
      });
      setCreated(result);
      setStep(2);
    } catch (e) {
      setError(errorMessage(t, e));
    } finally {
      setBusy(false);
    }
  };

  const finish = () => {
    if (created) client.setQueryData(STATUS_KEY, created.status);
  };

  return (
    <AuthLayout wide>
      <div className="overflow-hidden rounded-lg border border-border bg-surface shadow-card">
        <div className="grid md:grid-cols-[220px_minmax(0,1fr)]">
          <div className="border-b border-border p-5 md:border-e md:border-b-0">
            <p className="mb-4 text-h3 font-semibold">{t('create.title')}</p>
            <Stepper
              label={t('create.title')}
              steps={[t('create.steps.project'), t('create.steps.admin'), t('create.steps.recovery')]}
              current={step}
            />
          </div>
          <section className="min-w-0 p-6" data-testid={`create-step-${step + 1}`}>
            {step === 0 ? <ProjectStep draft={draft} update={update} needsFile={needsFile} /> : null}
            {step === 1 ? <AdminStep draft={draft} update={update} /> : null}
            {step === 2 && created ? (
              <RecoveryStep recoveryKey={created.recoveryKey} holding={draft.holdingName} onFinish={finish} />
            ) : null}
            {error ? (
              <p role="alert" className="mt-4 text-small text-negative">
                {error}
              </p>
            ) : null}
          </section>
        </div>
        {step < 2 ? (
          <footer className="flex items-center justify-between gap-3 border-t border-border px-6 py-3">
            <Button
              variant="secondary"
              onClick={() => (step === 0 ? onCancel() : setStep(0))}
              disabled={busy}
            >
              <ArrowLeft className="rtl:-scale-x-100" aria-hidden="true" />
              {t('import.previous')}
            </Button>
            {step === 0 ? (
              <Button onClick={() => setStep(1)} disabled={!step1Valid} data-testid="create-next">
                {t('import.next')}
                <ArrowRight className="rtl:-scale-x-100" aria-hidden="true" />
              </Button>
            ) : (
              <Button
                onClick={() => void create()}
                disabled={!step2Valid || busy}
                data-testid="create-submit"
              >
                {busy ? <Loader2 className="animate-spin" aria-hidden="true" /> : null}
                {busy ? t('create.creating') : t('create.createButton')}
              </Button>
            )}
          </footer>
        ) : null}
      </div>
    </AuthLayout>
  );
}
