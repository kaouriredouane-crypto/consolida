import { FlaskConical } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useProjectStatus } from '@/project/use-project';

/**
 * Dashboards still show the demo figures until import and consolidation
 * (versions 0.3 and 0.4): say it plainly on a real project.
 */
export function DemoDataBanner() {
  const { t } = useTranslation();
  const meta = useProjectStatus().data?.meta;
  if (!meta || meta.demo) return null;
  return (
    <p
      data-testid="demo-data-banner"
      className="flex items-start gap-2 rounded-sm bg-accent-soft px-4 py-2.5 text-small text-accent"
    >
      <FlaskConical className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
      {t('shell.demoBanner')}
    </p>
  );
}
