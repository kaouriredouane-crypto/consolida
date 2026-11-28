import { useTranslation } from 'react-i18next';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { useAppInfo, useBackendKind } from './queries';

export function StatusCard() {
  const { t } = useTranslation();
  const info = useAppInfo();
  const kind = useBackendKind();
  const ready = info.data && kind.data;

  const rows = ready
    ? [
        {
          label: t('home.status.core'),
          value: t('home.status.coreValue', { version: info.data.coreVersion }),
        },
        {
          label: t('home.status.backend'),
          value: kind.data === 'tauri' ? t('home.status.backendTauri') : t('home.status.backendMock'),
        },
        {
          label: t('home.status.schema'),
          value: t('home.status.schemaValue', { version: info.data.schemaVersion }),
        },
      ]
    : [];

  return (
    <Card aria-labelledby="status-title" data-testid="status-card">
      <CardHeader
        titleId="status-title"
        title={t('home.status.title')}
        action={ready ? <StatusChip tone="positive">{t('home.status.ready')}</StatusChip> : null}
      />
      <CardBody>
        <dl className="divide-y divide-border">
          {ready
            ? rows.map((row) => (
                <div key={row.label} className="flex items-baseline justify-between gap-4 py-3">
                  <dt className="shrink-0 text-small text-text-2">{row.label}</dt>
                  <dd className="text-end text-body font-medium tabular">{row.value}</dd>
                </div>
              ))
            : [0, 1, 2].map((i) => (
                <div key={i} className="flex justify-between gap-4 py-3">
                  <Skeleton className="h-4 w-28" />
                  <Skeleton className="h-4 w-40" />
                </div>
              ))}
        </dl>
      </CardBody>
    </Card>
  );
}
