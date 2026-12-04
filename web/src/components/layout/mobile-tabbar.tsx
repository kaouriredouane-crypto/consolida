import { Link } from '@tanstack/react-router';
import {
  ChartColumn,
  ChartNoAxesColumnIncreasing,
  Ellipsis,
  GraduationCap,
  LayoutDashboard,
} from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { usePalette } from '../command-palette';

/** Bottom tab navigation on mobile (DESIGN §8), 44 px touch targets. */
export function MobileTabbar() {
  const { t } = useTranslation();
  const openPalette = usePalette((s) => s.setOpen);
  const tab = 'flex min-h-11 flex-1 flex-col items-center justify-center gap-0.5 text-caption text-text-3';
  const active = { className: 'text-accent', 'aria-current': 'page' as const };
  return (
    <nav
      aria-label={t('nav.label')}
      className="fixed inset-x-0 bottom-0 z-30 flex border-t border-border bg-surface/95 px-2 pb-[env(safe-area-inset-bottom)] backdrop-blur md:hidden"
    >
      <Link to="/" className={tab} activeProps={active} activeOptions={{ exact: true, includeHash: false }}>
        <LayoutDashboard className="size-5" aria-hidden="true" />
        {t('nav.mobile.summary')}
      </Link>
      <Link to="/pnl" className={tab} activeProps={active}>
        <ChartColumn className="size-5" aria-hidden="true" />
        {t('nav.mobile.pnl')}
      </Link>
      <Link to="/bridge" className={tab} activeProps={active}>
        <ChartNoAxesColumnIncreasing className="size-5" aria-hidden="true" />
        {t('nav.mobile.variances')}
      </Link>
      <Link to="/pedagogy" className={tab} activeProps={active}>
        <GraduationCap className="size-5" aria-hidden="true" />
        {t('nav.mobile.pedagogy')}
      </Link>
      <button type="button" className={tab} onClick={() => openPalette(true)}>
        <Ellipsis className="size-5" aria-hidden="true" />
        {t('nav.mobile.more')}
      </button>
    </nav>
  );
}
