/**
 * Accent colour derived from the holding colour (DESIGN §2.2): hover and
 * soft variants, light and dark themes, with a guaranteed AA contrast. When
 * the contrast is insufficient, the lightness is adjusted in OKLCH.
 * Presentation only (not money).
 */

type Rgb = [number, number, number];
type Oklch = { l: number; c: number; h: number };

export function parseHex(hex: string): Rgb | null {
  const match = /^#?([0-9a-f]{6})$/i.exec(hex.trim());
  if (!match?.[1]) return null;
  const v = parseInt(match[1], 16);
  return [(v >> 16) & 255, (v >> 8) & 255, v & 255];
}

export function toHex([r, g, b]: Rgb): string {
  return `#${[r, g, b]
    .map((x) =>
      Math.round(Math.min(255, Math.max(0, x)))
        .toString(16)
        .padStart(2, '0'),
    )
    .join('')}`;
}

const toLinear = (c: number) => {
  const v = c / 255;
  return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
};
const fromLinear = (v: number) => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);

export function relativeLuminance(rgb: Rgb): number {
  const [r, g, b] = rgb.map(toLinear) as Rgb;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrastRatio(a: Rgb, b: Rgb): number {
  const [hi, lo] = [relativeLuminance(a), relativeLuminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

function rgbToOklch(rgb: Rgb): Oklch {
  const [r, g, b] = rgb.map(toLinear) as Rgb;
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return { l: L, c: Math.hypot(A, B), h: Math.atan2(B, A) };
}

function oklchToRgb({ l: L, c, h }: Oklch): Rgb {
  const A = c * Math.cos(h);
  const B = c * Math.sin(h);
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3;
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3;
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3;
  return [
    fromLinear(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    fromLinear(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    fromLinear(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
  ];
}

/** Moves the lightness until `fg` reaches `target` contrast on `bg`. */
function ensureContrast(fg: Rgb, bg: Rgb, target: number, direction: 1 | -1): Rgb {
  const lch = rgbToOklch(fg);
  let candidate = fg;
  for (let i = 0; i < 100 && contrastRatio(candidate, bg) < target; i += 1) {
    lch.l = Math.min(1, Math.max(0, lch.l + 0.01 * direction));
    candidate = oklchToRgb(lch).map((x) => Math.round(Math.min(255, Math.max(0, x)))) as Rgb;
  }
  return candidate;
}

function shift(rgb: Rgb, deltaL: number): Rgb {
  const lch = rgbToOklch(rgb);
  return oklchToRgb({ ...lch, l: Math.min(1, Math.max(0, lch.l + deltaL)) });
}

export interface AccentTheme {
  accent: string;
  hover: string;
  contrast: string;
}

const LIGHT_SURFACE: Rgb = [0xfa, 0xf7, 0xf0];
const DARK_SURFACE: Rgb = [0x1c, 0x19, 0x13];

/** Derives the light and dark accent variants of a holding colour. */
export function deriveAccent(hex: string): { light: AccentTheme; dark: AccentTheme } | null {
  const base = parseHex(hex);
  if (!base) return null;
  const light = ensureContrast(base, LIGHT_SURFACE, 4.5, -1);
  const darkStart = shift(base, 0.18);
  const dark = ensureContrast(
    darkStart.map((x) => Math.round(Math.min(255, Math.max(0, x)))) as Rgb,
    DARK_SURFACE,
    4.5,
    1,
  );
  const textOn = (bg: Rgb): string =>
    contrastRatio([0xfa, 0xf7, 0xf0], bg) >= contrastRatio([0x16, 0x14, 0x0f], bg) ? '#faf7f0' : '#16140f';
  return {
    // The light accent reaches 4.5:1 against the paper surface, so paper text is AA on it.
    light: { accent: toHex(light), hover: toHex(shift(light, -0.06)), contrast: '#faf7f0' },
    dark: { accent: toHex(dark), hover: toHex(shift(dark, 0.06)), contrast: textOn(dark) },
  };
}

const STYLE_ID = 'consolida-accent';

/** Applies a holding colour to the whole interface (both themes). */
export function applyAccent(hex: string | null): void {
  const existing = document.getElementById(STYLE_ID);
  const derived = hex ? deriveAccent(hex) : null;
  if (!derived) {
    existing?.remove();
    return;
  }
  const block = (sel: string, t: AccentTheme) =>
    `${sel}{--accent:${t.accent};--accent-hover:${t.hover};--accent-contrast:${t.contrast};}`;
  const css =
    block(":root,:root[data-theme='light']", derived.light) + block(":root[data-theme='dark']", derived.dark);
  const style = existing ?? Object.assign(document.createElement('style'), { id: STYLE_ID });
  style.textContent = css;
  if (!existing) document.head.append(style);
}
