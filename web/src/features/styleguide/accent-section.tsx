import { RotateCcw } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { applyAccent, deriveAccent } from '@/lib/color';
import { useCodeT } from '@/lib/i18n-helpers';
import { readPreference, writePreference } from '@/lib/preferences';
import { usePreferences, type Density } from '@/stores/preferences';

const PRESETS = ['#1F3A5C', '#1F4FD8', '#0F766E', '#9F1239', '#B45309', '#6D28D9'];

/** Holding colour → derived accent with guaranteed contrast (DESIGN §2.2). */
export function AccentSection() {
  const { t } = useCodeT();
  const [color, setColor] = useState(readPreference('accent') ?? '#1F3A5C');
  const { density, setDensity } = usePreferences();
  const derived = deriveAccent(color);
  const choose = (hex: string | null) => {
    setColor(hex ?? '#1F3A5C');
    applyAccent(hex);
    if (hex) writePreference('accent', hex);
    else writePreference('accent', '');
  };
  return (
    <section
      aria-labelledby="sg-accent"
      className="rounded-md border border-border bg-surface p-6 shadow-card"
    >
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <h2 id="sg-accent" className="text-h2 font-semibold">
            {t('styleguide.accent')}
          </h2>
          <p className="mt-1 text-small text-text-2">{t('styleguide.accentHint')}</p>
        </div>
        <div className="flex items-center gap-3">
          <span className="text-small text-text-2">{t('styleguide.density')}</span>
          <SegmentedControl<Density>
            label={t('styleguide.density')}
            value={density}
            onChange={setDensity}
            options={[
              { value: 'comfortable', label: t('styleguide.comfortable') },
              { value: 'compact', label: t('styleguide.compact') },
            ]}
          />
        </div>
      </div>
      <div className="mt-5 flex flex-wrap items-center gap-3">
        {PRESETS.map((p) => (
          <button
            key={p}
            type="button"
            aria-label={p}
            aria-pressed={p.toLowerCase() === color.toLowerCase()}
            onClick={() => choose(p)}
            className="size-9 rounded-full border-2 border-surface ring-1 ring-border aria-pressed:ring-2 aria-pressed:ring-text"
            style={{ background: p }}
          />
        ))}
        <label className="flex items-center gap-2 text-small text-text-2">
          <input
            type="color"
            value={color}
            onChange={(e) => choose(e.target.value)}
            className="size-9 cursor-pointer rounded-sm border border-border bg-surface"
          />
          <span className="font-mono">{color.toUpperCase()}</span>
        </label>
        <Button variant="ghost" size="sm" onClick={() => choose(null)}>
          <RotateCcw aria-hidden="true" />
          {t('styleguide.reset')}
        </Button>
      </div>
      {derived ? (
        <dl className="mt-4 grid grid-cols-2 gap-3 font-mono text-caption text-text-2 sm:grid-cols-4">
          {(
            [
              [t('topbar.themeLight'), derived.light.accent],
              [`${t('topbar.themeLight')} · hover`, derived.light.hover],
              [t('topbar.themeDark'), derived.dark.accent],
              [`${t('topbar.themeDark')} · hover`, derived.dark.hover],
            ] as const
          ).map(([k, v]) => (
            <div key={k} className="flex items-center gap-2">
              <span className="size-4 rounded-sm border border-border" style={{ background: v }} />
              <dt>{k}</dt>
              <dd className="text-text">{v}</dd>
            </div>
          ))}
        </dl>
      ) : null}
    </section>
  );
}
