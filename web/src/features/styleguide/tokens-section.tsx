import { useCodeT } from '@/lib/i18n-helpers';

const COLORS = [
  'bg',
  'surface',
  'surface-2',
  'border',
  'text',
  'text-2',
  'text-3',
  'accent',
  'accent-soft',
  'positive',
  'positive-text',
  'negative',
  'warning',
  'graphite',
];
const SERIES = [1, 2, 3, 4, 5, 6, 7, 8];
const TYPE = [
  ['display', '32 / 40 · 600'],
  ['h1', '24 / 32 · 600'],
  ['h2', '18 / 28 · 600'],
  ['h3', '15 / 22 · 600'],
  ['body', '14 / 20 · 400'],
  ['small', '13 / 18 · 400'],
  ['caption', '12 / 16 · 500'],
  ['kpi', '28 / 32 · 600 tnum'],
] as const;
const SPACES = [4, 8, 12, 16, 20, 24, 32, 40, 48, 64];

function Swatch({ name }: { name: string }) {
  return (
    <div className="min-w-0">
      <div className="h-14 rounded-sm border border-border" style={{ background: `var(--${name})` }} />
      <p className="mt-1.5 truncate font-mono text-caption text-text-2">--{name}</p>
    </div>
  );
}

export function TokensSection() {
  const { t } = useCodeT();
  const typeClass: Record<string, string> = {
    display: 'text-display font-semibold',
    h1: 'text-h1 font-semibold',
    h2: 'text-h2 font-semibold',
    h3: 'text-h3 font-semibold',
    body: 'text-body',
    small: 'text-small',
    caption: 'caption-label',
    kpi: 'text-kpi font-semibold tabular',
  };
  return (
    <>
      <section
        aria-labelledby="sg-colors"
        className="rounded-md border border-border bg-surface p-6 shadow-card"
      >
        <h2 id="sg-colors" className="text-h2 font-semibold">
          {t('styleguide.colors')}
        </h2>
        <div className="mt-4 grid grid-cols-3 gap-4 sm:grid-cols-5 lg:grid-cols-7">
          {COLORS.map((c) => (
            <Swatch key={c} name={c} />
          ))}
        </div>
        <div className="mt-5 grid grid-cols-4 gap-4 sm:grid-cols-8">
          {SERIES.map((i) => (
            <Swatch key={i} name={`chart-${i}`} />
          ))}
        </div>
      </section>
      <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <section
          aria-labelledby="sg-type"
          className="rounded-md border border-border bg-surface p-6 shadow-card"
        >
          <h2 id="sg-type" className="text-h2 font-semibold">
            {t('styleguide.typography')}
          </h2>
          <ul className="mt-4 flex flex-col gap-3">
            {TYPE.map(([k, spec]) => (
              <li
                key={k}
                className="flex items-baseline justify-between gap-4 border-b border-border pb-2 last:border-0"
              >
                <span className={`truncate ${typeClass[k] ?? ''}`}>
                  {k === 'kpi' ? '30 712 450' : 'Consolida'}
                </span>
                <span className="shrink-0 font-mono text-caption text-text-3">
                  {k} · {spec}
                </span>
              </li>
            ))}
          </ul>
        </section>
        <section
          aria-labelledby="sg-space"
          className="rounded-md border border-border bg-surface p-6 shadow-card"
        >
          <h2 id="sg-space" className="text-h2 font-semibold">
            {t('styleguide.spacing')}
          </h2>
          <div className="mt-4 flex flex-wrap items-end gap-3">
            {SPACES.map((s) => (
              <div key={s} className="text-center">
                <div className="rounded-[2px] bg-accent" style={{ width: s, height: s }} />
                <p className="mt-1 font-mono text-caption text-text-3">{s}</p>
              </div>
            ))}
          </div>
          <div className="mt-6 grid grid-cols-3 gap-4">
            {[6, 10, 14].map((r) => (
              <div
                key={r}
                className="grid h-16 place-items-center border border-border bg-surface-2 font-mono text-caption text-text-2"
                style={{ borderRadius: r }}
              >
                r {r}
              </div>
            ))}
            <div className="grid h-16 place-items-center rounded-md bg-surface font-mono text-caption text-text-2 shadow-card">
              card
            </div>
            <div className="col-span-2 grid h-16 place-items-center rounded-md bg-surface font-mono text-caption text-text-2 shadow-float">
              float
            </div>
          </div>
        </section>
      </div>
    </>
  );
}
