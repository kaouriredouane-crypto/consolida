import type { Proposal } from '@/backend/generated/Proposal';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { accountLabel } from './format';

const CELL = 'px-3 py-1.5 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-1.5 text-end font-medium whitespace-nowrap';

/** Journal lines of a proposal (debit / credit) and its supporting figures. */
export function ProposalLines({ proposal, id }: { proposal: Proposal; id: string }) {
  const { t, tc, i18n } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const exists = (k: string) => i18n.exists(k);
  const debit = proposal.lines.reduce((s, l) => s + Math.max(l.cents, 0), 0);
  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-[3fr_2fr]">
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full min-w-[30rem] text-small" data-testid={`ifrs-lines-${id}`}>
          <caption className="sr-only">{t('ifrs.lines.caption')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="px-3 py-1.5 text-start font-medium">
                {t('ifrs.lines.account')}
              </th>
              <th scope="col" className={HEAD}>
                {t('ifrs.lines.debit')}
              </th>
              <th scope="col" className={HEAD}>
                {t('ifrs.lines.credit')}
              </th>
            </tr>
          </thead>
          <tbody>
            {proposal.lines.map((l) => (
              <tr key={l.code} className="border-t border-border/60">
                <th scope="row" className="px-3 py-1.5 text-start font-normal">
                  <span className="me-2 tabular text-text-3">{l.code}</span>
                  {accountLabel(l.code, tc, exists)}
                </th>
                <td className={CELL}>{l.cents > 0 ? money(l.cents, unit) : ''}</td>
                <td className={CELL}>{l.cents < 0 ? money(-l.cents, unit) : ''}</td>
              </tr>
            ))}
            <tr className="border-t-2 border-border bg-surface-2 font-semibold">
              <th scope="row" className="px-3 py-1.5 text-start">
                {t('ifrs.lines.total')}
              </th>
              <td className={CELL}>{money(debit, unit)}</td>
              <td className={CELL}>{money(debit, unit)}</td>
            </tr>
          </tbody>
        </table>
      </div>
      <dl
        className="grid grid-cols-[1fr_auto] content-start gap-x-4 gap-y-1.5 text-small"
        data-testid={`ifrs-details-${id}`}
      >
        {proposal.details.map((d, i) => (
          <div key={i} className="contents">
            <dt className="text-text-2">
              {tc(`ifrs.details.${d.key}`)}
              {d.item ? <span className="ms-1 text-text-3">· {d.item}</span> : null}
            </dt>
            <dd className="text-end tabular">{money(d.cents, unit)}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}
