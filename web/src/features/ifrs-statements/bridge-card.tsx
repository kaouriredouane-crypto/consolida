import type { IfrsBridge as Bridge } from '@/backend/generated/IfrsBridge';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { stepCitation, stepStandard } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

/** Bridge from the CGNC statutory consolidation to IFRS, restatement by restatement. */
export function BridgeCard({ bridge, subtitle }: { bridge: Bridge; subtitle: string }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const amount = (cents: number | null) => (cents === null || cents === 0 ? '—' : formatAmount(cents, unit));
  const columns = ['opening', 'result', 'oci', 'closing', 'minority'] as const;
  return (
    <Card>
      <CardHeader title={t('ifrsStatements.bridge.title')} subtitle={subtitle} />
      <CardBody>
        <div
          tabIndex={0}
          className="scroll-region overflow-x-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full min-w-[48rem] text-small" data-testid="is-bridge">
            <caption className="sr-only">{t('ifrsStatements.bridge.title')}</caption>
            <thead className="text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('ifrsStatements.bridge.step')}
                </th>
                {columns.map((c) => (
                  <th key={c} scope="col" className={HEAD}>
                    {t(`ifrsStatements.bridge.${c}`)}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              <tr className="border-t border-border bg-surface-2/60 font-medium" data-testid="is-bridge-cgnc">
                <th scope="row" className="px-3 py-2 text-start">
                  {t('ifrsStatements.bridge.cgnc')}
                </th>
                <td className={CELL}>—</td>
                <td className={CELL}>{amount(bridge.cgncResult)}</td>
                <td className={CELL}>—</td>
                <td className={CELL}>{amount(bridge.cgncEquity)}</td>
                <td className={CELL}>{amount(bridge.cgncMinority)}</td>
              </tr>
              {bridge.rows.map((r) => (
                <tr
                  key={r.step}
                  className="border-t border-border hover:bg-surface-2"
                  data-testid={`is-bridge-${r.step}`}
                >
                  <th scope="row" className="px-3 py-2 text-start font-normal">
                    <span className="block font-medium">
                      {stepStandard(r.step)} — {tc(`ifrsStatements.steps.${r.step}`)}
                    </span>
                    <span className="block text-caption text-text-3">{stepCitation(r.paragraphs)}</span>
                  </th>
                  {columns.map((c) => (
                    <td key={c} className={CELL}>
                      {amount(r[c])}
                    </td>
                  ))}
                </tr>
              ))}
              {bridge.rows.length === 0 ? (
                <tr className="border-t border-border">
                  <td colSpan={6} className="px-3 py-3 text-text-2">
                    {t('ifrsStatements.bridge.none')}
                  </td>
                </tr>
              ) : null}
              <tr
                className="border-t-2 border-border bg-surface-2 font-semibold"
                data-testid="is-bridge-ifrs"
              >
                <th scope="row" className="px-3 py-2 text-start">
                  {t('ifrsStatements.bridge.ifrs')}
                </th>
                <td className={CELL}>—</td>
                <td className={CELL}>{amount(bridge.ifrsResult)}</td>
                <td className={CELL}>{amount(bridge.ifrsOci)}</td>
                <td className={CELL}>{amount(bridge.ifrsEquity)}</td>
                <td className={CELL}>{amount(bridge.ifrsMinority)}</td>
              </tr>
            </tbody>
          </table>
        </div>
        <p className="mt-3 text-caption text-text-3">{t('ifrsStatements.bridge.note')}</p>
      </CardBody>
    </Card>
  );
}
