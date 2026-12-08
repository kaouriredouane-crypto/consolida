import * as Dialog from '@radix-ui/react-dialog';
import type { ReactNode } from 'react';
import { Button } from './button';

interface FormDialogProps {
  open: boolean;
  title: string;
  body: string;
  submitLabel: string;
  cancelLabel: string;
  canSubmit: boolean;
  pending?: boolean;
  error?: string | null | undefined;
  destructive?: boolean;
  /** Wider dialog, for a form with two columns. */
  wide?: boolean;
  testId: string;
  onSubmit: () => void;
  onCancel: () => void;
  children: ReactNode;
}

/** Modal form for a journalled action that needs input (reason, code…). */
export function FormDialog({
  open,
  title,
  body,
  submitLabel,
  cancelLabel,
  canSubmit,
  pending = false,
  error,
  destructive = false,
  wide = false,
  testId,
  onSubmit,
  onCancel,
  children,
}: FormDialogProps) {
  return (
    <Dialog.Root open={open} onOpenChange={(o) => !o && onCancel()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-50 bg-overlay" />
        <Dialog.Content
          data-testid={testId}
          className={`fixed left-1/2 top-[15%] z-50 max-h-[80vh] w-[calc(100%-2rem)] -translate-x-1/2 overflow-y-auto rounded-lg border border-border bg-surface p-6 shadow-float ${wide ? 'max-w-2xl' : 'max-w-md'}`}
        >
          <form
            onSubmit={(e) => {
              e.preventDefault();
              if (canSubmit && !pending) onSubmit();
            }}
          >
            <Dialog.Title className="text-h2 font-semibold">{title}</Dialog.Title>
            <Dialog.Description className="mt-2 text-body text-text-2">{body}</Dialog.Description>
            <div className="mt-5 flex flex-col gap-4">{children}</div>
            {error ? (
              <p role="alert" className="mt-3 text-small text-negative" data-testid={`${testId}-error`}>
                {error}
              </p>
            ) : null}
            <div className="mt-6 flex justify-end gap-2">
              <Dialog.Close asChild>
                <Button variant="secondary">{cancelLabel}</Button>
              </Dialog.Close>
              <Button
                type="submit"
                variant={destructive ? 'destructive' : 'primary'}
                disabled={!canSubmit || pending}
                data-testid={`${testId}-ok`}
              >
                {submitLabel}
              </Button>
            </div>
          </form>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
