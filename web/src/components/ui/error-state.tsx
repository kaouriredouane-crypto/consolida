import { RotateCw, TriangleAlert } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button } from './button';

/** Readable error with a recovery action (DESIGN §9). */
export function ErrorState({ onRetry, message }: { onRetry: () => void; message?: string | undefined }) {
  const { t } = useTranslation();
  return (
    <div role="alert" className="mx-auto flex max-w-md flex-col items-center px-6 py-16 text-center">
      <span className="grid size-12 place-items-center rounded-full bg-negative/10 text-negative-text">
        <TriangleAlert className="size-6" aria-hidden="true" />
      </span>
      <h2 className="mt-4 text-h2 font-semibold">{t('states.errorTitle')}</h2>
      <p className="mt-2 text-body text-text-2">{message ?? t('states.errorBody')}</p>
      <Button className="mt-6" onClick={onRetry}>
        <RotateCw aria-hidden="true" />
        {t('states.retry')}
      </Button>
    </div>
  );
}
