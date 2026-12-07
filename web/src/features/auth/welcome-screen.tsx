import { useQuery } from '@tanstack/react-query';
import { ArrowRight, FilePlus2, FolderOpen, PlayCircle, type LucideIcon } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { getBackend } from '@/backend';
import { cn } from '@/lib/cn';
import { errorMessage } from '@/lib/errors';
import { rpc, useStatusMutation } from '@/project/use-project';
import type { ProjectStatus } from '@/backend';
import { AuthLayout } from './auth-layout';
import { CreateWizard } from './create-wizard';

function Action({
  icon: Icon,
  title,
  hint,
  onClick,
  testId,
  primary,
}: {
  icon: LucideIcon;
  title: string;
  hint: string;
  onClick: () => void;
  testId: string;
  primary?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      data-testid={testId}
      className={cn(
        'group flex w-full items-center gap-4 rounded-md border p-4 text-start transition-colors',
        primary
          ? 'border-accent bg-accent-soft hover:bg-accent-soft'
          : 'border-border bg-surface hover:bg-surface-2',
      )}
    >
      <span
        className={cn(
          'grid size-10 shrink-0 place-items-center rounded-sm',
          primary ? 'bg-accent text-accent-contrast' : 'bg-surface-2 text-text-2',
        )}
      >
        <Icon className="size-5" aria-hidden="true" />
      </span>
      <span className="min-w-0 flex-1">
        <span className="block text-body font-semibold text-text">{title}</span>
        <span className="block text-small text-text-2">{hint}</span>
      </span>
      <ArrowRight
        className="rtl:-scale-x-100 size-4 shrink-0 text-text-3 transition-transform group-hover:translate-x-0.5 rtl:group-hover:-translate-x-0.5"
        aria-hidden="true"
      />
    </button>
  );
}

/** First screen: create, open or try the demo (EX-F01, EX-F05). */
export function WelcomeScreen() {
  const { t } = useTranslation();
  const [creating, setCreating] = useState(false);
  const backend = useQuery({ queryKey: ['backend'], queryFn: getBackend, staleTime: Infinity }).data;
  const recent =
    useQuery({ queryKey: ['recent-projects'], queryFn: async () => (await getBackend()).recentProjects() })
      .data ?? [];
  const demo = useStatusMutation(() => rpc<ProjectStatus>({ cmd: 'openDemo' }));
  const open = useStatusMutation(
    async () => (await (await getBackend()).chooseOpenProject()) ?? rpc<ProjectStatus>({ cmd: 'status' }),
  );
  const openRecent = useStatusMutation(async (index: number) => (await getBackend()).openRecent(index));
  const error = demo.error ?? open.error ?? openRecent.error;

  if (creating) return <CreateWizard onCancel={() => setCreating(false)} />;

  return (
    <AuthLayout>
      <div className="text-center">
        <h1 className="text-h1 font-semibold tracking-tight md:text-display">{t('welcome.title')}</h1>
        <p className="mt-2 text-body text-text-2">{t('welcome.subtitle')}</p>
      </div>
      <div className="mt-8 flex flex-col gap-3">
        <Action
          primary
          icon={FilePlus2}
          title={t('welcome.create')}
          hint={t('welcome.createHint')}
          onClick={() => setCreating(true)}
          testId="welcome-create"
        />
        {backend?.hasFiles ? (
          <Action
            icon={FolderOpen}
            title={t('welcome.open')}
            hint={t('welcome.openHint')}
            onClick={() => open.mutate(undefined)}
            testId="welcome-open"
          />
        ) : null}
        <Action
          icon={PlayCircle}
          title={t('welcome.demo')}
          hint={t('welcome.demoHint')}
          onClick={() => demo.mutate(undefined)}
          testId="welcome-demo"
        />
      </div>
      {error ? (
        <p role="alert" className="mt-4 text-small text-negative">
          {errorMessage(t, error)}
        </p>
      ) : null}
      {recent.length > 0 ? (
        <section aria-labelledby="recent" className="mt-8">
          <h2 id="recent" className="caption-label mb-2 text-text-3">
            {t('welcome.recent')}
          </h2>
          <ul className="divide-y divide-border rounded-md border border-border bg-surface">
            {recent.map((r) => (
              <li key={r.index}>
                <button
                  type="button"
                  onClick={() => openRecent.mutate(r.index)}
                  className="flex w-full flex-col px-4 py-2.5 text-start hover:bg-surface-2"
                >
                  <span className="text-body font-medium">{r.name}</span>
                  <span className="truncate text-caption text-text-3">{r.folder}</span>
                </button>
              </li>
            ))}
          </ul>
        </section>
      ) : null}
      {backend && !backend.hasFiles ? (
        <p className="mt-6 text-center text-caption text-text-3">{t('welcome.browserNote')}</p>
      ) : null}
    </AuthLayout>
  );
}
