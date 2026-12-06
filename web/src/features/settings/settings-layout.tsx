import { Link, Outlet } from '@tanstack/react-router';
import { PageHeader } from '@/components/ui/page-header';
import { useCodeT } from '@/lib/i18n-helpers';
import { useSettings } from './use-settings';

export const SETTINGS_SECTIONS = [
  { key: 'holding', to: '/settings' },
  { key: 'versions', to: '/settings/versions' },
  { key: 'accounts', to: '/settings/accounts' },
  { key: 'mapping', to: '/settings/mapping' },
  { key: 'rates', to: '/settings/rates' },
  { key: 'drivers', to: '/settings/drivers' },
  { key: 'thresholds', to: '/settings/thresholds' },
  { key: 'allocation', to: '/settings/allocation' },
  { key: 'intercompany', to: '/settings/intercompany' },
  { key: 'axes', to: '/settings/axes' },
  { key: 'kpi', to: '/settings/kpi' },
  { key: 'sharing', to: '/settings/sharing' },
] as const;

/** Reference data pages (EX-P01, EX-P04, EX-P05, EX-P10 to EX-P23). */
export function SettingsLayout() {
  const { t, tc } = useCodeT();
  const canEdit = useSettings().data?.canEdit;
  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.settings'), t('nav.settings')]}
        title={t('settings.title')}
        subtitle={t('settings.subtitle')}
      />
      <nav aria-label={t('settings.sections')} className="-mx-4 overflow-x-auto px-4 md:mx-0 md:px-0">
        <ul className="flex min-w-max gap-1 border-b border-border" data-testid="settings-tabs">
          {SETTINGS_SECTIONS.map((s) => (
            <li key={s.key}>
              <Link
                to={s.to}
                activeOptions={{ exact: true }}
                className="-mb-px flex h-10 items-center border-b-2 border-transparent px-3 text-body text-text-2 transition-colors duration-150 hover:text-text"
                activeProps={{ className: 'border-accent font-medium text-text', 'aria-current': 'page' }}
                data-testid={`settings-tab-${s.key}`}
              >
                {tc(`settings.${s.key}.tab`)}
              </Link>
            </li>
          ))}
        </ul>
      </nav>
      {canEdit === false ? (
        <p
          className="rounded-sm bg-surface-2 px-4 py-2.5 text-small text-text-2"
          data-testid="settings-readonly"
        >
          {t('settings.readOnly')}
        </p>
      ) : null}
      <Outlet />
    </div>
  );
}
