import './style.css';
import { applyAccent } from '../../web/src/lib/color';
import { h, s } from './dom';
import { Malformed, openWithCode, readHeader, WrongCode } from './envelope';
import { formatDate, setLang, t } from './i18n';
import { lanLink, startLan } from './lan';
import { renderSnapshot } from './render';

/**
 * Share viewer (PRD §12, ARCHITECTURE §8): one self-contained HTML file.
 * The sealed snapshot is embedded in the `consolida-share` element by
 * Consolida; the viewer reads its expiry, asks for the code, decrypts and
 * shows the pages; a file sends nothing over the network. The same page,
 * served by Consolida on the local network, asks for a PIN instead
 * (`lan.ts`).
 */
const root = document.getElementById('app') ?? document.body;

/** Half-filled circle (light and dark), drawn so it never depends on a font glyph. */
function themeIcon(): SVGElement {
  const svg = s('svg', { viewBox: '0 0 24 24', width: 20, height: 20, 'aria-hidden': 'true' });
  svg.append(
    s('circle', { cx: 12, cy: 12, r: 8, fill: 'none', stroke: 'currentColor', 'stroke-width': 2 }),
    s('path', { d: 'M12 4a8 8 0 0 1 0 16z', fill: 'currentColor' }),
  );
  return svg;
}

function initTheme(): void {
  let theme: string | null = null;
  try {
    theme = localStorage.getItem('consolida-viewer-theme');
  } catch {
    theme = null;
  }
  const dark = theme ? theme === 'dark' : window.matchMedia('(prefers-color-scheme: dark)').matches;
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  const toggle = h(
    'button',
    { type: 'button', class: 'theme-toggle', 'aria-label': t('theme'), 'data-testid': 'viewer-theme' },
    themeIcon(),
  );
  toggle.addEventListener('click', () => {
    const next = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
    document.documentElement.dataset.theme = next;
    try {
      localStorage.setItem('consolida-viewer-theme', next);
    } catch {
      // Per-viewer convenience only.
    }
  });
  document.body.append(toggle);
}

function message(screen: string, title: string, body: string): void {
  root.replaceChildren(
    h(
      'section',
      { class: 'message', 'data-testid': `viewer-${screen}` },
      h('p', { class: 'brand' }, 'Consolida'),
      h('h1', {}, title),
      h('p', {}, body),
    ),
  );
  root.dataset.screen = screen;
}

function codeForm(envelope: string, expires: number): void {
  const input = h('input', {
    id: 'code',
    name: 'code',
    autocomplete: 'off',
    autocapitalize: 'characters',
    spellcheck: 'false',
    inputmode: 'text',
    maxlength: 20,
    placeholder: 'XXXX-XXXX-XXXX',
    'data-testid': 'viewer-code',
  });
  const error = h('p', { class: 'error', role: 'alert', 'data-testid': 'viewer-error' });
  const button = h(
    'button',
    { type: 'submit', class: 'button primary', 'data-testid': 'viewer-open' },
    t('open'),
  );
  const form = h(
    'form',
    { class: 'message', 'data-testid': 'viewer-lock' },
    h('p', { class: 'brand' }, 'Consolida'),
    h('h1', {}, t('codeTitle')),
    h('p', {}, t('codeHelp')),
    h('p', { class: 'banner' }, t('expiresOn', { date: formatDate(expires) })),
    h('label', { for: 'code' }, t('codeLabel')),
    input,
    error,
    button,
  );
  form.addEventListener('submit', (e) => {
    e.preventDefault();
    void (async () => {
      if (Date.now() >= expires)
        return message('expired', t('expiredTitle'), t('expiredBody', { date: formatDate(expires) }));
      button.disabled = true;
      button.textContent = t('opening');
      error.textContent = '';
      try {
        const snap = await openWithCode(envelope, input.value);
        // The authenticated expiry of the snapshot is checked again.
        if (Date.now() >= Math.min(expires, snap.expiresMs)) {
          return message('expired', t('expiredTitle'), t('expiredBody', { date: formatDate(expires) }));
        }
        setLang(snap.lang);
        applyAccent(snap.accent);
        renderSnapshot(root, snap);
        watchExpiry(expires);
      } catch (err) {
        if (err instanceof WrongCode) {
          error.textContent = t('wrongCode');
          input.select();
        } else {
          message('malformed', t('malformedTitle'), t('malformedBody'));
        }
      } finally {
        button.disabled = false;
        button.textContent = t('open');
      }
    })();
  });
  root.replaceChildren(form);
  root.dataset.screen = 'lock';
  input.focus();
}

/** A share left open closes itself at its expiry. */
function watchExpiry(expires: number): void {
  const id = window.setInterval(() => {
    if (Date.now() >= expires) {
      window.clearInterval(id);
      message('expired', t('expiredTitle'), t('expiredBody', { date: formatDate(expires) }));
    }
  }, 30_000);
}

function start(): void {
  setLang(
    document.documentElement.lang === 'en'
      ? 'en'
      : navigator.language.toLowerCase().startsWith('en')
        ? 'en'
        : 'fr',
  );
  initTheme();
  if (typeof DecompressionStream === 'undefined' || typeof crypto === 'undefined') {
    return message('unsupported', t('malformedTitle'), t('unsupported'));
  }
  const link = lanLink();
  if (link) {
    void startLan(link, {
      root,
      message,
      show: (snap) => {
        setLang(snap.lang);
        applyAccent(snap.accent);
        renderSnapshot(root, snap);
      },
    });
    return;
  }
  const envelope = document.getElementById('consolida-share')?.textContent?.trim() ?? '';
  if (!envelope) return message('empty', t('emptyTitle'), t('emptyBody'));
  try {
    const header = readHeader(envelope);
    if (Date.now() >= header.expires) {
      return message('expired', t('expiredTitle'), t('expiredBody', { date: formatDate(header.expires) }));
    }
    codeForm(envelope, header.expires);
  } catch (err) {
    if (err instanceof Malformed) return message('malformed', t('malformedTitle'), t('malformedBody'));
    throw err;
  }
}

start();
document.documentElement.dataset.viewer = 'ready';
