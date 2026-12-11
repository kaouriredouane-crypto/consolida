import { Link } from '@tanstack/react-router';
import { Building2, CalendarPlus, Upload } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/button';

/** Where the main action of an empty state leads (DESIGN §9: one main action). */
export type EmptyActionKind = 'versions' | 'import' | 'structure';

const TARGETS = {
  versions: { to: '/settings/versions', icon: CalendarPlus, label: 'emptyAction.versions' },
  import: { to: '/import', icon: Upload, label: 'emptyAction.import' },
  structure: { to: '/structure', icon: Building2, label: 'emptyAction.structure' },
} as const;

/** Main action of an empty state: a link to the screen that fills it. */
export function EmptyAction({ kind }: { kind: EmptyActionKind }) {
  const { t } = useTranslation();
  const target = TARGETS[kind];
  const Icon = target.icon;
  return (
    <Button asChild>
      <Link to={target.to} data-testid={`empty-action-${kind}`}>
        <Icon aria-hidden="true" />
        {t(target.label)}
      </Link>
    </Button>
  );
}
