import type { ShareAccessOutcome } from '@/backend/generated/ShareAccessOutcome';
import type { ShareRecord } from '@/backend/generated/ShareRecord';
import { SidePanel } from '@/components/ui/side-panel';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import { useCodeT } from '@/lib/i18n-helpers';

const TONE: Record<ShareAccessOutcome, Tone> = {
  OPENED: 'positive',
  WRONG_PIN: 'warning',
  BLOCKED: 'negative',
};

/** Journal of accesses to a Wi-Fi share (EX-S03), newest first. */
export function ShareAccesses({ share, onClose }: { share: ShareRecord; onClose: () => void }) {
  const { t, tc, locale } = useCodeT();
  const date = (ms: number) =>
    new Intl.DateTimeFormat(locale, { dateStyle: 'short', timeStyle: 'medium' }).format(ms);
  const rows = [...share.accesses].reverse();
  return (
    <SidePanel
      open
      onOpenChange={(o) => (o ? undefined : onClose())}
      title={t('shares.accesses.title')}
      description={`${share.title} · ${t('shares.accesses.body')}`}
    >
      {rows.length === 0 ? (
        <p className="text-small text-text-2" data-testid="share-accesses-empty">
          {t('shares.accesses.empty')}
        </p>
      ) : (
        <table className="w-full text-small" data-testid="share-accesses-table">
          <thead>
            <tr className="border-b border-border text-text-3">
              {['at', 'ip', 'outcome'].map((c) => (
                <th key={c} scope="col" className="caption-label py-2 pe-3 text-start">
                  {tc(`shares.accesses.columns.${c}`)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((a, i) => (
              <tr key={`${a.atMs}-${i}`} className="border-b border-border last:border-0">
                <td className="py-2 pe-3 whitespace-nowrap tabular">{date(a.atMs)}</td>
                <td className="py-2 pe-3 font-mono text-caption">{a.ip}</td>
                <td className="py-2">
                  <StatusChip tone={TONE[a.outcome]}>{tc(`shares.accesses.outcome.${a.outcome}`)}</StatusChip>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </SidePanel>
  );
}
