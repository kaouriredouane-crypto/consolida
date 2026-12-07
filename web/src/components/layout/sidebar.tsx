import { Link } from '@tanstack/react-router';
import { ChevronsLeft, ChevronsRight, Database } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { NAV } from '@/app/nav';
import { useSettings } from '@/features/settings/use-settings';
import { cn } from '@/lib/cn';
import { useProjectStatus } from '@/project/use-project';
import { usePreferences } from '@/stores/preferences';
import { BrandMark } from './brand-mark';

/** Collapsible sidebar, 248 px / 64 px (DESIGN §3). */
export function Sidebar() {
  const { t } = useTranslation();
  const { sidebarCollapsed: collapsed, setSidebarCollapsed } = usePreferences();
  const status = useProjectStatus().data;
  const logo = useSettings().data?.holding.logo;
  const grants = status?.session?.grants ?? [];
  const allowed = (p?: string) => !p || grants.some((g) => g.permission === p && g.access !== 'DENIED');
  const groups = NAV.map((g) => ({ ...g, items: g.items.filter((i) => allowed(i.requires)) })).filter(
    (g) => g.items.length > 0,
  );
  return (
    <aside
      className={cn(
        'hidden shrink-0 border-e border-border bg-bg transition-[width] duration-200 ease-standard md:block',
        collapsed ? 'w-16' : 'w-[var(--sidebar-width)]',
      )}
    >
      <div className="sticky top-0 flex h-dvh flex-col">
        <div className="flex h-[var(--topbar-height)] items-center gap-3 border-b border-border px-4">
          {logo ? (
            <img
              src={logo}
              alt=""
              className="size-8 shrink-0 rounded-md object-contain"
              data-testid="holding-logo"
            />
          ) : (
            <BrandMark className="size-8 shrink-0" />
          )}
          {collapsed ? null : (
            <div className="min-w-0">
              <p className="text-h3 font-semibold text-text">{t('app.name')}</p>
              <p className="truncate text-caption text-text-3">{status?.meta?.holdingName ?? ''}</p>
            </div>
          )}
        </div>
        <nav aria-label={t('nav.label')} className="flex flex-1 flex-col gap-5 overflow-y-auto p-3">
          {groups.map((group) => (
            <div key={group.key}>
              {collapsed ? null : (
                <p className="caption-label px-3 pb-1.5 text-text-3">{t(`nav.groups.${group.key}`)}</p>
              )}
              <ul className="flex flex-col gap-0.5">
                {group.items.map(({ key, to, icon: Icon }) => {
                  const label = t(`nav.${key}`);
                  const inner = (
                    <>
                      <Icon className="size-4 shrink-0" aria-hidden="true" />
                      {collapsed ? (
                        <span className="sr-only">{label}</span>
                      ) : (
                        <span className="flex-1 truncate">{label}</span>
                      )}
                      {!to && !collapsed ? (
                        <span className="text-caption text-text-3">{t('nav.soon')}</span>
                      ) : null}
                    </>
                  );
                  const base =
                    'flex h-9 items-center gap-3 rounded-sm px-3 text-body transition-colors duration-150';
                  return (
                    <li key={key}>
                      {to ? (
                        <Link
                          to={to}
                          title={collapsed ? label : undefined}
                          className={base}
                          inactiveProps={{ className: 'text-text-2 hover:bg-surface-2 hover:text-text' }}
                          activeProps={{
                            className:
                              'bg-nav-active font-semibold text-nav-active-text hover:bg-nav-active hover:text-nav-active-text',
                            'aria-current': 'page',
                          }}
                          activeOptions={{ exact: to === '/' }}
                        >
                          {inner}
                        </Link>
                      ) : (
                        <span aria-disabled="true" className={cn(base, 'cursor-default text-text-3')}>
                          {inner}
                        </span>
                      )}
                    </li>
                  );
                })}
              </ul>
            </div>
          ))}
        </nav>
        <div className="border-t border-border p-3">
          <div
            className={cn(
              'flex items-center gap-3 rounded-sm bg-surface-2 p-2.5',
              collapsed && 'justify-center',
            )}
          >
            <Database className="size-4 shrink-0 text-text-2" aria-hidden="true" />
            {collapsed ? null : (
              <div className="min-w-0">
                <p className="truncate text-small font-medium text-text">{t('app.demoFile')}</p>
                <p className="truncate text-caption text-text-3">{t('app.demoData')}</p>
              </div>
            )}
          </div>
          <button
            type="button"
            onClick={() => setSidebarCollapsed(!collapsed)}
            className="mt-2 flex h-8 w-full items-center justify-center gap-2 rounded-sm text-small text-text-3 hover:bg-surface-2 hover:text-text"
          >
            {collapsed ? (
              <ChevronsRight className="rtl:-scale-x-100 size-4" aria-hidden="true" />
            ) : (
              <ChevronsLeft className="rtl:-scale-x-100 size-4" aria-hidden="true" />
            )}
            <span className={collapsed ? 'sr-only' : ''}>
              {collapsed ? t('nav.expand') : t('nav.collapse')}
            </span>
          </button>
        </div>
      </div>
    </aside>
  );
}
