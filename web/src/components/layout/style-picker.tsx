import { Check } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { VISUAL_STYLES, type VisualStyle } from '@/lib/theme';
import { cn } from '@/lib/cn';
import { usePreferences } from '@/stores/preferences';

/** Three-colour swatch of each style (paper, ink, signature colour). */
const SWATCH: Record<VisualStyle, [string, string, string]> = {
  editorial: ['#f4efe5', '#18160f', '#7a2e1f'],
  instrument: ['#e9e9e5', '#121312', '#ddf54a'],
  swiss: ['#fafaf7', '#123b2f', '#1c5db5'],
};

/** Visual style picker (DESIGN §2.6): a personal preference, kept on this computer. */
export function StylePicker() {
  const { t } = useTranslation();
  const { visualStyle, setVisualStyle } = usePreferences();
  return (
    <fieldset className="px-2.5 py-2" data-testid="style-picker">
      <legend className="caption-label pb-1.5 text-text-3">{t('shell.style.label')}</legend>
      <div role="radiogroup" aria-label={t('shell.style.label')} className="flex flex-col gap-0.5">
        {VISUAL_STYLES.map((s) => {
          const selected = s === visualStyle;
          return (
            <button
              key={s}
              type="button"
              role="radio"
              aria-checked={selected}
              data-testid={`style-${s}`}
              onClick={() => setVisualStyle(s)}
              className={cn(
                'flex h-9 w-full items-center gap-2.5 rounded-sm px-1.5 text-start text-body hover:bg-surface-2',
                'focus-visible:outline-2 focus-visible:outline-accent',
                selected && 'font-semibold',
              )}
            >
              <span
                aria-hidden="true"
                className="flex h-5 w-8 shrink-0 overflow-hidden rounded-sm border border-border"
              >
                {SWATCH[s].map((c) => (
                  <span key={c} className="flex-1" style={{ background: c }} />
                ))}
              </span>
              <span className="flex-1">{t(`shell.style.${s}`)}</span>
              {selected ? <Check className="size-4 text-text-2" aria-hidden="true" /> : null}
            </button>
          );
        })}
      </div>
    </fieldset>
  );
}
