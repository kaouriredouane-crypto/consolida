import { useQueryClient } from '@tanstack/react-query';
import { useEffect, useRef, type ReactNode } from 'react';
import type { ProjectStatus } from '@/backend';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import { applyAccent } from '@/lib/color';
import { errorCode } from '@/lib/errors';
import { readPreference } from '@/lib/preferences';
import { rpc, STATUS_KEY, useProjectStatus } from '@/project/use-project';
import { ChangePasswordScreen } from './change-password-screen';
import { LoginScreen } from './login-screen';
import { useSessionMemo } from './session-memo';
import { WelcomeScreen } from './welcome-screen';

const ACTIVITY_EVENTS = ['pointerdown', 'keydown', 'wheel', 'touchstart'] as const;

/**
 * Inactivity lock (EX-SEC03): user activity is reported to the core at
 * most once a minute; after `idleMinutes` without activity, the project is
 * locked (the core enforces it too, on every request).
 */
function useIdleLock(status: ProjectStatus | undefined) {
  const client = useQueryClient();
  const setIdleLocked = useSessionMemo((s) => s.setIdleLocked);
  const lastActivity = useRef(0);
  const lastTouch = useRef(0);
  const open = status?.state === 'OPEN';
  const idleMs = (status?.meta?.idleMinutes ?? 10) * 60_000;

  useEffect(() => {
    if (!open) return;
    lastActivity.current = Date.now();
    const onActivity = () => {
      lastActivity.current = Date.now();
      if (Date.now() - lastTouch.current > 60_000) {
        lastTouch.current = Date.now();
        rpc<ProjectStatus>({ cmd: 'touch' }).catch((e: unknown) => {
          if (errorCode(e) === 'LOCKED') void client.invalidateQueries({ queryKey: STATUS_KEY });
        });
      }
    };
    ACTIVITY_EVENTS.forEach((ev) => window.addEventListener(ev, onActivity, { passive: true }));
    const timer = setInterval(() => {
      if (Date.now() - lastActivity.current > idleMs) {
        setIdleLocked(true);
        void rpc<ProjectStatus>({ cmd: 'lock' }).then((s) => client.setQueryData(STATUS_KEY, s));
      }
    }, 15_000);
    return () => {
      ACTIVITY_EVENTS.forEach((ev) => window.removeEventListener(ev, onActivity));
      clearInterval(timer);
    };
  }, [open, idleMs, client, setIdleLocked]);
}

/** The holding colour of the open project, else the local preference. */
export function restoreAccent(status: ProjectStatus | undefined): void {
  applyAccent((status?.state === 'OPEN' ? status.meta?.accent : null) ?? readPreference('accent'));
}

/** Welcome, login, password change, or the application. */
export function ProjectGate({ children }: { children: ReactNode }) {
  const status = useProjectStatus();
  const client = useQueryClient();
  useIdleLock(status.data);
  const state = status.data?.state;
  const accent = status.data?.meta?.accent;
  useEffect(
    () => applyAccent((state === 'OPEN' ? accent : null) ?? readPreference('accent')),
    [state, accent],
  );
  useEffect(() => {
    // Locked or closed: project data loaded in the interface is dropped.
    if (state && state !== 'OPEN') {
      client.removeQueries({
        predicate: (q) =>
          !['project-status', 'demo-snapshot', 'backend', 'recent-projects', 'app-info'].includes(
            String(q.queryKey[0]),
          ),
      });
    }
  }, [state, client]);
  if (status.isError) return <ErrorState onRetry={() => void status.refetch()} />;
  if (!status.data) {
    return (
      <div className="grid min-h-dvh place-items-center" aria-busy="true">
        <Skeleton className="h-64 w-full max-w-md rounded-lg" />
      </div>
    );
  }
  switch (status.data.state) {
    case 'NONE':
      return <WelcomeScreen />;
    case 'LOCKED':
      return <LoginScreen status={status.data} />;
    default:
      return status.data.session?.mustChangePassword ? <ChangePasswordScreen /> : <>{children}</>;
  }
}
