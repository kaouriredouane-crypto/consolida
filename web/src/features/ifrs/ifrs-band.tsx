import type { IfrsView } from '@/backend/generated/IfrsView';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

function Cell(props: { id: string; label: string; value: string; hint: string }) {
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={props.label}
      data-testid={`ifrs-kpi-${props.id}`}
    >
      <h4 className="caption-label line-clamp-2 text-balance text-text-2">{props.label}</h4>
      <p className="mt-2 text-h2 font-semibold tracking-[-0.02em] tabular text-text">{props.value}</p>
      <p className="mt-2 text-caption text-text-3">{props.hint}</p>
    </article>
  );
}

/** Proposals pending, validated and their effects on equity and result. */
export function IfrsBand({ view }: { view: IfrsView }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const x = view.totals;
  return (
    <section
      aria-labelledby="ifrs-band-title"
      className="border-t border-rule-strong"
      data-testid="ifrs-band"
    >
      <h3 id="ifrs-band-title" className="kicker pt-3">
        {t('ifrs.band.title', { count: view.items.length })}
      </h3>
      <div className="grid grid-cols-2 xl:grid-cols-4">
        <Cell
          id="pending"
          label={t('ifrs.band.pending')}
          value={String(x.proposed)}
          hint={t('ifrs.band.pendingResult', { value: money(x.pendingResult, unit) })}
        />
        <Cell
          id="validated"
          label={t('ifrs.band.validated')}
          value={String(x.validated)}
          hint={t('ifrs.band.rejected', { count: x.rejected })}
        />
        <Cell
          id="equity"
          label={t('ifrs.band.equity')}
          value={money(x.validatedEquity, unit)}
          hint={t('ifrs.band.oci', { value: money(x.validatedOci, unit) })}
        />
        <Cell
          id="result"
          label={t('ifrs.band.result')}
          value={money(x.validatedResult, unit)}
          hint={t('ifrs.band.resultHint')}
        />
      </div>
    </section>
  );
}
