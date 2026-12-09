import type { JournalLine } from '@/backend/generated/JournalLine';
import type { StatutoryView } from '@/backend/generated/StatutoryView';
import { Card, CardBody, CardFooter, CardHeader } from '@/components/ui/card';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';
const START = 'px-3 py-2 text-start font-medium whitespace-nowrap';

/** Label of a journal line: the CGNC account, or the dedicated consolidation heading. */
export function journalLabel(l: JournalLine, tc: (k: string, o?: Record<string, string>) => string) {
  return l.kind === 'ACCOUNT'
    ? tc('statutory.journal.account', { code: l.code })
    : tc(`balance.rows.${l.kind}`);
}

/** Consolidation journal: every line of the entries, debit and credit. */
export function JournalCard({ view }: { view: StatutoryView }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const debit = view.journal.reduce((s, l) => s + Math.max(l.cents, 0), 0);
  const credit = view.journal.reduce((s, l) => s + Math.max(-l.cents, 0), 0);
  return (
    <Card>
      <CardHeader title={t('statutory.journal.title')} subtitle={t('statutory.journal.subtitle')} />
      <CardBody>
        {view.journal.length === 0 ? (
          <p className="text-small text-text-2" data-testid="sc-journal-empty">
            {t('statutory.journal.empty')}
          </p>
        ) : (
          <div
            tabIndex={0}
            className="scroll-region max-h-[36rem] overflow-auto rounded-md border border-border bg-surface"
          >
            <table className="w-full min-w-[52rem] text-small" data-testid="sc-journal">
              <caption className="sr-only">{t('statutory.journal.caption')}</caption>
              <thead className="sticky top-0 bg-surface text-caption text-text-3">
                <tr>
                  <th scope="col" className={START}>
                    {t('statutory.journal.subsidiary')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.journal.holder')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.journal.step')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.journal.line')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.journal.debit')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.journal.credit')}
                  </th>
                </tr>
              </thead>
              <tbody>
                {view.journal.map((l, i) => {
                  const first = i === 0 || view.journal[i - 1]?.subsidiary !== l.subsidiary;
                  return (
                    <tr
                      key={i}
                      className={first ? 'border-t-2 border-border' : 'border-t border-border/60'}
                      data-testid="sc-journal-line"
                    >
                      <td className="px-3 py-1.5 font-medium">{first ? l.subsidiary : ''}</td>
                      <td className="px-3 py-1.5 text-text-2">{l.holder ?? ''}</td>
                      <td className="px-3 py-1.5 text-text-2">{tc(`statutory.steps.${l.step}`)}</td>
                      <td className="px-3 py-1.5">{journalLabel(l, tc)}</td>
                      <td className={CELL}>{l.cents > 0 ? money(l.cents, unit) : ''}</td>
                      <td className={CELL}>{l.cents < 0 ? money(-l.cents, unit) : ''}</td>
                    </tr>
                  );
                })}
                <tr
                  className="border-t-2 border-border bg-surface-2 font-semibold"
                  data-testid="sc-journal-total"
                >
                  <th scope="row" colSpan={4} className="px-3 py-2 text-start">
                    {t('statutory.journal.total')}
                  </th>
                  <td className={CELL}>{money(debit, unit)}</td>
                  <td className={CELL}>{money(credit, unit)}</td>
                </tr>
              </tbody>
            </table>
          </div>
        )}
      </CardBody>
      {view.journalTotal > view.journal.length ? (
        <CardFooter>
          {t('statutory.journal.more', { shown: view.journal.length, total: view.journalTotal })}
        </CardFooter>
      ) : null}
    </Card>
  );
}
