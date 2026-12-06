import * as Dialog from '@radix-ui/react-dialog';
import { Button } from './button';

interface ConfirmDialogProps {
  open: boolean;
  title: string;
  body: string;
  confirmLabel: string;
  cancelLabel: string;
  error?: string | null | undefined;
  pending?: boolean;
  /** `primary` for a confirmation that destroys nothing. */
  tone?: 'destructive' | 'primary';
  onConfirm: () => void;
  onCancel: () => void;
}

/** Modal confirmation of a destructive action (DESIGN §5). */
export function ConfirmDialog({
  open,
  title,
  body,
  confirmLabel,
  cancelLabel,
  error,
  pending = false,
  tone = 'destructive',
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  return (
    <Dialog.Root open={open} onOpenChange={(o) => !o && onCancel()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-50 bg-overlay" />
        <Dialog.Content
          data-testid="confirm-dialog"
          className="fixed start-1/2 top-1/3 z-50 w-[calc(100%-2rem)] max-w-md -translate-x-1/2 rounded-lg border border-border bg-surface p-6 shadow-float"
        >
          <Dialog.Title className="text-h2 font-semibold">{title}</Dialog.Title>
          <Dialog.Description className="mt-2 text-body text-text-2">{body}</Dialog.Description>
          {error ? (
            <p role="alert" className="mt-3 text-small text-negative" data-testid="confirm-error">
              {error}
            </p>
          ) : null}
          <div className="mt-6 flex justify-end gap-2">
            <Dialog.Close asChild>
              <Button variant="secondary">{cancelLabel}</Button>
            </Dialog.Close>
            <Button
              variant={tone === 'primary' ? 'primary' : 'destructive'}
              disabled={pending}
              onClick={onConfirm}
              data-testid="confirm-ok"
            >
              {confirmLabel}
            </Button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
