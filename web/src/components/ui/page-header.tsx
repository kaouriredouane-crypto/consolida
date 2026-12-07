import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

interface PageHeaderProps {
  breadcrumb: string[];
  title: string;
  subtitle: string;
  actions?: ReactNode;
  badge?: ReactNode;
}

/** Breadcrumb, H1 and subtitle (scope, version, date) — DESIGN §3. */
export function PageHeader({ breadcrumb, title, subtitle, actions, badge }: PageHeaderProps) {
  const { t } = useTranslation();
  return (
    <header className="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div className="min-w-0">
        <nav aria-label={t('common.breadcrumb')}>
          <ol className="kicker flex flex-wrap items-center gap-1.5">
            {breadcrumb.map((item, i) => (
              <li key={item} className="flex items-center gap-1.5">
                {i > 0 ? <span aria-hidden="true">/</span> : null}
                <span aria-current={i === breadcrumb.length - 1 ? 'page' : undefined}>{item}</span>
              </li>
            ))}
          </ol>
        </nav>
        <div className="mt-2 flex flex-wrap items-center gap-3">
          <h1 className="title-face text-h1 font-semibold text-text">{title}</h1>
          {badge}
        </div>
        <p className="mt-1.5 text-body text-text-2">{subtitle}</p>
      </div>
      {actions ? <div className="flex shrink-0 flex-wrap items-center gap-2">{actions}</div> : null}
    </header>
  );
}
