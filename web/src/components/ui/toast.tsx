import { CircleCheck, X } from 'lucide-react';
import { useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import { create } from 'zustand';

interface Toast {
  id: number;
  text: string;
  actionLabel?: string | undefined;
  onAction?: (() => void) | undefined;
}

interface ToastState {
  toasts: Toast[];
  push: (toast: Omit<Toast, 'id'>) => void;
  dismiss: (id: number) => void;
}

let nextId = 1;

export const useToasts = create<ToastState>((set) => ({
  toasts: [],
  push: (toast) => set((s) => ({ toasts: [...s.toasts.slice(-2), { ...toast, id: nextId++ }] })),
  dismiss: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),
}));

function ToastItem({ toast }: { toast: Toast }) {
  const { t } = useTranslation();
  const dismiss = useToasts((s) => s.dismiss);
  useEffect(() => {
    const timer = setTimeout(() => dismiss(toast.id), 4_000);
    return () => clearTimeout(timer);
  }, [toast.id, dismiss]);
  return (
    <div
      role="status"
      className="flex w-80 items-center gap-3 rounded-md border border-border bg-surface px-4 py-3 text-body shadow-float"
    >
      <CircleCheck className="size-4 shrink-0 text-positive" aria-hidden="true" />
      <p className="flex-1 text-text">{toast.text}</p>
      {toast.actionLabel ? (
        <button
          type="button"
          className="text-small font-semibold text-accent hover:underline"
          onClick={() => {
            toast.onAction?.();
            dismiss(toast.id);
          }}
        >
          {toast.actionLabel}
        </button>
      ) : null}
      <button
        type="button"
        aria-label={t('common.close')}
        onClick={() => dismiss(toast.id)}
        className="text-text-3 hover:text-text"
      >
        <X className="size-4" aria-hidden="true" />
      </button>
    </div>
  );
}

/** Notifications, bottom right, 4 s, with an undo action when relevant. */
export function Toaster() {
  const toasts = useToasts((s) => s.toasts);
  return (
    <div
      aria-live="polite"
      className="pointer-events-none fixed end-6 bottom-20 z-50 flex flex-col gap-2 md:bottom-6"
    >
      {toasts.map((t) => (
        <div key={t.id} className="pointer-events-auto">
          <ToastItem toast={t} />
        </div>
      ))}
    </div>
  );
}
