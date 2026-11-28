import {
  Building2,
  ChartColumn,
  GraduationCap,
  House,
  Share2,
  Target,
  Upload,
  type LucideIcon,
} from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { cn } from '@/lib/cn';
import { BrandMark } from './brand-mark';

type NavKey = 'home' | 'dashboards' | 'import' | 'pedagogy' | 'kpi' | 'share' | 'admin';

const items: { key: NavKey; icon: LucideIcon; enabled: boolean }[] = [
  { key: 'home', icon: House, enabled: true },
  { key: 'dashboards', icon: ChartColumn, enabled: false },
  { key: 'import', icon: Upload, enabled: false },
  { key: 'pedagogy', icon: GraduationCap, enabled: false },
  { key: 'kpi', icon: Target, enabled: false },
  { key: 'share', icon: Share2, enabled: false },
  { key: 'admin', icon: Building2, enabled: false },
];

export function Sidebar() {
  const { t } = useTranslation();
  return (
    <aside className="hidden w-[var(--sidebar-width)] shrink-0 flex-col border-e border-border bg-surface md:flex">
      <div className="flex h-[var(--topbar-height)] items-center gap-3 border-b border-border px-5">
        <BrandMark className="size-7" />
        <div className="min-w-0">
          <p className="text-h3 font-semibold text-text">{t('app.name')}</p>
          <p className="truncate text-caption text-text-3">{t('app.tagline')}</p>
        </div>
      </div>
      <nav aria-label={t('nav.label')} className="flex flex-1 flex-col gap-0.5 p-3">
        {items.map(({ key, icon: Icon, enabled }) => (
          <a
            key={key}
            href={enabled ? '#/' : undefined}
            aria-current={key === 'home' ? 'page' : undefined}
            aria-disabled={enabled ? undefined : true}
            className={cn(
              'flex h-9 items-center gap-3 rounded-sm px-3 text-body',
              key === 'home' ? 'bg-accent-soft font-medium text-accent' : 'text-text-3',
              enabled ? 'hover:bg-surface-2' : 'cursor-default',
            )}
          >
            <Icon className="size-4" aria-hidden="true" />
            <span className="flex-1 truncate">{t(`nav.${key}`)}</span>
            {enabled ? null : <span className="text-caption text-text-3">{t('nav.soon')}</span>}
          </a>
        ))}
      </nav>
    </aside>
  );
}
