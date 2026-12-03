import { Bookmark, X } from 'lucide-react';
import type { StructureView } from '@/backend/generated/StructureView';
import type { Version } from '@/backend/generated/Version';
import { Button } from '@/components/ui/button';
import { useCodeT } from '@/lib/i18n-helpers';
import { defaultConfig } from './config';
import { useWizard } from './store';

/** A saved profile was recognised in the file's header (EX-I11). */
export function ProfileBanner({
  structure,
  versions,
}: {
  structure: StructureView | undefined;
  versions: Version[];
}) {
  const { t } = useCodeT();
  const { profile, stage, config, dropProfile } = useWizard();
  if (!profile || !stage || !config || !structure) return null;
  return (
    <div
      className="mb-5 flex flex-wrap items-center justify-between gap-3 rounded-md border border-accent/30 bg-accent-soft px-4 py-3 text-small"
      data-testid="import-profile-banner"
    >
      <p className="flex items-center gap-2">
        <Bookmark className="size-4 shrink-0 text-accent" aria-hidden="true" />
        <span>{t('import.profiles.recognised', { name: profile })}</span>
      </p>
      <Button
        variant="ghost"
        size="sm"
        onClick={() => dropProfile(defaultConfig(stage.analysis, structure, versions, config.target))}
        data-testid="import-profile-drop"
      >
        <X aria-hidden="true" />
        {t('import.profiles.drop')}
      </Button>
    </div>
  );
}
