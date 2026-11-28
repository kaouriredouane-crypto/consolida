import { useTranslation } from 'react-i18next';
import { Card, CardBody, CardHeader } from '@/components/ui/card';

const steps = [
  { key: 'design', version: 'v0.1.0' },
  { key: 'setup', version: 'v0.2.0' },
  { key: 'import', version: 'v0.3.0' },
] as const;

export function NextStepCard() {
  const { t } = useTranslation();
  return (
    <Card aria-labelledby="next-title">
      <CardHeader titleId="next-title" title={t('home.next.title')} subtitle={t('home.next.body')} />
      <CardBody>
        <ol className="space-y-2">
          {steps.map((step, index) => (
            <li key={step.key} className="flex items-center gap-3 rounded-sm bg-surface-2 px-3 py-2.5">
              <span
                aria-hidden="true"
                className={
                  index === 0
                    ? 'grid size-6 place-items-center rounded-full bg-accent text-caption font-semibold text-accent-contrast'
                    : 'grid size-6 place-items-center rounded-full border border-border text-caption font-semibold text-text-3'
                }
              >
                {index + 1}
              </span>
              <span className="flex-1 text-body">{t(`home.next.steps.${step.key}`)}</span>
              <span className="text-caption tabular text-text-3">{step.version}</span>
            </li>
          ))}
        </ol>
      </CardBody>
    </Card>
  );
}
