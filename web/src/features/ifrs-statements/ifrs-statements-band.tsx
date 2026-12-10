import type { IfrsStatementsView } from '@/backend/generated/IfrsStatementsView';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

function Cell(props: { id: string; label: string; value: string; hint: string }) {
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={props.label}
      data-testid={`is-kpi-${props.id}`}
    >
      <h4 className="caption-label line-clamp-2 text-balance text-text-2">{props.label}</h4>
      <p className="mt-2 text-h2 font-semibold tracking-[-0.02em] tabular text-text">{props.value}</p>
      <p className="mt-2 text-caption text-text-3">{props.hint}</p>
    </article>
  );
}

/** IFRS equity and result attributable to the owners next to CGNC, and the restatements included. */
export function IfrsStatementsBand({ view }: { view: IfrsStatementsView }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const b = view.bridge;
  const c = view.counts;
  return (
    <section aria-labelledby="is-band-title" className="border-t border-rule-strong" data-testid="is-band">
      <h3 id="is-band-title" className="kicker pt-3">
        {t(view.simulate ? 'ifrsStatements.band.titleSimulation' : 'ifrsStatements.band.title')}
      </h3>
      <div className="grid grid-cols-2 xl:grid-cols-4">
        <Cell
          id="equity"
          label={t('ifrsStatements.band.equity')}
          value={money(b.ifrsEquity, unit)}
          hint={t('ifrsStatements.band.cgnc', { value: money(b.cgncEquity, unit) })}
        />
        <Cell
          id="result"
          label={t('ifrsStatements.band.result')}
          value={money(b.ifrsResult, unit)}
          hint={t('ifrsStatements.band.cgnc', { value: money(b.cgncResult, unit) })}
        />
        <Cell
          id="oci"
          label={t('ifrsStatements.band.oci')}
          value={money(b.ifrsOci, unit)}
          hint={t('ifrsStatements.band.ociHint')}
        />
        <Cell
          id="included"
          label={t('ifrsStatements.band.included')}
          value={String(c.included)}
          hint={t('ifrsStatements.band.counts', {
            validated: c.validated,
            pending: c.pending,
            rejected: c.rejected,
          })}
        />
      </div>
    </section>
  );
}
