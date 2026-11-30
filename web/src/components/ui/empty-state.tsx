import type { ReactNode } from 'react';

/** Monochrome line illustration (inline SVG, token colours). */
function Illustration() {
  return (
    <svg viewBox="0 0 120 88" aria-hidden="true" className="h-20 w-28 text-text-3">
      <rect x="14" y="10" width="72" height="56" rx="8" fill="none" stroke="currentColor" strokeWidth="1.5" />
      <path d="M26 26h36M26 36h48M26 46h28" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
      <circle cx="88" cy="62" r="16" className="fill-surface" stroke="var(--accent)" strokeWidth="1.5" />
      <path d="M81 62h14M88 55v14" stroke="var(--accent)" strokeWidth="1.5" strokeLinecap="round" />
    </svg>
  );
}

interface EmptyStateProps {
  title: string;
  body: string;
  action?: ReactNode;
}

/** Empty state (DESIGN §5): illustration, title, one sentence, one action. */
export function EmptyState({ title, body, action }: EmptyStateProps) {
  return (
    <div className="flex flex-col items-center px-6 py-10 text-center">
      <Illustration />
      <h3 className="mt-4 text-h3 font-semibold text-text">{title}</h3>
      <p className="mt-1 max-w-sm text-small text-text-2">{body}</p>
      {action ? <div className="mt-5">{action}</div> : null}
    </div>
  );
}
